use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, RANGE};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::models::{is_safe_https_url, is_valid_video_id};

const INITIAL_CHUNK_BYTES: usize = 524_288; // 512 KB: ~30s AAC audio + complete MP4 moov/sidx header
const STREAM_CHUNK_BYTES: usize = 1_048_576; // 1 MB per progressive Range request
const TAIL_PROBE_BYTES: u64 = 131_072;
const CACHE_TTL_SECS: u64 = 10 * 24 * 60 * 60;
const CACHE_TIMESTAMPS_FILE: &str = "cache_timestamps.json";

/// Live audio telemetry snapshot polled by the GPUI player bar & visualizer.
#[derive(Clone, Debug)]
pub struct AudioSnapshot {
    pub position_secs: f32,
    pub duration_secs: f32,
    pub is_playing: bool,
    pub is_loading: bool,
    pub ended_generation: u64,
    pub stalled_generation: u64,
    pub spectrum: [f32; 24],
}

struct StreamSharedState {
    data: Vec<u8>,
    tail_cache: BTreeMap<u64, Vec<u8>>,
    total_len: Option<u64>,
    finished: bool,
    cancelled: bool,
}

impl StreamSharedState {
    fn new(total_len: Option<u64>) -> Self {
        Self {
            data: Vec::with_capacity(INITIAL_CHUNK_BYTES),
            tail_cache: BTreeMap::new(),
            total_len,
            finished: false,
            cancelled: false,
        }
    }

    fn read_from_tail(&self, pos: u64, out: &mut [u8]) -> Option<usize> {
        for (&start, chunk) in &self.tail_cache {
            let end = start + chunk.len() as u64;
            if pos >= start && pos < end {
                let offset = (pos - start) as usize;
                let n = out.len().min(chunk.len() - offset);
                out[..n].copy_from_slice(&chunk[offset..offset + n]);
                return Some(n);
            }
        }
        None
    }
}

struct ProgressiveAudioReader {
    pos: u64,
    shared: Arc<(Mutex<StreamSharedState>, Condvar)>,
    token: u64,
    active_token: Arc<AtomicU64>,
    http: reqwest::blocking::Client,
    stream_url: String,
    headers: HeaderMap,
}

impl ProgressiveAudioReader {
    fn is_cancelled(&self, st: &StreamSharedState) -> bool {
        st.cancelled || self.active_token.load(Ordering::Relaxed) != self.token
    }

    fn fetch_on_demand_range(&self, start: u64, total: u64) -> Option<Vec<u8>> {
        if self.stream_url.is_empty() || start >= total {
            return None;
        }
        let end = (start + TAIL_PROBE_BYTES - 1).min(total - 1);
        let resp = self
            .http
            .get(&self.stream_url)
            .headers(self.headers.clone())
            .header(RANGE, format!("bytes={start}-{end}"))
            .timeout(Duration::from_secs(12))
            .send()
            .ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let bytes = resp.bytes().ok()?.to_vec();
        if bytes.is_empty() {
            None
        } else {
            Some(bytes)
        }
    }
}

impl Read for ProgressiveAudioReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        let (lock, cvar) = &*self.shared;
        loop {
            let (need_tail_total, is_done, cancelled, avail_seq, tail_hit) = {
                let st = lock.lock().unwrap();
                if self.is_cancelled(&st) {
                    (None, false, true, 0, None)
                } else {
                    let pos_usize = self.pos as usize;
                    if pos_usize < st.data.len() {
                        (None, false, false, st.data.len() - pos_usize, None)
                    } else if let Some(n) = st.read_from_tail(self.pos, buf) {
                        self.pos += n as u64;
                        return Ok(n);
                    } else if st.finished || st.total_len.is_some_and(|len| self.pos >= len) {
                        (None, true, false, 0, Some(0))
                    } else if let Some(total) = st.total_len
                        && !self.stream_url.is_empty()
                        && self.pos > st.data.len() as u64 + 65_536
                    {
                        (Some(total), false, false, 0, None)
                    } else {
                        (None, false, false, 0, None)
                    }
                }
            };

            if cancelled {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "audio stream cancelled",
                ));
            }
            if is_done {
                return Ok(tail_hit.unwrap_or(0));
            }
            if avail_seq > 0 {
                let st = lock.lock().unwrap();
                if self.is_cancelled(&st) {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "audio stream cancelled",
                    ));
                }
                let pos_usize = self.pos as usize;
                if pos_usize < st.data.len() {
                    let n = buf.len().min(st.data.len() - pos_usize);
                    buf[..n].copy_from_slice(&st.data[pos_usize..pos_usize + n]);
                    self.pos += n as u64;
                    return Ok(n);
                }
                continue;
            }

            if let Some(total) = need_tail_total {
                if let Some(chunk) = self.fetch_on_demand_range(self.pos, total) {
                    let mut st = lock.lock().unwrap();
                    st.tail_cache.insert(self.pos, chunk);
                    if let Some(n) = st.read_from_tail(self.pos, buf) {
                        self.pos += n as u64;
                        return Ok(n);
                    }
                }
            }

            let st = lock.lock().unwrap();
            if self.is_cancelled(&st) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "audio stream cancelled",
                ));
            }
            if (self.pos as usize) < st.data.len() || st.finished {
                continue;
            }
            let _ = cvar.wait_timeout(st, Duration::from_millis(120)).unwrap();
        }
    }
}

