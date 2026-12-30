use std::{
    collections::HashMap,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{
    AlbumRef, AppConfig, ArtistRef, AudioQualityPref, BackdropStyle, LocalPlaylist, MediaCardItem,
    ResonaBackupPayload, TasteProfile, ThemeModePref, TrackItem,
};

pub const BACKUP_FORMAT_NAME: &str = "resona-backup";
pub const BACKUP_VERSION_V2: u32 = 2;
const SECONDS_TO_MILLIS_THRESHOLD: u64 = 10_000_000_000;

fn default_backup_format() -> String {
    BACKUP_FORMAT_NAME.to_string()
}

fn default_theme_mode_str() -> String {
    "dark".to_string()
}

fn default_audio_quality_str() -> String {
    "best".to_string()
}

fn default_country_code() -> String {
    "ZZ".to_string()
}

fn default_true() -> bool {
    true
}

fn default_eq_preset() -> String {
    "Flat".to_string()
}

fn default_volume() -> f32 {
    0.78
}

fn default_cache_limit_mb() -> i32 {
    1024
}

fn default_profile_name() -> String {
    "My Profile".to_string()
}

fn default_profile_bio() -> String {
    "On-device library & smart recommendations".to_string()
}

fn default_avatar_color() -> i64 {
    0xFF16_E69D
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnifiedBackupV2 {
    #[serde(default = "default_backup_format")]
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub exported_at_epoch: u64,
    #[serde(default)]
    pub source_platform: String,
    #[serde(default)]
    pub library: BackupLibraryV2,
    #[serde(default)]
    pub settings: BackupSettingsV2,
    #[serde(default)]
    pub taste: BackupTasteV2,
    #[serde(default)]
    pub platform_extras: BackupPlatformExtrasV2,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BackupLibraryV2 {
    #[serde(default)]
    pub recent_searches: Vec<String>,
    #[serde(default)]
    pub liked_tracks: Vec<TrackItem>,
    #[serde(default)]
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
pub struct BackupSettingsV2 {
    #[serde(default = "default_theme_mode_str")]
    pub theme_mode: String,
    #[serde(default = "default_true")]
    pub dynamic_album_accent: bool,
    #[serde(default = "default_true")]
    pub prefetch_next_track: bool,
    #[serde(default = "default_true")]
    pub autoplay_radio: bool,
    #[serde(default = "default_true")]
    pub allow_explicit: bool,
    #[serde(default = "default_audio_quality_str")]
    pub audio_quality: String,
    #[serde(default = "default_country_code")]
    pub country_code: String,
}

impl Default for BackupSettingsV2 {
    fn default() -> Self {
        Self {
            theme_mode: default_theme_mode_str(),
            dynamic_album_accent: true,
            prefetch_next_track: true,
            autoplay_radio: true,
            allow_explicit: true,
            audio_quality: default_audio_quality_str(),
            country_code: default_country_code(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BackupTasteV2 {
    #[serde(default)]
    pub skipped_video_ids: Vec<String>,
    #[serde(default)]
    pub track_listen_counts: HashMap<String, i32>,
    #[serde(default)]
    pub engaged_artists: HashMap<String, i32>,
    #[serde(default)]
    pub artist_scores: HashMap<String, f32>,
    #[serde(default)]
    pub engaged_seeds: Vec<TrackItem>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BackupPlatformExtrasV2 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop: Option<DesktopExtrasV2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android: Option<AndroidExtrasV2>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DesktopExtrasV2 {
    #[serde(default)]
    pub backdrop: BackdropStyle,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default = "default_eq_preset")]
    pub eq_preset: String,
    #[serde(default)]
    pub eq_bands_db: Vec<f32>,
    #[serde(default)]
    pub bass_boost: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AndroidExtrasV2 {
    #[serde(default)]
    pub backdrop: String,
    #[serde(default = "default_true")]
    pub persistent_slow_retry: bool,
    #[serde(default = "default_cache_limit_mb")]
    pub cache_limit_mb: i32,
    #[serde(default)]
    pub profile: AndroidProfileV2,
    #[serde(default)]
    pub episode_progress_seconds: HashMap<String, i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AndroidProfileV2 {
    #[serde(default = "default_profile_name")]
    pub display_name: String,
    #[serde(default)]
    pub handle: String,
    #[serde(default = "default_profile_bio")]
    pub bio: String,
    #[serde(default = "default_avatar_color")]
    pub avatar_seed_color_hex: i64,
}

impl Default for AndroidProfileV2 {
    fn default() -> Self {
        Self {
            display_name: default_profile_name(),
            handle: String::new(),
            bio: default_profile_bio(),
            avatar_seed_color_hex: default_avatar_color(),
        }
    }
}

// --- Legacy Android raw camelCase AppConfig DTOs ---

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidArtistRef {
    #[serde(default)]
    name: String,
    #[serde(default)]
    id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidAlbumRef {
    #[serde(default)]
    name: String,
    #[serde(default)]
    id: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidTrackItem {
    #[serde(default)]
    video_id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    artists: Vec<LegacyAndroidArtistRef>,
    #[serde(default)]
    album: Option<LegacyAndroidAlbumRef>,
    #[serde(default)]
    duration: Option<String>,
    #[serde(default)]
    duration_seconds: Option<u64>,
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    is_explicit: bool,
    #[serde(default)]
    like_status: Option<String>,
    #[serde(default)]
    set_video_id: Option<String>,
    #[serde(default)]
    playlist_id: Option<String>,
    #[serde(default)]
    plays: Option<String>,
    #[serde(default)]
    result_type: String,
}

impl From<LegacyAndroidTrackItem> for TrackItem {
    fn from(t: LegacyAndroidTrackItem) -> Self {
        Self {
            video_id: t.video_id,
            title: t.title,
            artists: t
                .artists
                .into_iter()
                .map(|a| ArtistRef {
                    name: a.name,
                    id: a.id,
                })
                .collect(),
            album: t.album.map(|a| AlbumRef {
                name: a.name,
                id: a.id,
            }),
            duration: t.duration,
            duration_seconds: t.duration_seconds,
            thumbnail_url: t.thumbnail_url,
            is_explicit: t.is_explicit,
            like_status: t.like_status,
            set_video_id: t.set_video_id,
            playlist_id: t.playlist_id,
            plays: t.plays,
            result_type: t.result_type,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidMediaCardItem {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    subtitle: String,
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    browse_id: Option<String>,
    #[serde(default)]
    video_id: Option<String>,
    #[serde(default)]
    playlist_id: Option<String>,
    #[serde(default)]
    params: Option<String>,
    #[serde(default)]
    is_explicit: bool,
    #[serde(default)]
    rank: Option<String>,
    #[serde(default)]
    trend: Option<String>,
}

impl From<LegacyAndroidMediaCardItem> for MediaCardItem {
    fn from(c: LegacyAndroidMediaCardItem) -> Self {
        Self {
            kind: if c.kind.is_empty() {
                "song".to_string()
            } else {
                c.kind
            },
            id: c.id,
            title: c.title,
            subtitle: c.subtitle,
            thumbnail_url: c.thumbnail_url,
            browse_id: c.browse_id,
            video_id: c.video_id,
            playlist_id: c.playlist_id,
            params: c.params,
            is_explicit: c.is_explicit,
            rank: c.rank,
            trend: c.trend,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidLocalPlaylist {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tracks: Vec<LegacyAndroidTrackItem>,
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    updated_at: u64,
}

impl From<LegacyAndroidLocalPlaylist> for LocalPlaylist {
    fn from(p: LegacyAndroidLocalPlaylist) -> Self {
        Self {
            id: p.id,
            title: p.title,
            description: p.description,
            tracks: p.tracks.into_iter().map(Into::into).collect(),
            thumbnail_url: p.thumbnail_url,
            updated_at: timestamp_to_secs(p.updated_at),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAndroidAppConfig {
    #[serde(default = "default_theme_mode_str")]
    theme_mode: String,
    #[serde(default = "default_true")]
    dynamic_album_accent: bool,
    #[serde(default = "default_true")]
    prefetch_next_track: bool,
    #[serde(default = "default_true")]
    autoplay_radio: bool,
    #[serde(default = "default_audio_quality_str")]
    audio_quality: String,
    #[serde(default)]
    country_code: String,
    #[serde(default)]
    recent_searches: Vec<String>,
    #[serde(default)]
    liked_tracks: Vec<LegacyAndroidTrackItem>,
    #[serde(default)]
    recently_played: Vec<LegacyAndroidTrackItem>,
    #[serde(default)]
    local_playlists: Vec<LegacyAndroidLocalPlaylist>,
    #[serde(default)]
    saved_albums: Vec<LegacyAndroidMediaCardItem>,
    #[serde(default)]
    followed_artists: Vec<LegacyAndroidMediaCardItem>,
    #[serde(default)]
    saved_podcasts: Vec<LegacyAndroidMediaCardItem>,
    #[serde(default)]
    engaged_artists: HashMap<String, i32>,
    #[serde(default)]
    skipped_track_ids: Vec<String>,
}

fn timestamp_to_millis(ts: u64) -> u64 {
    if ts > 0 && ts < SECONDS_TO_MILLIS_THRESHOLD {
        ts.saturating_mul(1_000)
    } else {
        ts
    }
}

fn timestamp_to_secs(ts: u64) -> u64 {
    if ts >= SECONDS_TO_MILLIS_THRESHOLD {
        ts / 1_000
    } else {
        ts
    }
}

fn theme_mode_to_canonical(mode: ThemeModePref) -> String {
    match mode {
        ThemeModePref::Dark => "dark",
        ThemeModePref::Light => "light",
        ThemeModePref::System => "system",
    }
    .to_string()
}

fn parse_theme_mode(raw: &str, fallback: ThemeModePref) -> ThemeModePref {
    match raw.trim().to_ascii_lowercase().as_str() {
        "dark" => ThemeModePref::Dark,
        "light" => ThemeModePref::Light,
        "system" => ThemeModePref::System,
        _ => fallback,
    }
}

fn audio_quality_to_canonical(q: AudioQualityPref) -> String {
    match q {
        AudioQualityPref::BestAvailable => "best",
        AudioQualityPref::Balanced => "balanced",
    }
    .to_string()
}

fn parse_audio_quality(raw: &str, fallback: AudioQualityPref) -> AudioQualityPref {
    match raw.trim().to_ascii_lowercase().as_str() {
        "best" | "best_m4a" | "bestavailable" => AudioQualityPref::BestAvailable,
        "balanced" => AudioQualityPref::Balanced,
        _ => fallback,
    }
}

fn normalize_eq_bands(bands: &[f32]) -> [f32; 5] {
    let mut out = [0.0f32; 5];
    for (i, slot) in out.iter_mut().enumerate() {
        if let Some(v) = bands.get(i) {
            *slot = v.clamp(-12.0, 12.0);
        }
    }
    out
}

fn build_artist_id_to_name_map(
    liked: &[TrackItem],
    recent: &[TrackItem],
    playlists: &[LocalPlaylist],
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let iter = liked
        .iter()
        .chain(recent.iter())
        .chain(playlists.iter().flat_map(|p| p.tracks.iter()));
    for track in iter {
        for artist in &track.artists {
            let name = artist.name.trim().to_lowercase();
            if name.is_empty() || name == "unknown artist" {
                continue;
            }
            if let Some(id) = artist.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                map.entry(id.to_string()).or_insert_with(|| name.clone());
            }
        }
    }
    map
}

fn convert_engaged_artists_to_scores(
    engaged: &HashMap<String, i32>,
    id_to_name: &HashMap<String, String>,
) -> HashMap<String, f32> {
    let mut scores = HashMap::new();
    for (raw_key, count) in engaged {
        let trimmed = raw_key.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resolved = if let Some(name) = id_to_name.get(trimmed) {
            name.clone()
        } else if trimmed.starts_with("UC") && trimmed.len() >= 20 {
            continue;
        } else {
            trimmed.to_lowercase()
        };
        let entry = scores.entry(resolved).or_insert(0.0f32);
        *entry = (*entry + (*count as f32)).clamp(-10.0, 40.0);
    }
    scores
}

fn convert_scores_to_engaged_artists(scores: &HashMap<String, f32>) -> HashMap<String, i32> {
    scores
        .iter()
        .filter_map(|(k, v)| {
            let trimmed = k.trim();
            let rounded = v.round() as i32;
            if !trimmed.is_empty() && rounded > 0 {
                Some((trimmed.to_string(), rounded))
            } else {
                None
            }
        })
        .collect()
}

pub fn build_unified_backup_v2(cfg: &AppConfig, taste: &TasteProfile) -> UnifiedBackupV2 {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let playlists = cfg
        .local_playlists
        .iter()
        .map(|p| {
            let mut cloned = p.clone();
            cloned.updated_at = timestamp_to_millis(cloned.updated_at);
            cloned
        })
        .collect();
    UnifiedBackupV2 {
        format: BACKUP_FORMAT_NAME.to_string(),
        version: BACKUP_VERSION_V2,
        exported_at_epoch: now_secs,
        source_platform: "desktop".to_string(),
        library: BackupLibraryV2 {
            recent_searches: cfg.recent_searches.clone(),
            liked_tracks: cfg.liked_tracks.clone(),
            recently_played: cfg.recently_played.clone(),
            local_playlists: playlists,
            saved_albums: cfg.saved_albums.clone(),
            followed_artists: cfg.followed_artists.clone(),
            saved_podcasts: cfg.saved_podcasts.clone(),
        },
        settings: BackupSettingsV2 {
            theme_mode: theme_mode_to_canonical(cfg.theme_mode),
            dynamic_album_accent: cfg.dynamic_album_accent,
            prefetch_next_track: cfg.prefetch_next_track,
            autoplay_radio: cfg.autoplay_radio,
            allow_explicit: cfg.allow_explicit,
            audio_quality: audio_quality_to_canonical(cfg.audio_quality),
            country_code: cfg.country_code.clone(),
        },
        taste: BackupTasteV2 {
            skipped_video_ids: taste.skipped_video_ids.clone(),
            track_listen_counts: HashMap::new(),
            engaged_artists: convert_scores_to_engaged_artists(&taste.artist_scores),
            artist_scores: taste.artist_scores.clone(),
            engaged_seeds: taste.engaged_seeds.clone(),
        },
        platform_extras: BackupPlatformExtrasV2 {
            desktop: Some(DesktopExtrasV2 {
                backdrop: cfg.backdrop,
                volume: cfg.volume.clamp(0.0, 1.0),
                eq_enabled: cfg.eq_enabled,
                eq_preset: cfg.eq_preset.clone(),
                eq_bands_db: cfg.eq_bands_db.to_vec(),
                bass_boost: cfg.bass_boost.clamp(0.0, 1.0),
            }),
            android: None,
        },
    }
}

pub fn export_unified_backup_json(cfg: &AppConfig, taste: &TasteProfile) -> Result<String> {
    let payload = build_unified_backup_v2(cfg, taste);
    serde_json::to_string_pretty(&payload).context("Failed to serialize unified backup")
}

pub fn export_unified_backup_to(
    path: &Path,
    cfg: &AppConfig,
    taste: &TasteProfile,
) -> Result<()> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let json = export_unified_backup_json(cfg, taste)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub const MAX_BACKUP_BYTES: usize = 25 * 1024 * 1024;

pub fn import_unified_backup_json(
    raw: &str,
    current_cfg: &AppConfig,
    current_taste: &TasteProfile,
) -> Result<(AppConfig, TasteProfile)> {
    if raw.len() > MAX_BACKUP_BYTES {
        return Err(anyhow!("Backup file exceeds maximum allowed size (25 MB)"));
    }
    let val: Value = serde_json::from_str(raw).context("Invalid JSON backup file")?;
    let obj = val
        .as_object()
        .ok_or_else(|| anyhow!("Backup file must contain a JSON object"))?;

    let version = obj.get("version").and_then(Value::as_u64);
    let format = obj.get("format").and_then(Value::as_str);

    // 1. Unified v2 format
    if version == Some(BACKUP_VERSION_V2 as u64)
        && (format == Some(BACKUP_FORMAT_NAME) || obj.contains_key("library"))
    {
        let payload: UnifiedBackupV2 =
            serde_json::from_value(val).context("Invalid unified Resona v2 backup")?;
        let playlists: Vec<LocalPlaylist> = payload
            .library
            .local_playlists
            .into_iter()
            .map(|mut p| {
                p.updated_at = timestamp_to_secs(p.updated_at);
                p
            })
            .collect();

        let theme_mode = parse_theme_mode(&payload.settings.theme_mode, current_cfg.theme_mode);
        let audio_quality =
            parse_audio_quality(&payload.settings.audio_quality, current_cfg.audio_quality);
        let country_code = if payload.settings.country_code.trim().is_empty() {
            current_cfg.country_code.clone()
        } else {
            payload.settings.country_code
        };

        let mut next_cfg = AppConfig {
            dark_mode: theme_mode.is_dark(current_cfg.dark_mode),
            theme_mode,
            backdrop: current_cfg.backdrop,
            dynamic_album_accent: payload.settings.dynamic_album_accent,
            prefetch_next_track: payload.settings.prefetch_next_track,
            autoplay_radio: payload.settings.autoplay_radio,
            allow_explicit: payload.settings.allow_explicit,
            auto_update: current_cfg.auto_update,
            audio_quality,
            volume: current_cfg.volume,
            country_code,
            eq_enabled: current_cfg.eq_enabled,
            eq_preset: current_cfg.eq_preset.clone(),
            eq_bands_db: current_cfg.eq_bands_db,
            bass_boost: current_cfg.bass_boost,
            recent_searches: payload.library.recent_searches,
            liked_tracks: payload.library.liked_tracks,
            recently_played: payload.library.recently_played,
            local_playlists: playlists,
            saved_albums: payload.library.saved_albums,
            followed_artists: payload.library.followed_artists,
            saved_podcasts: payload.library.saved_podcasts,
        };

        if let Some(desktop) = payload.platform_extras.desktop {
            next_cfg.backdrop = desktop.backdrop;
            next_cfg.volume = desktop.volume.clamp(0.0, 1.0);
            next_cfg.eq_enabled = desktop.eq_enabled;
            next_cfg.eq_preset = if desktop.eq_preset.trim().is_empty() {
                default_eq_preset()
            } else {
                desktop.eq_preset
            };
            next_cfg.eq_bands_db = normalize_eq_bands(&desktop.eq_bands_db);
            next_cfg.bass_boost = desktop.bass_boost.clamp(0.0, 1.0);
        }

        let id_to_name = build_artist_id_to_name_map(
            &next_cfg.liked_tracks,
            &next_cfg.recently_played,
            &next_cfg.local_playlists,
        );
        let artist_scores = if !payload.taste.artist_scores.is_empty() {
            payload.taste.artist_scores
        } else {
            convert_engaged_artists_to_scores(&payload.taste.engaged_artists, &id_to_name)
        };
        let engaged_seeds = if !payload.taste.engaged_seeds.is_empty() {
            payload.taste.engaged_seeds
        } else if payload.source_platform.eq_ignore_ascii_case("android") {
            next_cfg.recently_played.iter().take(20).cloned().collect()
        } else {
            Vec::new()
        };

        let next_taste = TasteProfile {
            artist_scores,
            engaged_seeds,
            skipped_video_ids: payload.taste.skipped_video_ids,
        };
        return Ok((next_cfg, next_taste));
    }

    // 2. Legacy Desktop v1 envelope
    if format == Some(BACKUP_FORMAT_NAME) && obj.contains_key("config") {
        let payload: ResonaBackupPayload =
            serde_json::from_value(val).context("Invalid legacy Desktop v1 backup")?;
        return Ok((payload.config, current_taste.clone()));
    }

    // 3. Legacy Android raw camelCase AppConfig
    const ANDROID_KEYS: &[&str] = &[
        "themeMode",
        "likedTracks",
        "localPlaylists",
        "recentlyPlayed",
        "recentSearches",
        "savedAlbums",
        "followedArtists",
        "savedPodcasts",
        "audioQuality",
        "cacheLimitMb",
        "persistentSlowRetry",
        "episodeProgressSeconds",
        "trackListenCounts",
        "engagedArtists",
        "skippedTrackIds",
    ];
    if ANDROID_KEYS.iter().any(|k| obj.contains_key(*k)) {
        let legacy: LegacyAndroidAppConfig =
            serde_json::from_value(val).context("Invalid legacy Android backup")?;
        let theme_mode = parse_theme_mode(&legacy.theme_mode, current_cfg.theme_mode);
        let audio_quality = parse_audio_quality(&legacy.audio_quality, current_cfg.audio_quality);
        let country_code = if legacy.country_code.trim().is_empty() {
            current_cfg.country_code.clone()
        } else {
            legacy.country_code
        };
        let next_cfg = AppConfig {
            dark_mode: theme_mode.is_dark(current_cfg.dark_mode),
            theme_mode,
            backdrop: current_cfg.backdrop,
            dynamic_album_accent: legacy.dynamic_album_accent,
            prefetch_next_track: legacy.prefetch_next_track,
            autoplay_radio: legacy.autoplay_radio,
            allow_explicit: current_cfg.allow_explicit,
            auto_update: current_cfg.auto_update,
            audio_quality,
            volume: current_cfg.volume,
            country_code,
            eq_enabled: current_cfg.eq_enabled,
            eq_preset: current_cfg.eq_preset.clone(),
            eq_bands_db: current_cfg.eq_bands_db,
            bass_boost: current_cfg.bass_boost,
            recent_searches: legacy.recent_searches,
            liked_tracks: legacy.liked_tracks.into_iter().map(Into::into).collect(),
            recently_played: legacy.recently_played.into_iter().map(Into::into).collect(),
            local_playlists: legacy.local_playlists.into_iter().map(Into::into).collect(),
            saved_albums: legacy.saved_albums.into_iter().map(Into::into).collect(),
            followed_artists: legacy.followed_artists.into_iter().map(Into::into).collect(),
            saved_podcasts: legacy.saved_podcasts.into_iter().map(Into::into).collect(),
        };
        let id_to_name = build_artist_id_to_name_map(
            &next_cfg.liked_tracks,
            &next_cfg.recently_played,
            &next_cfg.local_playlists,
        );
        let next_taste = TasteProfile {
            artist_scores: convert_engaged_artists_to_scores(&legacy.engaged_artists, &id_to_name),
            engaged_seeds: next_cfg.recently_played.iter().take(20).cloned().collect(),
            skipped_video_ids: legacy.skipped_track_ids,
        };
        return Ok((next_cfg, next_taste));
    }

    // 4. Raw Desktop config.json
    const DESKTOP_KEYS: &[&str] = &[
        "dark_mode",
        "theme_mode",
        "liked_tracks",
        "local_playlists",
        "recently_played",
        "recent_searches",
        "saved_albums",
        "followed_artists",
        "saved_podcasts",
        "audio_quality",
        "eq_enabled",
        "eq_bands_db",
    ];
    if DESKTOP_KEYS.iter().any(|k| obj.contains_key(*k)) {
        let has_theme_mode = obj.contains_key("theme_mode");
        let mut cfg: AppConfig =
            serde_json::from_value(val).context("Invalid raw Desktop config backup")?;
        if !has_theme_mode {
            cfg.theme_mode = if cfg.dark_mode {
                ThemeModePref::Dark
            } else {
                ThemeModePref::Light
            };
        }
        return Ok((cfg, current_taste.clone()));
    }

    Err(anyhow!("Unrecognized Resona backup format"))
}

pub fn import_unified_backup_from(
    path: &Path,
    current_cfg: &AppConfig,
    current_taste: &TasteProfile,
) -> Result<(AppConfig, TasteProfile)> {
    let raw = std::fs::read_to_string(path)?;
    import_unified_backup_json(&raw, current_cfg, current_taste)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_v2_roundtrip_preserves_library_settings_taste_and_desktop_extras() {
        let mut cfg = AppConfig::default();
        cfg.theme_mode = ThemeModePref::System;
        cfg.audio_quality = AudioQualityPref::Balanced;
        cfg.backdrop = BackdropStyle::MicaAlt;
        cfg.volume = 0.55;
        cfg.country_code = "IN".to_string();
        cfg.eq_enabled = true;
        cfg.eq_preset = "Bass Boost".to_string();
        cfg.eq_bands_db = [6.0, 4.0, 0.0, 1.0, 2.0];
        cfg.bass_boost = 0.65;
        cfg.recent_searches = vec!["arijit".to_string()];
        cfg.liked_tracks = vec![TrackItem {
            video_id: "vid_1".to_string(),
            title: "Tum Hi Ho".to_string(),
            artists: vec![ArtistRef {
                name: "Arijit Singh".to_string(),
                id: Some("UC12345678901234567890".to_string()),
            }],
            album: Some(AlbumRef {
                name: "Aashiqui 2".to_string(),
                id: Some("MPREb_1".to_string()),
            }),
            duration_seconds: Some(262),
            ..Default::default()
        }];
        cfg.local_playlists = vec![LocalPlaylist {
            id: "pl_1".to_string(),
            title: "Late Night".to_string(),
            tracks: cfg.liked_tracks.clone(),
            updated_at: 1_700_000_000,
            ..Default::default()
        }];

        let mut taste = TasteProfile::default();
        taste.record_engagement(&cfg.liked_tracks[0], 6.0);
        taste.skipped_video_ids = vec!["skip_1".to_string()];

        let exported = export_unified_backup_json(&cfg, &taste).unwrap();
        let val: Value = serde_json::from_str(&exported).unwrap();
        assert_eq!(val["format"], "resona-backup");
        assert_eq!(val["version"], 2);
        assert_eq!(val["source_platform"], "desktop");
        assert_eq!(val["settings"]["theme_mode"], "system");
        assert_eq!(val["settings"]["audio_quality"], "balanced");
        assert_eq!(val["library"]["local_playlists"][0]["updated_at"], 1_700_000_000_000u64);
        assert!(val["platform_extras"].get("android").is_none());

        let (restored_cfg, restored_taste) =
            import_unified_backup_json(&exported, &AppConfig::default(), &TasteProfile::default())
                .unwrap();
        assert_eq!(restored_cfg.theme_mode, ThemeModePref::System);
        assert_eq!(restored_cfg.audio_quality, AudioQualityPref::Balanced);
        assert_eq!(restored_cfg.backdrop, BackdropStyle::MicaAlt);
        assert!((restored_cfg.volume - 0.55).abs() < 1e-6);
        assert!(restored_cfg.eq_enabled);
        assert_eq!(restored_cfg.eq_preset, "Bass Boost");
        assert_eq!(restored_cfg.eq_bands_db, [6.0, 4.0, 0.0, 1.0, 2.0]);
        assert!((restored_cfg.bass_boost - 0.65).abs() < 1e-6);
        assert_eq!(restored_cfg.liked_tracks.len(), 1);
        assert_eq!(restored_cfg.local_playlists[0].updated_at, 1_700_000_000);
        assert_eq!(restored_taste.skipped_video_ids, vec!["skip_1"]);
        assert_eq!(restored_taste.artist_scores.get("arijit singh"), Some(&6.0));
        assert_eq!(restored_taste.engaged_seeds.len(), 1);
    }

    #[test]
    fn desktop_imports_android_v2_and_preserves_local_desktop_extras() {
        let mut current = AppConfig::default();
        current.backdrop = BackdropStyle::Obsidian;
        current.volume = 0.33;
        current.eq_enabled = true;
        current.eq_preset = "Vocal Boost".to_string();
        current.eq_bands_db = [-2.0, 1.0, 4.5, 4.0, 1.5];
        current.bass_boost = 0.25;

        let android_v2 = serde_json::json!({
            "format": "resona-backup",
            "version": 2,
            "exported_at_epoch": 1798600000,
            "source_platform": "android",
            "library": {
                "recent_searches": ["shreya"],
                "liked_tracks": [{
                    "video_id": "a_vid_1",
                    "title": "Deewani Mastani",
                    "artists": [{ "name": "Shreya Ghoshal", "id": "UC_SHREYA_123456789012" }],
                    "duration_seconds": 340,
                    "is_explicit": false,
                    "result_type": "song"
                }],
                "recently_played": [{
                    "video_id": "a_vid_1",
                    "title": "Deewani Mastani",
                    "artists": [{ "name": "Shreya Ghoshal", "id": "UC_SHREYA_123456789012" }]
                }],
                "local_playlists": [{
                    "id": "local_pl_9",
                    "title": "Roadtrip",
                    "tracks": [],
                    "updated_at": 1798600000000u64
                }],
                "saved_albums": [],
                "followed_artists": [],
                "saved_podcasts": []
            },
            "settings": {
                "theme_mode": "light",
                "dynamic_album_accent": false,
                "prefetch_next_track": true,
                "autoplay_radio": true,
                "audio_quality": "best",
                "country_code": "US"
            },
            "taste": {
                "skipped_video_ids": ["skip_x"],
                "track_listen_counts": { "a_vid_1": 3 },
                "engaged_artists": { "UC_SHREYA_123456789012": 4 },
                "artist_scores": {},
                "engaged_seeds": []
            },
            "platform_extras": {
                "desktop": null,
                "android": {
                    "backdrop": "OBSIDIAN_OLED",
                    "persistent_slow_retry": true,
                    "cache_limit_mb": 2048,
                    "profile": {
                        "display_name": "Arnab",
                        "handle": "",
                        "bio": "Music lover",
                        "avatar_seed_color_hex": 4279690909i64
                    },
                    "episode_progress_seconds": { "ep_1": 120 }
                }
            }
        });

        let (imported_cfg, imported_taste) = import_unified_backup_json(
            &serde_json::to_string(&android_v2).unwrap(),
            &current,
            &TasteProfile::default(),
        )
        .unwrap();

        assert_eq!(imported_cfg.theme_mode, ThemeModePref::Light);
        assert!(!imported_cfg.dynamic_album_accent);
        assert_eq!(imported_cfg.country_code, "US");
        assert_eq!(imported_cfg.liked_tracks[0].video_id, "a_vid_1");
        assert_eq!(imported_cfg.local_playlists[0].updated_at, 1_798_600_000);
        // Desktop-only extras preserved
        assert_eq!(imported_cfg.backdrop, BackdropStyle::Obsidian);
        assert!((imported_cfg.volume - 0.33).abs() < 1e-6);
        assert!(imported_cfg.eq_enabled);
        assert_eq!(imported_cfg.eq_preset, "Vocal Boost");
        assert!((imported_cfg.bass_boost - 0.25).abs() < 1e-6);
        // Taste resolved artist ID -> lowercase artist name & seeded from recently_played
        assert_eq!(imported_taste.artist_scores.get("shreya ghoshal"), Some(&4.0));
        assert_eq!(imported_taste.skipped_video_ids, vec!["skip_x"]);
        assert_eq!(imported_taste.engaged_seeds.len(), 1);
    }

    #[test]
    fn desktop_imports_legacy_v1_and_legacy_android_camelcase_and_rejects_garbage() {
        let current = AppConfig::default();
        let current_taste = TasteProfile::default();

        // Legacy Desktop v1 envelope
        let v1_json = serde_json::json!({
            "format": "resona-backup",
            "version": 1,
            "exported_at_epoch": 1700000000,
            "config": AppConfig {
                country_code: "GB".to_string(),
                eq_enabled: true,
                ..AppConfig::default()
            }
        });
        let (cfg_v1, _) = import_unified_backup_json(
            &serde_json::to_string(&v1_json).unwrap(),
            &current,
            &current_taste,
        )
        .unwrap();
        assert_eq!(cfg_v1.country_code, "GB");
        assert!(cfg_v1.eq_enabled);

        // Legacy Android raw camelCase AppConfig
        let android_legacy = serde_json::json!({
            "themeMode": "SYSTEM",
            "backdrop": "FROSTED_GLASS",
            "dynamicAlbumAccent": true,
            "prefetchNextTrack": false,
            "autoplayRadio": true,
            "audioQuality": "BALANCED",
            "countryCode": "JP",
            "recentSearches": ["lofi"],
            "likedTracks": [{
                "videoId": "jp_1",
                "title": "Nujabes Track",
                "artists": [{ "name": "Nujabes", "id": "UC_NUJABES_1234567890" }],
                "durationSeconds": 240,
                "thumbnailUrl": "https://example.com/a.jpg"
            }],
            "recentlyPlayed": [],
            "localPlaylists": [{
                "id": "lp_jp",
                "title": "Beats",
                "updatedAt": 1750000000000u64,
                "tracks": []
            }],
            "savedAlbums": [],
            "followedArtists": [],
            "savedPodcasts": [],
            "engagedArtists": { "UC_NUJABES_1234567890": 5 },
            "skippedTrackIds": ["bad_1"]
        });
        let (cfg_leg, taste_leg) = import_unified_backup_json(
            &serde_json::to_string(&android_legacy).unwrap(),
            &current,
            &current_taste,
        )
        .unwrap();
        assert_eq!(cfg_leg.theme_mode, ThemeModePref::System);
        assert_eq!(cfg_leg.audio_quality, AudioQualityPref::Balanced);
        assert!(!cfg_leg.prefetch_next_track);
        assert_eq!(cfg_leg.country_code, "JP");
        assert_eq!(cfg_leg.liked_tracks[0].video_id, "jp_1");
        assert_eq!(cfg_leg.local_playlists[0].updated_at, 1_750_000_000);
        assert_eq!(taste_leg.artist_scores.get("nujabes"), Some(&5.0));
        assert_eq!(taste_leg.skipped_video_ids, vec!["bad_1"]);

        // Reject unrecognized JSON objects
        assert!(import_unified_backup_json(r#"{"foo":"bar"}"#, &current, &current_taste).is_err());
        assert!(import_unified_backup_json("[]", &current, &current_taste).is_err());

        // Round-trip allow_explicit = false
        let mut exp_cfg = current.clone();
        exp_cfg.allow_explicit = false;
        let exp_json = export_unified_backup_json(&exp_cfg, &current_taste).unwrap();
        let (exp_loaded, _) = import_unified_backup_json(&exp_json, &current, &current_taste).unwrap();
        assert!(!exp_loaded.allow_explicit);

        // Reject oversized backup payloads (> 25 MB)
        let oversized = " ".repeat(MAX_BACKUP_BYTES + 1);
        assert!(import_unified_backup_json(&oversized, &current, &current_taste).is_err());
    }
}
