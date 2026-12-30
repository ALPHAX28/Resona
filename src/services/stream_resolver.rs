use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use serde_json::json;

use crate::{
    models::{AudioQualityPref, ResolvedStream},
    services::sidecar::SidecarClient,
};

/// Resolves and fetches playable audio files via `yt_dlp` chunked downloader in the sidecar.
#[derive(Clone)]
pub struct StreamResolver {
    sidecar: SidecarClient,
    cache_dir: PathBuf,
    cache: Arc<Mutex<HashMap<String, ResolvedStream>>>,
}

impl StreamResolver {
    pub fn new(sidecar: SidecarClient, cache_dir: PathBuf) -> Self {
        Self {
            sidecar,
            cache_dir,
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn now_epoch() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    pub async fn resolve(
        &self,
        video_id: &str,
        quality: AudioQualityPref,
    ) -> Result<ResolvedStream> {
        let now = Self::now_epoch();
        let cache_key = format!("{video_id}:{quality:?}");
        if let Some(cached) = self.cache.lock().unwrap().get(&cache_key).cloned() {
            let valid_exp = cached
                .expires_at_epoch
                .map(|exp| exp > now + 120)
                .unwrap_or(true);
            let valid_local = cached
                .local_path
                .as_deref()
                .is_some_and(|p| std::path::Path::new(p).exists());
            let valid_url = !cached.url.is_empty();
            if valid_exp && (valid_local || valid_url) {
                return Ok(cached);
            }
        }

        let quality_str = match quality {
            AudioQualityPref::BestAvailable => "best",
            AudioQualityPref::Balanced => "balanced",
        };
        let stream: ResolvedStream = self
            .sidecar
            .call(
                "resolve_stream",
                json!({
                    "video_id": video_id,
                    "quality": quality_str,
                    "dest_dir": self.cache_dir,
                }),
            )
            .await?;

        self.cache
            .lock()
            .unwrap()
            .insert(cache_key, stream.clone());
        Ok(stream)
    }

    pub fn invalidate(&self, video_id: &str, quality: AudioQualityPref) {
        let cache_key = format!("{video_id}:{quality:?}");
        self.cache.lock().unwrap().remove(&cache_key);
    }

    pub async fn prefetch(
        &self,
        video_id: &str,
        quality: AudioQualityPref,
    ) -> Result<ResolvedStream> {
        self.resolve_inner(video_id, quality, true).await
    }

    async fn resolve_inner(
        &self,
        video_id: &str,
        quality: AudioQualityPref,
        prefetch: bool,
    ) -> Result<ResolvedStream> {
        let now = Self::now_epoch();
        let cache_key = format!("{video_id}:{quality:?}");
        if let Some(cached) = self.cache.lock().unwrap().get(&cache_key).cloned() {
            let valid_exp = cached
                .expires_at_epoch
                .map(|exp| exp > now + 120)
                .unwrap_or(true);
            let valid_file = cached
                .local_path
                .as_deref()
                .is_some_and(|p| std::path::Path::new(p).exists());
            if valid_exp && valid_file {
                return Ok(cached);
            }
        }

        let quality_str = match quality {
            AudioQualityPref::BestAvailable => "best",
            AudioQualityPref::Balanced => "balanced",
        };
        let stream: ResolvedStream = self
            .sidecar
            .call(
                "fetch_audio",
                json!({
                    "video_id": video_id,
                    "quality": quality_str,
                    "dest_dir": self.cache_dir,
                    "prefetch": prefetch,
                }),
            )
            .await?;

        self.cache
            .lock()
            .unwrap()
            .insert(cache_key, stream.clone());
        Ok(stream)
    }
}