impl Seek for ProgressiveAudioReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let (lock, cvar) = &*self.shared;
        match pos {
            SeekFrom::Start(p) => {
                self.pos = p;
                Ok(p)
            }
            SeekFrom::Current(delta) => {
                let next = (self.pos as i128 + delta as i128).max(0) as u64;
                self.pos = next;
                Ok(next)
            }
            SeekFrom::End(delta) => {
                let mut st = lock.lock().unwrap();
                while st.total_len.is_none() && !st.finished && !self.is_cancelled(&st) {
                    let (guard, _) = cvar.wait_timeout(st, Duration::from_millis(120)).unwrap();
                    st = guard;
                }
                if self.is_cancelled(&st) {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "audio stream cancelled",
                    ));
                }
                let end = st.total_len.unwrap_or(st.data.len() as u64) as i128;
                let next = (end + delta as i128).max(0) as u64;
                self.pos = next;
                Ok(next)
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
struct EqDspConfig {
    enabled: bool,
    bands_db: [f32; 5],
    bass_boost: f32,
}

/// Pure-Rust WASAPI streaming player backed by `rodio` + `symphonia` with progressive HTTP streaming and 24-band spectrum analysis.
pub struct AudioEngine {
    _sink_handle: Option<MixerDeviceSink>,
    player: Option<Arc<Player>>,
    http: reqwest::blocking::Client,
    cache_dir: PathBuf,
    spectrum: Arc<Mutex<[f32; 24]>>,
    eq_dsp: Arc<Mutex<EqDspConfig>>,
    eq_gen: Arc<AtomicU64>,
    duration_secs: Arc<Mutex<f32>>,
    expected_duration_secs: Arc<Mutex<f32>>,
    pending_seek: Arc<Mutex<Option<(f32, Instant)>>>,
    loading: Arc<AtomicBool>,
    seeking: Arc<AtomicUsize>,
    has_active_track: Arc<AtomicBool>,
    stream_errored: Arc<AtomicBool>,
    track_token: Arc<AtomicU64>,
    ended_generation: Arc<AtomicU64>,
    stalled_generation: Arc<AtomicU64>,
    active_stream: Mutex<Option<Arc<(Mutex<StreamSharedState>, Condvar)>>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let sink_handle = DeviceSinkBuilder::open_default_sink().ok();
        let player = sink_handle
            .as_ref()
            .map(|h| Arc::new(Player::connect_new(h.mixer())));
        let cache_dir = std::env::temp_dir().join("Resona").join("audio_cache");
        let _ = fs::create_dir_all(&cache_dir);

        let http = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .no_proxy()
            .tcp_nodelay(true)
            .http2_adaptive_window(true)
            .pool_max_idle_per_host(8)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
            .build()
            .expect("audio reqwest client");

        let engine = Self {
            _sink_handle: sink_handle,
            player: player.clone(),
            http,
            cache_dir,
            spectrum: Arc::new(Mutex::new([0.0; 24])),
            eq_dsp: Arc::new(Mutex::new(EqDspConfig::default())),
            eq_gen: Arc::new(AtomicU64::new(0)),
            duration_secs: Arc::new(Mutex::new(0.0)),
            expected_duration_secs: Arc::new(Mutex::new(0.0)),
            pending_seek: Arc::new(Mutex::new(None)),
            loading: Arc::new(AtomicBool::new(false)),
            seeking: Arc::new(AtomicUsize::new(0)),
            has_active_track: Arc::new(AtomicBool::new(false)),
            stream_errored: Arc::new(AtomicBool::new(false)),
            track_token: Arc::new(AtomicU64::new(0)),
            ended_generation: Arc::new(AtomicU64::new(0)),
            stalled_generation: Arc::new(AtomicU64::new(0)),
            active_stream: Mutex::new(None),
        };

        if let Some(player_ref) = player {
            let has_active = engine.has_active_track.clone();
            let loading = engine.loading.clone();
            let seeking = engine.seeking.clone();
            let stream_errored = engine.stream_errored.clone();
            let dur_ref = engine.duration_secs.clone();
            let expected_dur_ref = engine.expected_duration_secs.clone();
            let ended_gen = engine.ended_generation.clone();
            let stalled_gen = engine.stalled_generation.clone();
            let spectrum = engine.spectrum.clone();
            std::thread::Builder::new()
                .name("resona-audio-monitor".into())
                .spawn(move || {
                    loop {
                        std::thread::sleep(Duration::from_millis(80));
                        let active = has_active.load(Ordering::Relaxed);
                        let is_loading = loading.load(Ordering::Relaxed)
                            || seeking.load(Ordering::Relaxed) > 0;
                        if active && !is_loading && player_ref.empty() {
                            has_active.store(false, Ordering::Relaxed);
                            *spectrum.lock().unwrap() = [0.0; 24];
                            let errored = stream_errored.swap(false, Ordering::Relaxed);
                            let dur = *dur_ref.lock().unwrap();
                            let expected_dur = *expected_dur_ref.lock().unwrap();
                            let pos = player_ref.get_pos().as_secs_f32();
                            if is_premature_stream_cutoff(errored, pos, dur, expected_dur) {
                                stalled_gen.fetch_add(1, Ordering::Relaxed);
                            } else {
                                ended_gen.fetch_add(1, Ordering::Relaxed);
                            }
                        } else if player_ref.is_paused() || !active {
                            let mut bars = spectrum.lock().unwrap();
                            for b in bars.iter_mut() {
                                *b *= 0.72;
                            }
                        }
                    }
                })
                .ok();
        }

