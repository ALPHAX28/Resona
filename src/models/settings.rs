use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::models::{MediaCardItem, PlaylistDetailData, TrackItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeModePref {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeModePref {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::Dark => true,
            Self::Light => false,
            Self::System => system_dark,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqPresetDef {
    pub name: &'static str,
    pub bands_db: [f32; 5],
    pub bass_boost: f32,
}

pub const EQ_BAND_LABELS: [&str; 5] = ["60Hz", "230Hz", "910Hz", "3.6kHz", "14kHz"];

pub const EQ_PRESETS: [EqPresetDef; 6] = [
    EqPresetDef { name: "Flat", bands_db: [0.0, 0.0, 0.0, 0.0, 0.0], bass_boost: 0.0 },
    EqPresetDef { name: "Bass Boost", bands_db: [6.0, 4.0, 0.0, 1.0, 2.0], bass_boost: 0.65 },
    EqPresetDef { name: "Vocal Boost", bands_db: [-2.0, 1.0, 4.5, 4.0, 1.5], bass_boost: 0.0 },
    EqPresetDef { name: "Acoustic", bands_db: [3.0, 1.5, 2.0, 3.0, 2.5], bass_boost: 0.15 },
    EqPresetDef { name: "Electronic", bands_db: [5.0, 2.0, -1.0, 3.5, 4.5], bass_boost: 0.45 },
    EqPresetDef { name: "Late Night", bands_db: [3.0, 2.0, 1.5, 0.0, -2.0], bass_boost: 0.25 },
];

fn default_eq_preset_name() -> String {
    "Flat".to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackdropStyle {
    #[default]
    AcrylicBlur,
    MicaAlt,
    Obsidian,
}

impl BackdropStyle {
    pub const ALL: [Self; 3] = [Self::AcrylicBlur, Self::MicaAlt, Self::Obsidian];

    pub fn label(self) -> &'static str {
        match self {
            Self::AcrylicBlur => "Acrylic Glass",
            Self::MicaAlt => "Windows 11 Mica Alt",
            Self::Obsidian => "Deep Obsidian",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioQualityPref {
    #[default]
    BestAvailable,
    Balanced,
}

impl AudioQualityPref {
    pub const ALL: [Self; 2] = [Self::BestAvailable, Self::Balanced];

    pub fn label(self) -> &'static str {
        match self {
            Self::BestAvailable => "Best Audio (M4A/AAC)",
            Self::Balanced => "Bandwidth Saver",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalPlaylist {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub updated_at: u64,
}

impl LocalPlaylist {
    pub fn to_card(&self) -> MediaCardItem {
        let count = self.tracks.len();
        let count_label = format!("{count} song{}", if count == 1 { "" } else { "s" });
        let subtitle = match self
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(desc) => format!("{count_label} · {desc}"),
            None => format!("Playlist · {count_label}"),
        };
        let thumb = self
            .thumbnail_url
            .clone()
            .or_else(|| self.tracks.first().and_then(|t| t.thumbnail_url.clone()));
        MediaCardItem {
            kind: "playlist".to_string(),
            id: self.id.clone(),
            title: self.title.clone(),
            subtitle,
            thumbnail_url: thumb,
            browse_id: Some(self.id.clone()),
            playlist_id: Some(self.id.clone()),
            ..Default::default()
        }
    }

    pub fn to_detail(&self) -> PlaylistDetailData {
        let thumb = self
            .thumbnail_url
            .clone()
            .or_else(|| self.tracks.first().and_then(|t| t.thumbnail_url.clone()));
        PlaylistDetailData {
            id: self.id.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            author: Some("Your Library".to_string()),
            year: None,
            duration: None,
            track_count: Some(self.tracks.len() as u32),
            privacy: Some("Local".to_string()),
            owned: true,
            thumbnail_url: thumb,
            tracks: self.tracks.clone(),
            related: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub dark_mode: bool,
    #[serde(default)]
    pub theme_mode: ThemeModePref,
    pub backdrop: BackdropStyle,
    pub dynamic_album_accent: bool,
    pub prefetch_next_track: bool,
    pub autoplay_radio: bool,
    pub audio_quality: AudioQualityPref,
    pub volume: f32,
    pub country_code: String,
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default = "default_eq_preset_name")]
    pub eq_preset: String,
    #[serde(default)]
    pub eq_bands_db: [f32; 5],
    #[serde(default)]
    pub bass_boost: f32,
    #[serde(default)]
    pub recent_searches: Vec<String>,
    #[serde(default)]
    pub liked_tracks: Vec<TrackItem>,
    #[serde(default, alias = "recent_played")]
    pub recently_played: Vec<TrackItem>,
    #[serde(default)]
    pub local_playlists: Vec<LocalPlaylist>,
    #[serde(default)]
    pub saved_albums: Vec<MediaCardItem>,
    #[serde(default)]
    pub followed_artists: Vec<MediaCardItem>,
    #[serde(default)]
    pub saved_podcasts: Vec<MediaCardItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResonaBackupPayload {
    pub format: String,
    pub version: u32,
    pub exported_at_epoch: u64,
    pub config: AppConfig,
}

/// Persisted listening preference weights learned from >=7s listens, skips, and likes.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TasteProfile {
    #[serde(default)]
    pub artist_scores: HashMap<String, f32>,
    #[serde(default)]
    pub engaged_seeds: Vec<TrackItem>,
    #[serde(default)]
    pub skipped_video_ids: Vec<String>,
}

impl TasteProfile {
    pub fn path() -> PathBuf {
        AppConfig::dir().join("taste_profile.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &std::path::Path) -> Self {
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(prof) = serde_json::from_str::<Self>(&raw)
        {
            return prof;
        }
        Self::default()
    }

    pub fn save(&self) {
        self.save_to(&Self::path());
    }

    pub fn save_to(&self, path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn record_engagement(&mut self, track: &TrackItem, weight: f32) {
        for a in &track.artists {
            let key = a.name.trim().to_lowercase();
            if !key.is_empty() && key != "unknown artist" {
                let entry = self.artist_scores.entry(key).or_insert(0.0);
                *entry = (*entry + weight).clamp(-10.0, 40.0);
            }
        }
        if weight > 0.0 && !track.video_id.is_empty() {
            self.engaged_seeds.retain(|t| t.video_id != track.video_id);
            self.engaged_seeds.insert(0, track.clone());
            self.engaged_seeds.truncate(20);
            self.skipped_video_ids.retain(|v| v != &track.video_id);
        } else if weight < 0.0 && !track.video_id.is_empty() {
            self.skipped_video_ids.retain(|v| v != &track.video_id);
            self.skipped_video_ids.insert(0, track.video_id.clone());
            self.skipped_video_ids.truncate(40);
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dark_mode: true,
            theme_mode: ThemeModePref::Dark,
            backdrop: BackdropStyle::AcrylicBlur,
            dynamic_album_accent: true,
            prefetch_next_track: true,
            autoplay_radio: true,
            audio_quality: AudioQualityPref::BestAvailable,
            volume: 0.78,
            country_code: "ZZ".to_string(),
            eq_enabled: false,
            eq_preset: default_eq_preset_name(),
            eq_bands_db: [0.0; 5],
            bass_boost: 0.0,
            recent_searches: Vec::new(),
            liked_tracks: Vec::new(),
            recently_played: Vec::new(),
            local_playlists: Vec::new(),
            saved_albums: Vec::new(),
            followed_artists: Vec::new(),
            saved_podcasts: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn dir() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("Resona")
    }

    pub fn legacy_dir() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("PulseMusic")
    }

    pub fn path() -> PathBuf {
        Self::dir().join("config.json")
    }

    pub fn load() -> Self {
        let cur = Self::path();
        if !cur.exists() {
            let legacy = Self::legacy_dir().join("config.json");
            if legacy.exists() {
                let migrated = Self::load_from(&legacy);
                migrated.save();
                return migrated;
            }
        }
        Self::load_from(&cur)
    }

    pub fn load_from(path: &std::path::Path) -> Self {
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(mut cfg) = serde_json::from_str::<Self>(&raw)
        {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
                && val.get("theme_mode").is_none()
            {
                cfg.theme_mode = if cfg.dark_mode {
                    ThemeModePref::Dark
                } else {
                    ThemeModePref::Light
                };
            }
            return cfg;
        }
        Self::default()
    }

    pub fn export_backup_to(&self, path: &std::path::Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let payload = ResonaBackupPayload {
            format: "resona-backup".to_string(),
            version: 1,
            exported_at_epoch: now_secs,
            config: self.clone(),
        };
        let json = serde_json::to_string_pretty(&payload)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn import_backup_from(path: &std::path::Path) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        if let Ok(payload) = serde_json::from_str::<ResonaBackupPayload>(&raw) {
            return Ok(payload.config);
        }
        let cfg = serde_json::from_str::<Self>(&raw)?;
        Ok(cfg)
    }

    pub fn save(&self) {
        self.save_to(&Self::path());
    }

    pub fn save_to(&self, path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums_cover_all_variants_with_non_empty_labels() {
        assert_eq!(BackdropStyle::ALL.len(), 3);
        for style in BackdropStyle::ALL {
            assert!(!style.label().is_empty());
        }
        assert_eq!(AudioQualityPref::ALL.len(), 2);
        for qual in AudioQualityPref::ALL {
            assert!(!qual.label().is_empty());
        }
    }

    #[test]
    fn config_save_and_load_roundtrip_and_invalid_fallback() {
        let dir = std::env::temp_dir().join(format!("pulsemusic_cfg_test_{}", std::process::id()));
        let cfg_path = dir.join("config.json");

        let mut cfg = AppConfig::default();
        cfg.dark_mode = false;
        cfg.backdrop = BackdropStyle::MicaAlt;
        cfg.audio_quality = AudioQualityPref::Balanced;
        cfg.volume = 0.42;
        cfg.country_code = "US".to_string();
        cfg.recent_searches = vec!["daft punk".to_string(), "nujabes".to_string()];
        cfg.recently_played = vec![TrackItem {
            video_id: "vid_roundtrip".to_string(),
            title: "Veridis Quo".to_string(),
            ..Default::default()
        }];
        cfg.save_to(&cfg_path);

        let loaded = AppConfig::load_from(&cfg_path);
        assert!(!loaded.dark_mode);
        assert_eq!(loaded.backdrop, BackdropStyle::MicaAlt);
        assert_eq!(loaded.audio_quality, AudioQualityPref::Balanced);
        assert!((loaded.volume - 0.42).abs() < 1e-6);
        assert_eq!(loaded.country_code, "US");
        assert_eq!(loaded.recent_searches, vec!["daft punk", "nujabes"]);
        assert_eq!(loaded.recently_played.len(), 1);
        assert_eq!(loaded.recently_played[0].video_id, "vid_roundtrip");
        assert_eq!(loaded.recently_played[0].title, "Veridis Quo");

        // Legacy `recent_played` key migrates cleanly into `recently_played`
        let legacy_json = serde_json::json!({
            "dark_mode": true,
            "backdrop": "AcrylicBlur",
            "dynamic_album_accent": true,
            "prefetch_next_track": true,
            "autoplay_radio": true,
            "audio_quality": "BestAvailable",
            "volume": 0.78,
            "country_code": "ZZ",
            "recent_played": [{ "video_id": "legacy_1", "title": "Legacy Track" }]
        });
        std::fs::write(&cfg_path, serde_json::to_string(&legacy_json).unwrap()).unwrap();
        let migrated = AppConfig::load_from(&cfg_path);
        assert_eq!(migrated.recently_played.len(), 1);
        assert_eq!(migrated.recently_played[0].video_id, "legacy_1");

        std::fs::write(&cfg_path, "{ not valid json").unwrap();
        let fallback = AppConfig::load_from(&cfg_path);
        assert!(fallback.dark_mode);
        assert_eq!(fallback.country_code, "ZZ");
        assert!(fallback.recently_played.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_library_collections_roundtrip_and_legacy_defaults() {
        let dir = std::env::temp_dir().join(format!("pulsemusic_lib_cfg_test_{}", std::process::id()));
        let cfg_path = dir.join("config.json");

        let mut cfg = AppConfig::default();
        let pl = LocalPlaylist {
            id: "local_pl_1".to_string(),
            title: "Night Drive".to_string(),
            description: Some("Synthwave essentials".to_string()),
            tracks: vec![TrackItem {
                video_id: "tr_1".to_string(),
                title: "Midnight City".to_string(),
                thumbnail_url: Some("https://example.com/t.jpg".to_string()),
                ..Default::default()
            }],
            thumbnail_url: None,
            updated_at: 1_700_000_000,
        };
        assert_eq!(pl.to_card().kind, "playlist");
        assert!(pl.to_detail().owned);

        cfg.local_playlists.push(pl);
        cfg.saved_albums.push(MediaCardItem {
            kind: "album".to_string(),
            id: "MPREb_1".to_string(),
            title: "Discovery".to_string(),
            browse_id: Some("MPREb_1".to_string()),
            ..Default::default()
        });
        cfg.followed_artists.push(MediaCardItem {
            kind: "artist".to_string(),
            id: "UC_1".to_string(),
            title: "Daft Punk".to_string(),
            browse_id: Some("UC_1".to_string()),
            ..Default::default()
        });
        cfg.saved_podcasts.push(MediaCardItem {
            kind: "podcast".to_string(),
            id: "MPSP_1".to_string(),
            title: "Sound Exploder".to_string(),
            browse_id: Some("MPSP_1".to_string()),
            ..Default::default()
        });
        cfg.save_to(&cfg_path);

        let loaded = AppConfig::load_from(&cfg_path);
        assert_eq!(loaded.local_playlists.len(), 1);
        assert_eq!(loaded.local_playlists[0].title, "Night Drive");
        assert_eq!(loaded.saved_albums.len(), 1);
        assert_eq!(loaded.followed_artists.len(), 1);
        assert_eq!(loaded.saved_podcasts.len(), 1);

        // Old config.json without local_playlists / saved_albums / followed_artists / saved_podcasts
        let old_json = serde_json::json!({
            "dark_mode": true,
            "backdrop": "AcrylicBlur",
            "dynamic_album_accent": true,
            "prefetch_next_track": true,
            "autoplay_radio": true,
            "audio_quality": "BestAvailable",
            "volume": 0.78,
            "country_code": "ZZ"
        });
        std::fs::write(&cfg_path, serde_json::to_string(&old_json).unwrap()).unwrap();
        let migrated = AppConfig::load_from(&cfg_path);
        assert!(migrated.local_playlists.is_empty());
        assert!(migrated.saved_albums.is_empty());
        assert!(migrated.followed_artists.is_empty());
        assert!(migrated.saved_podcasts.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
