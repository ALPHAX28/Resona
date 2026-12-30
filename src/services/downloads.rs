use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

use crate::models::{AppConfig, TrackItem, is_safe_https_url, is_valid_video_id};

const MAX_DOWNLOAD_BYTES: u64 = 150 * 1024 * 1024;
const MAX_ARTWORK_BYTES: u64 = 10 * 1024 * 1024;
const CHUNK_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct DownloadManifest {
    #[serde(default)]
    tracks: Vec<TrackItem>,
}

/// Manages permanent user-initiated offline downloads inside `%APPDATA%/Resona/downloads/`.
/// Completely isolated from the 10-day auto-evicting playback cache in `%TEMP%/Resona/audio_cache/`.
#[derive(Clone)]
pub struct DesktopDownloads {
    dir: PathBuf,
    http: reqwest::blocking::Client,
    inner: Arc<Mutex<DownloadInner>>,
}

struct DownloadInner {
    tracks: Vec<TrackItem>,
    downloading_ids: HashSet<String>,
}

impl DesktopDownloads {
    pub fn new() -> Self {
        let dir = AppConfig::dir().join("downloads");
        let _ = fs::create_dir_all(&dir);
        let http = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(12))
            .timeout(Duration::from_secs(60))
            .no_proxy()
            .tcp_nodelay(true)
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
            .build()
            .expect("downloads reqwest client");

        let mut svc = Self {
            dir,
            http,
            inner: Arc::new(Mutex::new(DownloadInner {
                tracks: Vec::new(),
                downloading_ids: HashSet::new(),
            })),
        };
        svc.reload();
        svc
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn manifest_path(&self) -> PathBuf {
        self.dir.join("manifest.json")
    }

    fn safe_child(&self, video_id: &str, ext: &str) -> Option<PathBuf> {
        if !is_valid_video_id(video_id) {
            return None;
        }
        let target = self.dir.join(format!("{video_id}.{ext}"));
        if target.parent()? != self.dir.as_path() {
            return None;
        }
        Some(target)
    }

    fn audio_path(&self, video_id: &str) -> Option<PathBuf> {
        self.safe_child(video_id, "audio")
    }

    fn artwork_path(&self, video_id: &str) -> Option<PathBuf> {
        self.safe_child(video_id, "img")
    }

    fn persist_locked(&self, tracks: &[TrackItem]) {
        let path = self.manifest_path();
        let tmp = self.dir.join("manifest.json.tmp");
        let Ok(json) = serde_json::to_string_pretty(&DownloadManifest {
            tracks: tracks.to_vec(),
        }) else {
            return;
        };
        if fs::write(&tmp, json.as_bytes()).is_ok() {
            if fs::rename(&tmp, &path).is_err() {
                let _ = fs::write(&path, json.as_bytes());
                let _ = fs::remove_file(&tmp);
            }
        }
    }

    pub fn reload(&mut self) {
        let raw = fs::read_to_string(self.manifest_path()).unwrap_or_default();
        let parsed = serde_json::from_str::<DownloadManifest>(&raw)
            .map(|m| m.tracks)
            .unwrap_or_default();
        let valid: Vec<TrackItem> = parsed
            .into_iter()
            .filter(|t| {
                self.audio_path(&t.video_id)
                    .and_then(|p| fs::metadata(p).ok())
                    .is_some_and(|m| m.is_file() && m.len() > 0)
            })
            .collect();
        let mut guard = self.inner.lock().unwrap();
        let changed = guard.tracks.len() != valid.len();
        guard.tracks = valid;
        if changed {
            self.persist_locked(&guard.tracks);
        }
    }

    pub fn tracks(&self) -> Vec<TrackItem> {
        self.inner.lock().unwrap().tracks.clone()
    }

    pub fn downloaded_ids(&self) -> HashSet<String> {
        self.inner
            .lock()
            .unwrap()
            .tracks
            .iter()
            .map(|t| t.video_id.clone())
            .collect()
    }

    pub fn is_downloaded(&self, video_id: &str) -> bool {
        self.audio_path(video_id)
            .and_then(|p| fs::metadata(p).ok())
            .is_some_and(|m| m.is_file() && m.len() > 0)
    }

    pub fn is_downloading(&self, video_id: &str) -> bool {
        self.inner.lock().unwrap().downloading_ids.contains(video_id)
    }

    pub fn local_file_for(&self, video_id: &str) -> Option<PathBuf> {
        self.audio_path(video_id).filter(|p| {
            fs::metadata(p)
                .ok()
                .is_some_and(|m| m.is_file() && m.len() > 0)
        })
    }