        engine
    }

    pub fn set_loading(&self, val: bool) {
        self.loading.store(val, Ordering::Relaxed);
    }

    pub fn set_pending_duration(&self, secs: f32) {
        let clamped = secs.max(0.0);
        *self.duration_secs.lock().unwrap() = clamped;
        *self.expected_duration_secs.lock().unwrap() = clamped;
    }

    pub fn purge_track_cache(&self, video_id: &str) {
        if video_id.is_empty() {
            return;
        }
        let prefix = format!("{video_id}.");
        if let Ok(entries) = fs::read_dir(&self.cache_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
                {
                    let _ = fs::remove_file(p);
                }
            }
        }
    }

    pub fn next_token(&self) -> u64 {
        self.track_token.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn current_token(&self) -> u64 {
        self.track_token.load(Ordering::Relaxed)
    }

    pub fn cache_dir(&self) -> &std::path::Path {
        &self.cache_dir
    }

    pub fn cache_bytes_size(&self) -> u64 {
        fs::read_dir(&self.cache_dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum()
    }

    pub fn clear_cache(&self) {
        if let Ok(entries) = fs::read_dir(&self.cache_dir) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    fn timestamps_path(&self) -> PathBuf {
        self.cache_dir.join(CACHE_TIMESTAMPS_FILE)
    }

    fn load_timestamps(&self) -> HashMap<String, u64> {
        fs::read_to_string(self.timestamps_path())
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, u64>>(&s).ok())
            .unwrap_or_default()
    }

    fn save_timestamps(&self, map: &HashMap<String, u64>) {
        let path = self.timestamps_path();
        let tmp = self.cache_dir.join("cache_timestamps.json.tmp");
        if let Ok(json) = serde_json::to_string(map)
            && fs::write(&tmp, json.as_bytes()).is_ok()
            && fs::rename(&tmp, &path).is_err()
        {
            let _ = fs::write(&path, json.as_bytes());
            let _ = fs::remove_file(&tmp);
        }
    }

    pub fn touch_cache(&self, video_id: &str) {
        if !is_valid_video_id(video_id) {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut map = self.load_timestamps();
        map.insert(video_id.to_string(), now);
        self.save_timestamps(&map);
    }

    pub fn find_cached_file(&self, video_id: &str) -> Option<PathBuf> {
        if !is_valid_video_id(video_id) {
            return None;
        }
        for ext in ["m4a", "webm", "opus", "mp3", "mp4"] {
            let p = self.cache_dir.join(format!("{video_id}.{ext}"));
            if fs::metadata(&p)
                .ok()
                .is_some_and(|m| m.is_file() && m.len() > 4096)
            {
                return Some(p);
            }
        }
        None
    }

    pub fn evict_expired_cache(&self, protected_ids: &HashSet<String>) -> usize {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut map = self.load_timestamps();
        let mut removed = 0usize;
        if let Ok(entries) = fs::read_dir(&self.cache_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if name == CACHE_TIMESTAMPS_FILE || name.ends_with(".tmp") {
                    continue;
                }
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                if protected_ids.contains(stem) {
                    continue;
                }
                let last_seen = map.get(stem).copied().unwrap_or_else(|| {
                    entry
                        .metadata()
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(now)
                });
                map.entry(stem.to_string()).or_insert(last_seen);
                if now.saturating_sub(last_seen) > CACHE_TTL_SECS
                    && fs::remove_file(&path).is_ok()
                {
                    map.remove(stem);
                    removed += 1;
                }
            }
        }
        self.save_timestamps(&map);
        removed
    }

    pub fn play_local_path(
        &self,
        token: u64,
        path: &std::path::Path,
        fallback_duration: Option<u64>,
        volume: f32,
    ) -> Result<()> {
        if self.track_token.load(Ordering::Relaxed) != token {
            return Ok(());
        }
        self.play_file_decoded(token, path, fallback_duration, volume)
    }

    fn cancel_active_stream(&self) {
        if let Some(prev) = self.active_stream.lock().unwrap().take() {
            let (lock, cvar) = &*prev;
            lock.lock().unwrap().cancelled = true;
            cvar.notify_all();
        }
    }

    fn build_headers(raw: &HashMap<String, String>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (k, v) in raw {
            if let (Ok(name), Ok(val)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                headers.insert(name, val);
            }
        }
        headers
    }

    fn parse_content_range_total(header_val: Option<&str>) -> Option<u64> {
        let val = header_val?;
        let slash = val.rfind('/')?;
        val[slash + 1..].trim().parse::<u64>().ok()
    }

    pub fn play_resolved(
        &self,
        token: u64,
        stream: &crate::models::ResolvedStream,
        fallback_duration: Option<u64>,
        volume: f32,
    ) -> Result<()> {
        if self.track_token.load(Ordering::Relaxed) != token {
            return Ok(());
        }

        if let Some(local) = stream.local_path.as_deref() {
            let p = PathBuf::from(local);
            if p.exists() && fs::metadata(&p).map(|m| m.len() > 4096).unwrap_or(false) {
                return self.play_file_decoded(
                    token,
                    &p,
                    stream.duration_seconds.or(fallback_duration),
                    volume,
                );
            }
        }

        let safe_ext = stream
            .ext
            .as_deref()
            .filter(|e| e.chars().all(|c| c.is_ascii_alphanumeric()))
            .unwrap_or("m4a");
        if !is_valid_video_id(&stream.video_id) {
            anyhow::bail!("Invalid track identifier");
        }
        let cached_path = self
            .cache_dir
            .join(format!("{}.{safe_ext}", stream.video_id));
        if cached_path.exists()
            && fs::metadata(&cached_path)
                .map(|m| m.len() > 4096)
                .unwrap_or(false)
        {
            return self.play_file_decoded(
                token,
                &cached_path,
                stream.duration_seconds.or(fallback_duration),
                volume,
            );
        }

        self.stream_and_play(
            token,
            stream,
            &cached_path,
            stream.duration_seconds.or(fallback_duration),
            volume,
        )
    }

    fn stream_and_play(
        &self,
        token: u64,
        stream: &crate::models::ResolvedStream,
        cached_path: &PathBuf,
        fallback_duration: Option<u64>,
        volume: f32,
    ) -> Result<()> {
        if stream.url.is_empty() || !is_safe_https_url(&stream.url) {
            anyhow::bail!("Audio stream URL unavailable for {}", stream.video_id);
        }

        self.cancel_active_stream();
        if self.track_token.load(Ordering::Relaxed) != token {
            return Ok(());
        }

        let headers = Self::build_headers(&stream.http_headers);
        let range_end = INITIAL_CHUNK_BYTES - 1;
        let resp = self
            .http
            .get(&stream.url)
            .headers(headers.clone())
            .header(RANGE, format!("bytes=0-{range_end}"))
            .timeout(Duration::from_secs(12))
            .send()
            .context("opening progressive audio stream")?;

        let status = resp.status();
        if !status.is_success() {
            anyhow::bail!("Stream returned HTTP {}", status);
        }

        let cr_total = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| Self::parse_content_range_total(Some(s)));
        let cl_len = resp
            .headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok());

        let total_len = cr_total
            .or(stream.filesize)
            .or_else(|| if status.as_u16() == 200 { cl_len } else { None });

        let shared = Arc::new((Mutex::new(StreamSharedState::new(total_len)), Condvar::new()));
        *self.active_stream.lock().unwrap() = Some(shared.clone());

        let mut remaining_200_reader: Option<reqwest::blocking::Response> = None;
        if status.as_u16() == 206 {
            let initial_bytes = resp.bytes().context("reading initial audio chunk")?.to_vec();
            let mut st = shared.0.lock().unwrap();
            st.data.extend_from_slice(&initial_bytes);
            if total_len.is_some_and(|len| st.data.len() as u64 >= len) {
                let cur_len = st.data.len() as u64;
                st.finished = true;
                st.total_len.get_or_insert(cur_len);
            }
        } else {
            let mut resp_reader = resp;
            let mut buf = [0u8; 16_384];
            loop {
                if self.track_token.load(Ordering::Relaxed) != token {
                    return Ok(());
                }
                match resp_reader.read(&mut buf) {
                    Ok(0) => {
                        let mut st = shared.0.lock().unwrap();
                        let cur_len = st.data.len() as u64;
                        st.finished = true;
                        st.total_len.get_or_insert(cur_len);
                        break;
                    }
                    Ok(n) => {
                        let mut st = shared.0.lock().unwrap();
                        st.data.extend_from_slice(&buf[..n]);
                        if st.data.len() >= INITIAL_CHUNK_BYTES {
                            break;
                        }
                    }
                    Err(err) => return Err(err).context("reading initial stream bytes"),
                }
            }
            if !shared.0.lock().unwrap().finished {
                remaining_200_reader = Some(resp_reader);
            }
        }

        // Spawn persistent continuation downloader so playback starts immediately on first 128 KB
        let is_already_finished = shared.0.lock().unwrap().finished;
        if !is_already_finished {
            let bg_shared = shared.clone();
            let bg_http = self.http.clone();
            let bg_url = stream.url.clone();
            let bg_headers = headers.clone();
            let bg_token = self.track_token.clone();
            let bg_errored = self.stream_errored.clone();
            let bg_cache_path = cached_path.clone();
            std::thread::Builder::new()
                .name("resona-stream-dl".into())
                .spawn(move || {
                    Self::background_stream_worker(
                        token,
                        bg_token,
                        bg_errored,
                        bg_shared,
                        bg_http,
                        bg_url,
                        bg_headers,
                        bg_cache_path,
                        remaining_200_reader,
                    );
                })
                .ok();
        } else {
            Self::persist_completed_cache(&shared.0.lock().unwrap().data, cached_path);
        }

        if self.track_token.load(Ordering::Relaxed) != token {
            self.cancel_active_stream();
            return Ok(());
        }

        let reader = ProgressiveAudioReader {
            pos: 0,
            shared: shared.clone(),
            token,
            active_token: self.track_token.clone(),
            http: self.http.clone(),
            stream_url: stream.url.clone(),
            headers,
        };

        let decoder = Decoder::try_from(BufReader::new(reader))
            .context("failed to decode progressive audio container")?;

        let Some(player) = &self.player else {
            return Err(anyhow::anyhow!("No Windows audio output device available"));
        };
        if self.track_token.load(Ordering::Relaxed) != token {
            self.cancel_active_stream();
            return Ok(());
        }

        let expected = fallback_duration
            .map(|s| s as f32)
            .filter(|d| *d > 0.0)
            .unwrap_or_else(|| *self.expected_duration_secs.lock().unwrap());
        let dur = resolve_effective_duration(
            decoder.total_duration().map(|d| d.as_secs_f32()),
            expected,
        );

        *self.duration_secs.lock().unwrap() = dur;
        *self.pending_seek.lock().unwrap() = None;

        player.clear();
        player.set_volume(volume.clamp(0.0, 1.0));
        player.append(SpectrumSource::new(
            decoder,
            self.spectrum.clone(),
            self.eq_dsp.clone(),
            self.eq_gen.clone(),
        ));
        player.play();
        self.has_active_track.store(true, Ordering::Relaxed);
        self.loading.store(false, Ordering::Relaxed);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn background_stream_worker(
        token: u64,
        active_token: Arc<AtomicU64>,
        stream_errored: Arc<AtomicBool>,
        shared: Arc<(Mutex<StreamSharedState>, Condvar)>,
        http: reqwest::blocking::Client,
        stream_url: String,
        headers: HeaderMap,
        cached_path: PathBuf,
        mut open_200_reader: Option<reqwest::blocking::Response>,
    ) {
        let (lock, cvar) = &*shared;
        let is_aborted = || -> bool {
            active_token.load(Ordering::Relaxed) != token || lock.lock().unwrap().cancelled
        };

        // Drain open HTTP 200 reader first if the server returned 200 instead of 206.
        if let Some(mut reader) = open_200_reader.take() {
            let mut buf = [0u8; 32_768];
            loop {
                if is_aborted() {
                    return;
                }
                match reader.read(&mut buf) {
                    Ok(0) => {
                        let mut st = lock.lock().unwrap();
                        let cur_len = st.data.len() as u64;
                        st.finished = true;
                        st.total_len.get_or_insert(cur_len);
                        cvar.notify_all();
                        Self::persist_completed_cache(&st.data, &cached_path);
                        return;
                    }
                    Ok(n) => {
                        let mut st = lock.lock().unwrap();
                        st.data.extend_from_slice(&buf[..n]);
                        cvar.notify_all();
                    }
                    Err(_) => break, // Fall through to Range-resume retry loop below
                }
            }
        }

        let mut backoff_ms: u64 = 350;
        let mut forbidden_retries: u32 = 0;

        loop {
            if is_aborted() {
                return;
            }
            let (offset, total_len) = {
                let st = lock.lock().unwrap();
                if st.finished || st.total_len.is_some_and(|len| st.data.len() as u64 >= len) {
                    let mut st_mut = st;
                    st_mut.finished = true;
                    cvar.notify_all();
                    Self::persist_completed_cache(&st_mut.data, &cached_path);
                    return;
                }
                (st.data.len() as u64, st.total_len)
            };

            let end = total_len
                .map(|len| (offset + STREAM_CHUNK_BYTES as u64 - 1).min(len - 1))
                .unwrap_or(offset + STREAM_CHUNK_BYTES as u64 - 1);

            let res = http
                .get(&stream_url)
                .headers(headers.clone())
                .header(RANGE, format!("bytes={offset}-{end}"))
                .timeout(Duration::from_secs(12))
                .send();

            let mut succeeded = false;
            match res {
                Ok(resp) => {
                    let code = resp.status().as_u16();
                    if code == 403 || code == 404 || code == 410 {
                        forbidden_retries += 1;
                        if forbidden_retries >= 3 {
                            if active_token.load(Ordering::Relaxed) == token {
                                stream_errored.store(true, Ordering::Relaxed);
                            }
                            let mut st = lock.lock().unwrap();
                            st.cancelled = true;
                            cvar.notify_all();
                            return;
                        }
                    } else if code == 206 {
                        let parsed_total = resp
                            .headers()
                            .get("content-range")
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| Self::parse_content_range_total(Some(s)));
                        if let Ok(bytes) = resp.bytes() {
                            let mut st = lock.lock().unwrap();
                            if let Some(t) = parsed_total {
                                st.total_len = Some(t);
                            }
                            if !bytes.is_empty() {
                                st.data.extend_from_slice(&bytes);
                            }
                            if bytes.is_empty()
                                || st.total_len.is_some_and(|t| st.data.len() as u64 >= t)
                            {
                                st.finished = true;
                                cvar.notify_all();
                                Self::persist_completed_cache(&st.data, &cached_path);
                                return;
                            }
                            cvar.notify_all();
                            succeeded = true;
                        }
                    } else if code == 200 {
                        if let Ok(bytes) = resp.bytes() {
                            if bytes.len() > offset as usize {
                                let mut st = lock.lock().unwrap();
                                st.data.extend_from_slice(&bytes[offset as usize..]);
                                let cur_len = st.data.len() as u64;
                                st.finished = true;
                                st.total_len.get_or_insert(cur_len);
                                cvar.notify_all();
                                Self::persist_completed_cache(&st.data, &cached_path);
                                return;
                            }
                        }
                    }
                }
                Err(_) => {}
            }

            if succeeded {
                backoff_ms = 350;
                forbidden_retries = 0;
            } else {
                let mut waited = 0u64;
                while waited < backoff_ms {
                    if is_aborted() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                    waited += 100;
                }
                backoff_ms = (backoff_ms * 2).min(5000);
            }
        }
    }

    fn persist_completed_cache(data: &[u8], cached_path: &PathBuf) {
        if data.len() <= 4096 || cached_path.exists() {
            return;
        }
        let mut part_name = cached_path.as_os_str().to_os_string();
        part_name.push(".part");
        let tmp_path = PathBuf::from(part_name);
        if fs::write(&tmp_path, data).is_ok() {
            let _ = fs::rename(&tmp_path, cached_path);
        }
    }

    fn play_file_decoded(
        &self,
        token: u64,
        cached_path: &std::path::Path,
        fallback_duration: Option<u64>,
        volume: f32,
    ) -> Result<()> {
        let Some(player) = &self.player else {
            return Err(anyhow::anyhow!("No Windows audio output device available"));
        };

        if self.track_token.load(Ordering::Relaxed) != token {
            return Ok(());
        }

        let file = File::open(cached_path)?;
        let decoder = Decoder::try_from(BufReader::new(file))
            .context("failed to decode audio container")?;

        let expected = fallback_duration
            .map(|s| s as f32)
            .filter(|d| *d > 0.0)
            .unwrap_or_else(|| *self.expected_duration_secs.lock().unwrap());
        let dur = resolve_effective_duration(
            decoder.total_duration().map(|d| d.as_secs_f32()),
            expected,
        );

        *self.duration_secs.lock().unwrap() = dur;
        *self.pending_seek.lock().unwrap() = None;

        player.clear();
        player.set_volume(volume.clamp(0.0, 1.0));
        let tapped = SpectrumSource::new(
            decoder,
            self.spectrum.clone(),
            self.eq_dsp.clone(),
            self.eq_gen.clone(),
        );
        player.append(tapped);
        player.play();
        self.has_active_track.store(true, Ordering::Relaxed);
        self.loading.store(false, Ordering::Relaxed);
        Ok(())
    }

    pub fn toggle_play_pause(&self) -> bool {
        let Some(player) = &self.player else {
            return false;
        };
        if player.is_paused() {
            player.play();
            true
        } else {
            player.pause();
            false
        }
    }

    pub fn play(&self) {
        if let Some(player) = &self.player {
            player.play();
        }
    }

    pub fn pause(&self) {
        if let Some(player) = &self.player {
            player.pause();
        }
    }

    pub fn stop(&self) {
        self.cancel_active_stream();
        self.has_active_track.store(false, Ordering::Relaxed);
        self.stream_errored.store(false, Ordering::Relaxed);
        self.loading.store(false, Ordering::Relaxed);
        *self.duration_secs.lock().unwrap() = 0.0;
        *self.pending_seek.lock().unwrap() = None;
        if let Some(player) = &self.player {
            player.clear();
        }
        *self.spectrum.lock().unwrap() = [0.0; 24];
    }

    pub fn set_volume(&self, volume: f32) {
        if let Some(player) = &self.player {
            player.set_volume(volume.clamp(0.0, 1.0));
        }
    }

    pub fn set_eq(&self, enabled: bool, bands_db: [f32; 5], bass_boost: f32) {
        if let Ok(mut guard) = self.eq_dsp.lock() {
            guard.enabled = enabled;
            for (i, v) in bands_db.iter().enumerate() {
                guard.bands_db[i] = v.clamp(-12.0, 12.0);
            }
            guard.bass_boost = bass_boost.clamp(0.0, 1.0);
        }
        self.eq_gen.fetch_add(1, Ordering::Relaxed);
    }

    pub fn seek(&self, seconds: f32) {
        let Some(player) = &self.player else {
            return;
        };
        let clamped = seconds.max(0.0);
        *self.pending_seek.lock().unwrap() = Some((clamped, Instant::now()));
        self.seeking.fetch_add(1, Ordering::Relaxed);
        let guard = SeekGuard {
            seeking: self.seeking.clone(),
        };
        let player_ref = player.clone();
        let pending_ref = self.pending_seek.clone();
        let target = Duration::from_secs_f32(clamped);
        std::thread::spawn(move || {
            let _guard = guard;
            let _ = player_ref.try_seek(target);
            *pending_ref.lock().unwrap() = None;
        });
    }

    pub fn snapshot(&self) -> AudioSnapshot {
        let (position_secs, is_playing) = match &self.player {
            Some(p) => {
                let pos = match *self.pending_seek.lock().unwrap() {
                    Some((target, ts)) if ts.elapsed() < Duration::from_secs(2) => target,
                    _ => p.get_pos().as_secs_f32(),
                };
                let playing = self.has_active_track.load(Ordering::Relaxed) && !p.is_paused();
                (pos, playing)
            }
            None => (0.0, false),
        };
        AudioSnapshot {
            position_secs,
            duration_secs: *self.duration_secs.lock().unwrap(),
            is_playing,
            is_loading: self.loading.load(Ordering::Relaxed)
                || self.seeking.load(Ordering::Relaxed) > 0,
            ended_generation: self.ended_generation.load(Ordering::Relaxed),
            stalled_generation: self.stalled_generation.load(Ordering::Relaxed),
            spectrum: *self.spectrum.lock().unwrap(),
        }
    }
}

