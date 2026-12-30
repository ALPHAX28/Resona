use std::{
    fs::{self, OpenOptions},
    io::Write as _,
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use futures::{AsyncReadExt, future::BoxFuture};
use http_client::{
    AsyncBody, HttpClient, RedirectPolicy, RequestTimeout, Url,
    http::{self, HeaderName, HeaderValue, Response, StatusCode},
};

const WORKER_COUNT: usize = 20;
const PREWARM_HOSTS: &[&str] = &[
    "https://yt3.googleusercontent.com/",
    "https://lh3.googleusercontent.com/",
    "https://i.ytimg.com/",
    "https://yt3.ggpht.com/",
];
const BROWSER_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36";

static ACTIVE_EPOCH: AtomicU64 = AtomicU64::new(1);
static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);

fn diag_log(msg: &str) {
    static ENABLED: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let lock = ENABLED.get_or_init(|| {
        if std::env::var_os("RESONA_HTTP_LOG").is_none() {
            return None;
        }
        let path = ReqwestHttpClient::img_cache_dir()
            .parent()
            .map(|p| p.join("http_diag.log"))
            .unwrap_or_else(|| PathBuf::from("http_diag.log"));
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    if let Some(m) = lock
        && let Ok(mut f) = m.lock()
    {
        let _ = writeln!(f, "{msg}");
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct JobPriority {
    epoch: u64,
    tier: u8,
    attempt: u32,
    seq: u64,
}

impl JobPriority {
    fn rank_key(&self, cur_epoch: u64) -> (u8, u64, u8, u32, u64) {
        // 0 = active view first; among stale views prefer newer epoch; lower tier/attempt first; FIFO (lowest seq)
        let is_stale = if self.epoch >= cur_epoch { 0 } else { 1 };
        let epoch_desc = u64::MAX.saturating_sub(self.epoch);
        (is_stale, epoch_desc, self.tier, self.attempt, self.seq)
    }
}

struct PendingHttpJob {
    priority: JobPriority,
    method: reqwest::Method,
    url: String,
    headers: reqwest::header::HeaderMap,
    body_bytes: Vec<u8>,
    timeout: Duration,
    cache_path: Option<PathBuf>,
    reply_tx: smol::channel::Sender<Result<(u16, Vec<(String, String)>, Vec<u8>), (bool, String)>>,
}

/// Persistent SSD-cached, priority-FIFO multi-worker Reqwest HTTP client for GPUI artwork.
pub struct ReqwestHttpClient {
    user_agent: HeaderValue,
    cache_dir: PathBuf,
    queue_state: Arc<(Mutex<Vec<PendingHttpJob>>, Condvar)>,
}

impl ReqwestHttpClient {
    /// Bumps the global view priority epoch so newly navigated/searched visible images load ahead
    /// of any previously queued offscreen items.
    pub fn prioritize_new_view() {
        ACTIVE_EPOCH.fetch_add(1, Ordering::Relaxed);
    }

    pub fn img_cache_dir() -> PathBuf {
        let base = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
        let dir = base.join("Resona").join("img_cache");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn cache_key(url: &str) -> String {
        let mut h1: u64 = 0xcbf29ce484222325;
        let mut h2: u64 = 0x84222325cbf29ce4;
        for &b in url.as_bytes() {
            h1 ^= b as u64;
            h1 = h1.wrapping_mul(0x100000001b3);
            h2 = h2.wrapping_add(b as u64).wrapping_mul(0x9e3779b97f4a7c15);
        }
        format!("{h1:016x}{h2:016x}.bin")
    }

    /// Checks whether downloaded bytes actually decode as a recognized raster image or SVG payload.
    pub fn is_valid_image_bytes(bytes: &[u8]) -> bool {
        if bytes.len() <= 64 {
            return false;
        }
        if image::guess_format(bytes).is_ok() {
            return true;
        }
        let head = &bytes[..bytes.len().min(256)];
        let trimmed = String::from_utf8_lossy(head);
        let t = trimmed.trim_start();
        t.starts_with("<svg") || (t.starts_with("<?xml") && t.contains("<svg"))
    }

    fn is_likely_image_request(url: &str) -> bool {
        let lower = url.to_ascii_lowercase();
        lower.contains("googleusercontent.com")
            || lower.contains("ytimg.com")
            || lower.contains("ggpht.com")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".png")
            || lower.ends_with(".webp")
            || lower.ends_with(".gif")
    }

    fn downgrade_cdn_hd_url(url: &str) -> Option<String> {
        if (url.contains("googleusercontent.com") || url.contains("yt3.ggpht.com"))
            && let Some(eq_idx) = url.rfind('=')
        {
            let suffix = &url[eq_idx..];
            if suffix.contains("w900") || suffix.contains("w1200") || suffix.contains("w720") {
                return Some(format!("{}=w480-h480-l90-rj", &url[..eq_idx]));
            }
        }
        None
    }

    pub fn img_cache_bytes_size() -> u64 {
        fs::read_dir(Self::img_cache_dir())
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum()
    }

    pub fn clear_img_cache() {
        if let Ok(entries) = fs::read_dir(Self::img_cache_dir()) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    pub fn cached_bytes_for(url: &str) -> Option<Vec<u8>> {
        let path = Self::img_cache_dir().join(Self::cache_key(url));
        match fs::read(&path) {
            Ok(b) if Self::is_valid_image_bytes(&b) => Some(b),
            Ok(_) => {
                let _ = fs::remove_file(&path);
                None
            }
            Err(_) => None,
        }
    }

    pub fn store_cached_bytes(url: &str, bytes: &[u8]) {
        if !Self::is_valid_image_bytes(bytes) {
            return;
        }
        let path = Self::img_cache_dir().join(Self::cache_key(url));
        if path.exists() {
            return;
        }
        let tmp = Self::img_cache_dir().join(format!("{}.tmp", Self::cache_key(url)));
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }

    fn build_client(ipv4_only: bool) -> reqwest::blocking::Client {
        let mut builder = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(10))
            .no_proxy()
            .tcp_nodelay(true)
            .http2_adaptive_window(true)
            .pool_max_idle_per_host(32)
            .pool_idle_timeout(Duration::from_secs(90))
            .user_agent(BROWSER_USER_AGENT);
        if ipv4_only {
            builder = builder.local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        }
        builder.build().expect("failed to build reqwest client")
    }

    pub fn build_fast_client() -> reqwest::blocking::Client {
        Self::build_client(true)
    }

    /// Low-priority background cache warming callable without a client handle (pre-caches upcoming
    /// hero slides & Up Next artwork directly into the SSD cache).
    pub fn prefetch_urls_bg(urls: impl IntoIterator<Item = String>) {
        static BG_CLIENT: OnceLock<(reqwest::blocking::Client, reqwest::blocking::Client, Arc<Mutex<std::collections::HashSet<String>>>)> = OnceLock::new();
        let cache_dir = Self::img_cache_dir();
        let urls: Vec<String> = urls
            .into_iter()
            .filter(|u| !u.is_empty() && !cache_dir.join(Self::cache_key(u)).exists())
            .take(16)
            .collect();
        if urls.is_empty() {
            return;
        }
        let (primary, fallback, in_flight) = BG_CLIENT.get_or_init(|| {
            (
                Self::build_client(true),
                Self::build_client(false),
                Arc::new(Mutex::new(std::collections::HashSet::new())),
            )
        });
        let primary = primary.clone();
        let fallback = fallback.clone();
        let in_flight = in_flight.clone();
        std::thread::Builder::new()
            .name("resona-bg-prefetch".into())
            .spawn(move || {
                for url in urls {
                    {
                        let Ok(mut set) = in_flight.lock() else { continue };
                        if !set.insert(url.clone()) {
                            continue;
                        }
                    }
                    let cp = cache_dir.join(Self::cache_key(&url));
                    if !cp.exists() {
                        let res = Self::execute_single(
                            &primary,
                            &fallback,
                            &reqwest::Method::GET,
                            &url,
                            &reqwest::header::HeaderMap::new(),
                            &[],
                            Duration::from_secs(4),
                            0,
                        );
                        if let Ok((status, _hdrs, raw)) = res
                            && (200..300).contains(&status)
                            && Self::is_valid_image_bytes(&raw)
                        {
                            let tmp = cp.with_extension("tmp");
                            if fs::write(&tmp, &raw).is_ok() {
                                let _ = fs::rename(&tmp, &cp);
                            }
                        }
                    }
                    if let Ok(mut set) = in_flight.lock() {
                        set.remove(&url);
                    }
                }
            })
            .ok();
    }

    pub fn new() -> Arc<Self> {
        let primary_client = Self::build_client(true);
        let fallback_client = Self::build_client(false);
        let cache_dir = Self::img_cache_dir();
        let queue_state = Arc::new((Mutex::new(Vec::<PendingHttpJob>::new()), Condvar::new()));

        // Pre-warm DNS/TCP/TLS connections to YouTube/Google image CDNs during app startup
        let warm_client = primary_client.clone();
        std::thread::Builder::new()
            .name("resona-cdn-prewarm".into())
            .spawn(move || {
                for host in PREWARM_HOSTS {
                    let c = warm_client.clone();
                    std::thread::spawn(move || {
                        let _ = c.head(*host).timeout(Duration::from_secs(3)).send();
                    });
                }
            })
            .ok();

        for idx in 0..WORKER_COUNT {
            let primary = primary_client.clone();
            let fallback = fallback_client.clone();
            let q = queue_state.clone();
            std::thread::Builder::new()
                .name(format!("resona-img-worker-{idx}"))
                .spawn(move || Self::worker_loop(primary, fallback, q))
                .ok();
        }

        Arc::new(Self {
            user_agent: HeaderValue::from_static(BROWSER_USER_AGENT),
            cache_dir,
            queue_state,
        })
    }

    fn pop_best_job(q: &mut Vec<PendingHttpJob>) -> Option<PendingHttpJob> {
        let cur_epoch = ACTIVE_EPOCH.load(Ordering::Relaxed);
        let mut best_idx = None;
        let mut best_key = None;
        for (i, job) in q.iter().enumerate() {
            if job.reply_tx.is_closed() {
                continue;
            }
            let key = job.priority.rank_key(cur_epoch);
            if best_key.is_none_or(|bk| key < bk) {
                best_key = Some(key);
                best_idx = Some(i);
            }
        }
        // Drop any cancelled jobs first so stale queue entries never linger
        let out = best_idx.map(|idx| q.swap_remove(idx));
        q.retain(|j| !j.reply_tx.is_closed());
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_single(
        primary: &reqwest::blocking::Client,
        fallback: &reqwest::blocking::Client,
        method: &reqwest::Method,
        url: &str,
        headers: &reqwest::header::HeaderMap,
        body_bytes: &[u8],
        attempt_timeout: Duration,
        attempt: u32,
    ) -> Result<(u16, Vec<(String, String)>, Vec<u8>), (bool, String)> {
        let client = if attempt % 3 == 2 { fallback } else { primary };
        let send_url = |target_url: &str, c: &reqwest::blocking::Client| {
            let mut builder = c
                .request(method.clone(), target_url)
                .headers(headers.clone())
                .timeout(attempt_timeout);
            if !body_bytes.is_empty() {
                builder = builder.body(body_bytes.to_vec());
            }
            builder.send()
        };

        let resp = match send_url(url, client) {
            Ok(r) => r,
            Err(e) => {
                // On immediate IPv4 connect error, try dual-stack client before yielding for backoff
                if (e.is_connect() || e.is_timeout()) && attempt == 0
                    && let Ok(r2) = send_url(url, fallback)
                {
                    r2
                } else {
                    return Err((true, e.to_string()));
                }
            }
        };

        let status = resp.status().as_u16();
        if (status == 400 || status == 404)
            && *method == reqwest::Method::GET
            && let Some(downgraded) = Self::downgrade_cdn_hd_url(url)
            && let Ok(r_low) = send_url(&downgraded, client)
            && r_low.status().is_success()
        {
            let st_low = r_low.status().as_u16();
            let hdrs: Vec<(String, String)> = r_low
                .headers()
                .iter()
                .filter_map(|(k, v)| Some((k.as_str().to_string(), v.to_str().ok()?.to_string())))
                .collect();
            let raw = r_low.bytes().map(|b| b.to_vec()).map_err(|e| (true, e.to_string()))?;
            if Self::is_valid_image_bytes(&raw) {
                return Ok((st_low, hdrs, raw));
            }
        }

        if status >= 500 || status == 429 || status == 408 || status == 403 {
            return Err((true, format!("Transient HTTP {status}")));
        }

        let resp_headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .filter_map(|(k, v)| Some((k.as_str().to_string(), v.to_str().ok()?.to_string())))
            .collect();
        let raw = resp
            .bytes()
            .map(|b| b.to_vec())
            .map_err(|e| (true, e.to_string()))?;

        if (200..300).contains(&status)
            && *method == reqwest::Method::GET
            && Self::is_likely_image_request(url)
            && !Self::is_valid_image_bytes(&raw)
        {
            return Err((true, format!("Invalid/truncated image payload ({} bytes)", raw.len())));
        }

        Ok((status, resp_headers, raw))
    }

    fn worker_loop(
        primary: reqwest::blocking::Client,
        fallback: reqwest::blocking::Client,
        queue_state: Arc<(Mutex<Vec<PendingHttpJob>>, Condvar)>,
    ) {
        let (lock, cvar) = &*queue_state;
        loop {
            let job = {
                let mut q = lock.lock().unwrap();
                loop {
                    if let Some(job) = Self::pop_best_job(&mut q) {
                        break job;
                    }
                    q = cvar.wait(q).unwrap();
                }
            };

            if job.reply_tx.is_closed() {
                continue;
            }

            let t0 = Instant::now();
            let attempt_timeout = match job.priority.attempt {
                0 => job.timeout.min(Duration::from_millis(3500)),
                1 => job.timeout.min(Duration::from_millis(5500)),
                _ => job.timeout.max(Duration::from_secs(8)),
            };

            let outcome = Self::execute_single(
                &primary,
                &fallback,
                &job.method,
                &job.url,
                &job.headers,
                &job.body_bytes,
                attempt_timeout,
                job.priority.attempt,
            );

            match &outcome {
                Ok((status, _hdrs, raw)) => {
                    diag_log(&format!(
                        "WORKER_OK status={status} bytes={} ms={} attempt={} url={}",
                        raw.len(),
                        t0.elapsed().as_millis(),
                        job.priority.attempt,
                        &job.url
                    ));
                    if (200..300).contains(status)
                        && let Some(cache_path) = &job.cache_path
                        && Self::is_valid_image_bytes(raw)
                    {
                        let tmp = cache_path.with_extension("tmp");
                        if fs::write(&tmp, raw).is_ok() {
                            let _ = fs::rename(&tmp, cache_path);
                        }
                    }
                }
                Err((_retryable, msg)) => {
                    diag_log(&format!(
                        "WORKER_ERR ms={} attempt={} err={msg} url={}",
                        t0.elapsed().as_millis(),
                        job.priority.attempt,
                        &job.url
                    ));
                }
            }

            let _ = job.reply_tx.send_blocking(outcome);
        }
    }

    fn build_http_response(
        status_code: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    ) -> anyhow::Result<Response<AsyncBody>> {
        let status = StatusCode::from_u16(status_code)?;
        let mut out_builder = Response::builder().status(status);
        for (k, v) in headers {
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(&v),
            ) {
                out_builder = out_builder.header(name, val);
            }
        }
        Ok(out_builder.body(AsyncBody::from(body))?)
    }
}

impl HttpClient for ReqwestHttpClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        Some(&self.user_agent)
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(
        &self,
        req: http::Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let queue_state = self.queue_state.clone();
        let cache_dir = self.cache_dir.clone();
        let epoch = ACTIVE_EPOCH.load(Ordering::Relaxed);
        let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);

        Box::pin(async move {
            let (parts, mut body) = req.into_parts();
            let mut body_bytes = Vec::new();
            body.read_to_end(&mut body_bytes).await?;

            let timeout = parts
                .extensions
                .get::<RequestTimeout>()
                .map(|t| t.0)
                .unwrap_or(Duration::from_secs(10));

            let _redirect = parts.extensions.get::<RedirectPolicy>().cloned();
            let url = parts.uri.to_string();
            let method = reqwest::Method::from_bytes(parts.method.as_str().as_bytes())?;
            let is_get = method == reqwest::Method::GET;
            let is_img = is_get && Self::is_likely_image_request(&url);
            let cache_path = is_get.then(|| cache_dir.join(Self::cache_key(&url)));

            // Instant SSD cache hit before touching worker queue or network
            if let Some(cp) = &cache_path
                && let Ok(cached) = fs::read(cp)
            {
                if Self::is_valid_image_bytes(&cached) || (!is_img && cached.len() > 64) {
                    diag_log(&format!("CACHE_HIT bytes={} url={url}", cached.len()));
                    return Self::build_http_response(200, Vec::new(), cached);
                } else {
                    let _ = fs::remove_file(cp);
                }
            }

            diag_log(&format!("QUEUE_PUSH epoch={epoch} seq={seq} url={url}"));

            let mut headers = reqwest::header::HeaderMap::new();
            for (k, v) in parts.headers.iter() {
                if let (Ok(name), Ok(val)) = (
                    reqwest::header::HeaderName::from_bytes(k.as_str().as_bytes()),
                    reqwest::header::HeaderValue::from_bytes(v.as_bytes()),
                ) {
                    headers.append(name, val);
                }
            }

            let mut attempt: u32 = 0;
            loop {
                let (reply_tx, reply_rx) = smol::channel::bounded(1);
                {
                    let (lock, cvar) = &*queue_state;
                    let mut q = lock.lock().unwrap();
                    q.push(PendingHttpJob {
                        priority: JobPriority {
                            epoch,
                            tier: if attempt == 0 { 0 } else { 1 },
                            attempt,
                            seq,
                        },
                        method: method.clone(),
                        url: url.clone(),
                        headers: headers.clone(),
                        body_bytes: body_bytes.clone(),
                        timeout,
                        cache_path: cache_path.clone(),
                        reply_tx,
                    });
                    cvar.notify_one();
                }

                let res = reply_rx.recv().await;
                match res {
                    Ok(Ok((status, hdrs, bytes))) => {
                        return Self::build_http_response(status, hdrs, bytes);
                    }
                    Ok(Err((retryable, msg))) => {
                        if !retryable || (!is_get && attempt >= 1) {
                            return Err(anyhow::anyhow!("{msg}"));
                        }
                    }
                    Err(e) => return Err(e.into()),
                }

                // Re-check disk cache before sleeping in case prefetch or another task cached it
                if let Some(cp) = &cache_path
                    && let Ok(cached) = fs::read(cp)
                    && (Self::is_valid_image_bytes(&cached) || (!is_img && cached.len() > 64))
                {
                    return Self::build_http_response(200, Vec::new(), cached);
                }

                let backoff_ms = match attempt {
                    0 => 150,
                    1 => 350,
                    2 => 700,
                    3 => 1200,
                    4 => 2200,
                    _ => 3500,
                };
                attempt = attempt.saturating_add(1);
                smol::Timer::after(Duration::from_millis(backoff_ms)).await;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_is_deterministic_and_unique() {
        let k1 = ReqwestHttpClient::cache_key("https://yt3.googleusercontent.com/abc=w360-h360");
        let k2 = ReqwestHttpClient::cache_key("https://yt3.googleusercontent.com/abc=w360-h360");
        let k3 = ReqwestHttpClient::cache_key("https://yt3.googleusercontent.com/xyz=w360-h360");
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
        assert!(k1.ends_with(".bin"));
    }

    #[test]
    fn validates_real_image_headers_and_rejects_html() {
        let mut fake_jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F'];
        fake_jpeg.resize(128, 0);
        assert!(ReqwestHttpClient::is_valid_image_bytes(&fake_jpeg));

        let html = b"<html><body>403 Forbidden captive portal</body></html>".repeat(3);
        assert!(!ReqwestHttpClient::is_valid_image_bytes(&html));
        assert!(!ReqwestHttpClient::is_valid_image_bytes(&[0u8; 32]));
    }

    #[test]
    fn priority_orders_active_epoch_fresh_fifo_first() {
        let cur = 5;
        let stale = JobPriority { epoch: 4, tier: 0, attempt: 0, seq: 1 };
        let cur_first = JobPriority { epoch: 5, tier: 0, attempt: 0, seq: 10 };
        let cur_second = JobPriority { epoch: 5, tier: 0, attempt: 0, seq: 11 };
        let cur_retry = JobPriority { epoch: 5, tier: 1, attempt: 1, seq: 2 };

        assert!(cur_first.rank_key(cur) < cur_second.rank_key(cur));
        assert!(cur_second.rank_key(cur) < cur_retry.rank_key(cur));
        assert!(cur_retry.rank_key(cur) < stale.rank_key(cur));
    }

    #[test]
    fn cdn_hd_url_downgrade_preserves_non_hd_urls() {
        let hd = "https://yt3.googleusercontent.com/abc=w900-h900-l95-rj";
        assert_eq!(
            ReqwestHttpClient::downgrade_cdn_hd_url(hd).as_deref(),
            Some("https://yt3.googleusercontent.com/abc=w480-h480-l90-rj")
        );
        let std = "https://yt3.googleusercontent.com/abc=w360-h360-l90-rj";
        assert_eq!(ReqwestHttpClient::downgrade_cdn_hd_url(std), None);
    }
}