    pub fn total_size_bytes(&self) -> u64 {
        fs::read_dir(&self.dir)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| !e.file_name().to_string_lossy().ends_with(".tmp"))
            .filter_map(|e| e.metadata().ok().filter(|m| m.is_file()).map(|m| m.len()))
            .sum()
    }

    pub fn download_track(
        &self,
        track: &TrackItem,
        stream_url: &str,
        headers: &std::collections::HashMap<String, String>,
        known_filesize: Option<u64>,
        on_progress: Option<&(dyn Fn(u64, u64) + Send + Sync)>,
    ) -> Result<PathBuf> {
        if !is_valid_video_id(&track.video_id) {
            return Err(anyhow!("Invalid track ID"));
        }
        if !is_safe_https_url(stream_url) {
            return Err(anyhow!("Insecure stream URL"));
        }
        let target = self
            .audio_path(&track.video_id)
            .ok_or_else(|| anyhow!("Invalid download destination"))?;
        if fs::metadata(&target)
            .ok()
            .is_some_and(|m| m.is_file() && m.len() > 0)
        {
            return Ok(target);
        }
        if let Some(total) = known_filesize
            && total > MAX_DOWNLOAD_BYTES
        {
            return Err(anyhow!("File exceeds maximum download size"));
        }

        {
            let mut guard = self.inner.lock().unwrap();
            if !guard.downloading_ids.insert(track.video_id.clone()) {
                return Ok(target);
            }
        }

        let tmp = self.dir.join(format!("{}.audio.tmp", track.video_id));
        let res = self.download_chunked(&tmp, stream_url, headers, known_filesize, on_progress);
        let outcome = match res {
            Ok(()) => {
                if fs::rename(&tmp, &target).is_err() {
                    fs::copy(&tmp, &target)?;
                    let _ = fs::remove_file(&tmp);
                }
                let saved_track = self.save_artwork_best_effort(track);
                let mut guard = self.inner.lock().unwrap();
                let mut next = vec![saved_track];
                next.extend(
                    guard
                        .tracks
                        .iter()
                        .filter(|t| t.video_id != track.video_id)
                        .cloned(),
                );
                guard.tracks = next;
                self.persist_locked(&guard.tracks);
                Ok(target)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                Err(e)
            }
        };

        self.inner
            .lock()
            .unwrap()
            .downloading_ids
            .remove(&track.video_id);
        outcome
    }

    fn download_chunked(
        &self,
        tmp: &Path,
        stream_url: &str,
        headers: &std::collections::HashMap<String, String>,
        known_filesize: Option<u64>,
        on_progress: Option<&(dyn Fn(u64, u64) + Send + Sync)>,
    ) -> Result<()> {
        let mut out = fs::File::create(tmp)?;
        let mut offset = 0u64;
        let mut expected_total = known_filesize.filter(|&n| n > 0);
        let mut buf = vec![0u8; 32 * 1024];
        let mut last_notify = std::time::Instant::now() - Duration::from_secs(1);

        while expected_total.is_none_or(|t| offset < t) {
            let end = expected_total
                .map(|t| (offset + CHUNK_BYTES - 1).min(t - 1))
                .unwrap_or(offset + CHUNK_BYTES - 1);
            let mut req = self.http.get(stream_url);
            for (k, v) in headers {
                if !k.eq_ignore_ascii_case("range") && !v.contains('\r') && !v.contains('\n') {
                    req = req.header(k.as_str(), v.as_str());
                }
            }
            req = req.header("Range", format!("bytes={offset}-{end}"));
            let mut resp = req.send()?;
            let status = resp.status();
            if status.as_u16() == 416 && offset > 0 {
                break;
            }
            if !status.is_success() {
                return Err(anyhow!("Download HTTP {}", status.as_u16()));
            }
            if expected_total.is_none() {
                if let Some(cr) = resp.headers().get("content-range").and_then(|v| v.to_str().ok())
                    && let Some(total) = cr.rsplit('/').next().and_then(|s| s.parse::<u64>().ok())
                    && total > 0
                {
                    if total > MAX_DOWNLOAD_BYTES {
                        return Err(anyhow!("File exceeds maximum download size"));
                    }
                    expected_total = Some(total);
                } else if status.as_u16() == 200
                    && let Some(len) = resp.content_length().filter(|&n| n > 0)
                {
                    if len > MAX_DOWNLOAD_BYTES {
                        return Err(anyhow!("File exceeds maximum download size"));
                    }
                    expected_total = Some(len);
                }
            }

            let mut chunk_read = 0u64;
            loop {
                let n = resp.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                chunk_read += n as u64;
                if offset + chunk_read > MAX_DOWNLOAD_BYTES {
                    return Err(anyhow!("File exceeds maximum download size"));
                }
                out.write_all(&buf[..n])?;
                if let Some(cb) = on_progress
                    && last_notify.elapsed() >= Duration::from_millis(200)
                {
                    last_notify = std::time::Instant::now();
                    cb(offset + chunk_read, expected_total.unwrap_or(0));
                }
            }
            if status.as_u16() == 200 {
                offset += chunk_read;
                break;
            }
            offset += chunk_read;
            if chunk_read == 0 {
                break;
            }
        }
        out.flush()?;
        if let Some(cb) = on_progress {
            cb(offset, expected_total.unwrap_or(offset));
        }
        if offset == 0 {
            return Err(anyhow!("Downloaded file is empty"));
        }
        Ok(())
    }

    fn save_artwork_best_effort(&self, track: &TrackItem) -> TrackItem {
        let mut saved = track.clone();
        if let Some(url) = track.thumbnail_url.as_deref()
            && is_safe_https_url(url)
            && let Some(art_path) = self.artwork_path(&track.video_id)
        {
            let art_tmp = self.dir.join(format!("{}.img.tmp", track.video_id));
            let ok = (|| -> Result<bool> {
                let mut resp = self.http.get(url).send()?;
                if !resp.status().is_success() {
                    return Ok(false);
                }
                let mut out = fs::File::create(&art_tmp)?;
                let mut total = 0u64;
                let mut buf = vec![0u8; 16 * 1024];
                loop {
                    let n = resp.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    total += n as u64;
                    if total > MAX_ARTWORK_BYTES {
                        return Ok(false);
                    }
                    out.write_all(&buf[..n])?;
                }
                out.flush()?;
                Ok(total > 0)
            })();
            if matches!(ok, Ok(true)) {
                if fs::rename(&art_tmp, &art_path).is_err() {
                    let _ = fs::copy(&art_tmp, &art_path);
                    let _ = fs::remove_file(&art_tmp);
                }
                if let Ok(canon) = fs::canonicalize(&art_path) {
                    saved.thumbnail_url = Some(format!("file:///{}", canon.display().to_string().trim_start_matches(r"\\?\").replace('\\', "/")));
                }
            } else {
                let _ = fs::remove_file(&art_tmp);
            }
        }
        saved
    }

    pub fn copy_from_local_file(&self, track: &TrackItem, src_path: &Path) -> Result<PathBuf> {
        if !is_valid_video_id(&track.video_id) {
            return Err(anyhow!("Invalid track ID"));
        }
        let meta = fs::metadata(src_path)?;
        if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_DOWNLOAD_BYTES {
            return Err(anyhow!("Invalid source audio file"));
        }
        let target = self
            .audio_path(&track.video_id)
            .ok_or_else(|| anyhow!("Invalid download destination"))?;
        let tmp = self.dir.join(format!("{}.audio.tmp", track.video_id));
        fs::copy(src_path, &tmp)?;
        if fs::rename(&tmp, &target).is_err() {
            fs::copy(&tmp, &target)?;
            let _ = fs::remove_file(&tmp);
        }
        let saved_track = self.save_artwork_best_effort(track);
        let mut guard = self.inner.lock().unwrap();
        let mut next = vec![saved_track];
        next.extend(
            guard
                .tracks
                .iter()
                .filter(|t| t.video_id != track.video_id)
                .cloned(),
        );
        guard.tracks = next;
        self.persist_locked(&guard.tracks);
        Ok(target)
    }

    pub fn remove_download(&self, video_id: &str) {
        if let Some(p) = self.audio_path(video_id) {
            let _ = fs::remove_file(p);
        }
        if let Some(p) = self.artwork_path(video_id) {
            let _ = fs::remove_file(p);
        }
        let mut guard = self.inner.lock().unwrap();
        guard.tracks.retain(|t| t.video_id != video_id);
        self.persist_locked(&guard.tracks);
    }

    pub fn clear_all(&self) {
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for e in entries.flatten() {
                let _ = fs::remove_file(e.path());
            }
        }
        let mut guard = self.inner.lock().unwrap();
        guard.tracks.clear();
        self.persist_locked(&guard.tracks);
    }
}