struct SeekGuard {
    seeking: Arc<AtomicUsize>,
}

impl Drop for SeekGuard {
    fn drop(&mut self) {
        self.seeking.fetch_sub(1, Ordering::Relaxed);
    }
}

pub fn resolve_effective_duration(decoder_dur: Option<f32>, expected: f32) -> f32 {
    if expected > 15.0 {
        decoder_dur
            .filter(|d| *d >= expected * 0.85)
            .unwrap_or(expected)
    } else {
        decoder_dur.unwrap_or(expected)
    }
}

pub fn is_premature_stream_cutoff(
    stream_errored: bool,
    position_secs: f32,
    duration_secs: f32,
    expected_duration_secs: f32,
) -> bool {
    if stream_errored {
        return true;
    }
    let effective_dur = duration_secs.max(expected_duration_secs);
    effective_dur > 15.0 && position_secs < 14.0 && position_secs + 8.0 < effective_dur
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_decoder_duration_does_not_override_expected_duration() {
        assert_eq!(resolve_effective_duration(Some(65.0), 225.0), 225.0);
        assert_eq!(resolve_effective_duration(None, 225.0), 225.0);
        assert_eq!(resolve_effective_duration(Some(224.2), 225.0), 224.2);
        assert_eq!(resolve_effective_duration(Some(9.5), 0.0), 9.5);
    }

    #[test]
    fn premature_stream_cutoff_detected_for_short_cutoffs() {
        assert!(is_premature_stream_cutoff(true, 45.0, 200.0, 200.0));
        assert!(is_premature_stream_cutoff(false, 1.4, 210.0, 210.0));
        assert!(is_premature_stream_cutoff(false, 1.4, 2.0, 210.0));
        assert!(!is_premature_stream_cutoff(false, 208.5, 210.0, 210.0));
        assert!(!is_premature_stream_cutoff(false, 9.0, 10.0, 10.0));
    }

    #[test]
    fn seek_guard_decrements_on_drop_and_unwind() {
        let seeking = Arc::new(AtomicUsize::new(0));
        seeking.fetch_add(1, Ordering::Relaxed);
        {
            let _g = SeekGuard {
                seeking: seeking.clone(),
            };
            assert_eq!(seeking.load(Ordering::Relaxed), 1);
        }
        assert_eq!(seeking.load(Ordering::Relaxed), 0);

        seeking.fetch_add(1, Ordering::Relaxed);
        let s_clone = seeking.clone();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _g = SeekGuard { seeking: s_clone };
            panic!("simulated seek panic");
        }));
        assert_eq!(seeking.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn probe_downloaded_m4a_if_present() {
        let p = std::env::temp_dir().join("pm_rodio_probe.m4a");
        if !p.exists() {
            return;
        }
        let f = File::open(&p).expect("open probe m4a");
        let dec = Decoder::try_from(BufReader::new(f)).expect("rodio Decoder failed on yt-dlp DASH m4a");
        let dur = dec.total_duration();
        let ch = dec.channels();
        let sr = dec.sample_rate();
        println!("RODIO_PROBE_OK dur={:?} ch={} sr={}", dur, ch, sr);
        assert!(sr.get() >= 8000);
        let first_samples: Vec<f32> = dec.take(256).collect();
        assert_eq!(first_samples.len(), 256);
    }

    #[test]
    fn progressive_reader_streams_and_seeks_concurrently() {
        let total_size = 262_144u64;
        let shared = Arc::new((
            Mutex::new(StreamSharedState::new(Some(total_size))),
            Condvar::new(),
        ));
        {
            let mut st = shared.0.lock().unwrap();
            st.data.extend(vec![0xAA; 65_536]);
        }

        let active_token = Arc::new(AtomicU64::new(7));
        let mut reader = ProgressiveAudioReader {
            pos: 0,
            shared: shared.clone(),
            token: 7,
            active_token: active_token.clone(),
            http: reqwest::blocking::Client::new(),
            stream_url: String::new(),
            headers: HeaderMap::new(),
        };

        assert_eq!(reader.seek(SeekFrom::End(-16)).unwrap(), total_size - 16);
        assert_eq!(reader.seek(SeekFrom::Start(65_500)).unwrap(), 65_500);

        let bg = shared.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            let mut st = bg.0.lock().unwrap();
            st.data.extend(vec![0xBB; 65_536]);
            st.finished = true;
            bg.1.notify_all();
        });

        let mut buf = [0u8; 64];
        let mut read_total = 0;
        while read_total < 64 {
            let n = reader.read(&mut buf[read_total..]).unwrap();
            assert!(n > 0);
            read_total += n;
        }
        assert!(buf[..36].iter().all(|&b| b == 0xAA));
        assert!(buf[36..].iter().all(|&b| b == 0xBB));
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    bypass: bool,
}

impl BiquadCoeffs {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            bypass: true,
        }
    }

    fn peaking(sample_rate: f32, freq_hz: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 || freq_hz >= sample_rate * 0.45 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq_hz / sample_rate.max(8000.0);
        let (sin_w, cos_w) = w0.sin_cos();
        let alpha = sin_w / (2.0 * q);
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            bypass: false,
        }
    }

    fn low_shelf(sample_rate: f32, freq_hz: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 || freq_hz >= sample_rate * 0.45 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq_hz / sample_rate.max(8000.0);
        let (sin_w, cos_w) = w0.sin_cos();
        let slope = 0.707_f32;
        let alpha = sin_w / 2.0 * ((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).max(0.01).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            bypass: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, c: BiquadCoeffs, x0: f32) -> f32 {
        if c.bypass {
            return x0;
        }
        let y0 = c.b0 * x0 + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x0;
        self.y2 = self.y1;
        self.y1 = y0;
        y0
    }
}

/// Lightweight inline audio tap computing 24 pseudo-frequency energy bands + real-time 5-band biquad EQ & Bass Boost.
struct SpectrumSource<S> {
    inner: S,
    spectrum: Arc<Mutex<[f32; 24]>>,
    eq_dsp: Arc<Mutex<EqDspConfig>>,
    eq_gen: Arc<AtomicU64>,
    cached_gen: u64,
    eq_active: bool,
    channels: usize,
    sample_rate: f32,
    coeffs: [BiquadCoeffs; 6],
    states: Vec<[BiquadState; 6]>,
    sample_idx: usize,
    accum: [f32; 24],
    counts: [u32; 24],
}

impl<S> SpectrumSource<S>
where
    S: Source<Item = f32>,
{
    fn new(
        inner: S,
        spectrum: Arc<Mutex<[f32; 24]>>,
        eq_dsp: Arc<Mutex<EqDspConfig>>,
        eq_gen: Arc<AtomicU64>,
    ) -> Self {
        let channels = inner.channels().get().max(1) as usize;
        let sample_rate = inner.sample_rate().get().max(8000) as f32;
        let mut src = Self {
            inner,
            spectrum,
            eq_dsp,
            eq_gen,
            cached_gen: u64::MAX,
            eq_active: false,
            channels,
            sample_rate,
            coeffs: [BiquadCoeffs::identity(); 6],
            states: vec![[BiquadState::default(); 6]; channels],
            sample_idx: 0,
            accum: [0.0; 24],
            counts: [0; 24],
        };
        src.sync_eq_if_changed();
        src
    }

    fn sync_eq_if_changed(&mut self) {
        let generation = self.eq_gen.load(Ordering::Relaxed);
        if generation == self.cached_gen {
            return;
        }
        self.cached_gen = generation;
        let cfg = self.eq_dsp.lock().map(|g| g.clone()).unwrap_or_default();
        self.eq_active = cfg.enabled;
        if cfg.enabled {
            const FREQS: [f32; 5] = [60.0, 230.0, 910.0, 3600.0, 14000.0];
            for (i, &freq) in FREQS.iter().enumerate() {
                self.coeffs[i] = BiquadCoeffs::peaking(self.sample_rate, freq, 1.0, cfg.bands_db[i]);
            }
            let boost_db = (cfg.bass_boost * 9.0).clamp(0.0, 9.0);
            self.coeffs[5] = BiquadCoeffs::low_shelf(self.sample_rate, 85.0, boost_db);
        } else {
            self.coeffs = [BiquadCoeffs::identity(); 6];
        }
    }
}

impl<S> Iterator for SpectrumSource<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let raw_sample = self.inner.next()?;
        let idx = self.sample_idx;
        self.sample_idx = self.sample_idx.wrapping_add(1);

        if idx % 512 == 0 {
            self.sync_eq_if_changed();
        }
        let sample = if self.eq_active {
            let ch = idx % self.channels.max(1);
            let mut s = raw_sample;
            if let Some(ch_states) = self.states.get_mut(ch) {
                for b in 0..6 {
                    s = ch_states[b].process(self.coeffs[b], s);
                }
            }
            if s.abs() > 0.92 {
                s.tanh()
            } else {
                s
            }
        } else {
            raw_sample
        };

        // Spread sequential time-window harmonics across 24 visual bands cleanly without FFT cost.
        let band = (idx / 3 + ((idx * 7) % 5)) % 24;
        self.accum[band] += sample * sample;
        self.counts[band] += 1;

        if idx % 2048 == 2047 {
            if let Ok(mut guard) = self.spectrum.try_lock() {
                for b in 0..24 {
                    let cnt = self.counts[b].max(1) as f32;
                    let rms = (self.accum[b] / cnt).sqrt();
                    let scaled = (rms * 3.8).clamp(0.04, 1.0);
                    guard[b] = guard[b] * 0.45 + scaled * 0.55;
                    self.accum[b] = 0.0;
                    self.counts[b] = 0;
                }
            } else {
                self.accum = [0.0; 24];
                self.counts = [0; 24];
            }
        }
        Some(sample)
    }
}

impl<S> Source for SpectrumSource<S>
where
    S: Source<Item = f32>,
{
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(pos)
    }
}
