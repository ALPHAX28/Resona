use serde::{Deserialize, Serialize};

/// Clickable artist or channel reference.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtistRef {
    pub name: String,
    pub id: Option<String>,
}

/// Clickable album reference on a track.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AlbumRef {
    pub name: String,
    pub id: Option<String>,
}

/// Universal normalized track/video/episode item across Home, Album, Artist, Playlist, Search, and Queue.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackItem {
    pub video_id: String,
    pub title: String,
    #[serde(default)]
    pub artists: Vec<ArtistRef>,
    pub album: Option<AlbumRef>,
    pub duration: Option<String>,
    pub duration_seconds: Option<u64>,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub is_explicit: bool,
    pub like_status: Option<String>,
    pub set_video_id: Option<String>,
    pub playlist_id: Option<String>,
    pub plays: Option<String>,
    #[serde(default)]
    pub result_type: String,
}

impl TrackItem {
    pub fn artist_line(&self) -> String {
        if self.artists.is_empty() {
            "Unknown Artist".to_string()
        } else {
            let cleaned: Vec<String> = self
                .artists
                .iter()
                .map(|a| strip_play_stats_text(&a.name))
                .filter(|s| !s.is_empty())
                .collect();
            if cleaned.is_empty() {
                "Unknown Artist".to_string()
            } else {
                cleaned.join(", ")
            }
        }
    }
}

/// Strips play counts, view counts, subscriber, audience, and listener counts from cached or upstream strings.
pub fn strip_play_stats_text(raw: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    for seg in raw.split(['•', '·']) {
        let trimmed = seg.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let has_stat_word = lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
            matches!(
                w,
                "play"
                    | "plays"
                    | "view"
                    | "views"
                    | "listener"
                    | "listeners"
                    | "audience"
                    | "subscriber"
                    | "subscribers"
            )
        });
        let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
        if has_stat_word && has_digit {
            continue;
        }
        kept.push(trimmed.to_string());
    }
    kept.join(" · ")
        .trim_matches(|c: char| c == ',' || c == ' ' || c == '·' || c == '•')
        .to_string()
}

/// Validates a track/video identifier before using it in local file paths or upstream URLs.
pub fn is_valid_video_id(id: &str) -> bool {
    let len = id.len();
    (4..=64).contains(&len)
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Allows only well-formed HTTPS URLs with no control characters.
pub fn is_safe_https_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || !trimmed.starts_with("https://")
        || trimmed.contains('\r')
        || trimmed.contains('\n')
    {
        return false;
    }
    let rest = &trimmed["https://".len()..];
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !host.contains(' ') && !host.contains('\\')
}

/// Returns true if a track title denotes a clean / radio-edited variant.
pub fn is_clean_edit_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    lower.contains("(clean)")
        || lower.contains("[clean]")
        || lower.contains("(radio edit)")
        || lower.contains("[radio edit]")
        || lower.contains("clean version")
}

/// Builds a normalized `(title|primary_artist)` key so duplicate uploads collapse together.
pub fn canonical_track_key(title: &str, artists: &[ArtistRef]) -> String {
    let mut t = title.to_lowercase();
    for marker in [
        "(official video)",
        "(official audio)",
        "(official music video)",
        "(official lyric video)",
        "(lyric video)",
        "(lyrics)",
        "(explicit)",
        "[explicit]",
        "(audio)",
        "(full song)",
        "(full video)",
        "(music video)",
        "(video song)",
        "(hd)",
        "(4k)",
        "[hd]",
        "[4k]",
    ] {
        t = t.replace(marker, " ");
    }
    let norm_title: String = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let primary_artist: String = artists
        .first()
        .map(|a| {
            a.name
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .filter(|s| !s.is_empty())
                .take(2)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    format!("{norm_title}|{primary_artist}")
}

/// Normalized media card used inside Home shelves, Explore, Search, Artist discography, and Library.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaCardItem {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub thumbnail_url: Option<String>,
    pub browse_id: Option<String>,
    pub video_id: Option<String>,
    pub playlist_id: Option<String>,
    pub params: Option<String>,
    #[serde(default)]
    pub is_explicit: bool,
    pub rank: Option<String>,
    pub trend: Option<String>,
}

/// True when a catalog card represents a single release (e.g. `Single · 2026`).
pub fn is_single_release_card(card: &MediaCardItem) -> bool {
    let is_album_like = card.kind.eq_ignore_ascii_case("album")
        || card
            .browse_id
            .as_deref()
            .is_some_and(|b| b.starts_with("MPRE"));
    if !is_album_like {
        return false;
    }
    card.subtitle
        .split(['•', '·'])
        .any(|seg| seg.trim().eq_ignore_ascii_case("Single"))
}

/// Home / Explore / Artist horizontal carousel or grid shelf.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CatalogShelf {
    pub title: String,
    pub browse_id: Option<String>,
    pub params: Option<String>,
    #[serde(default)]
    pub items: Vec<MediaCardItem>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
}

/// Mood / Genre category pill on Explore.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MoodItem {
    pub title: String,
    pub params: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MoodCategoryGroup {
    pub title: String,
    #[serde(default)]
    pub items: Vec<MoodItem>,
}

/// Full Explore payload combining Charts and Moods & Genres.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExploreData {
    pub country: String,
    #[serde(default)]
    pub chart_songs: Vec<TrackItem>,
    #[serde(default)]
    pub chart_videos: Vec<MediaCardItem>,
    #[serde(default)]
    pub chart_artists: Vec<MediaCardItem>,
    #[serde(default)]
    pub trending: Vec<TrackItem>,
    #[serde(default)]
    pub mood_groups: Vec<MoodCategoryGroup>,
}

/// Grouped Search results payload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SearchResponseData {
    pub query: String,
    pub filter: Option<String>,
    pub scope: Option<String>,
    pub top_result: Option<MediaCardItem>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
    #[serde(default)]
    pub albums: Vec<MediaCardItem>,
    #[serde(default)]
    pub artists: Vec<MediaCardItem>,
    #[serde(default)]
    pub playlists: Vec<MediaCardItem>,
    #[serde(default)]
    pub podcasts: Vec<MediaCardItem>,
}

/// Full Album Detail page payload (`yt.get_album`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlbumDetailData {
    pub browse_id: String,
    pub title: String,
    pub album_type: Option<String>,
    pub year: Option<String>,
    pub description: Option<String>,
    pub duration: Option<String>,
    pub track_count: Option<u32>,
    pub audio_playlist_id: Option<String>,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub artists: Vec<ArtistRef>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
    #[serde(default)]
    pub other_versions: Vec<MediaCardItem>,
    pub like_status: Option<String>,
}

/// Full Artist Detail page payload (`yt.get_artist`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ArtistDetailData {
    pub channel_id: String,
    pub name: String,
    pub description: Option<String>,
    pub subscribers: Option<String>,
    pub views: Option<String>,
    #[serde(default)]
    pub subscribed: bool,
    pub shuffle_id: Option<String>,
    pub radio_id: Option<String>,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub top_songs: Vec<TrackItem>,
    pub songs_browse_id: Option<String>,
    #[serde(default)]
    pub albums: Vec<MediaCardItem>,
    pub albums_browse_id: Option<String>,
    pub albums_params: Option<String>,
    #[serde(default)]
    pub singles: Vec<MediaCardItem>,
    pub singles_browse_id: Option<String>,
    pub singles_params: Option<String>,
    #[serde(default)]
    pub videos: Vec<MediaCardItem>,
    #[serde(default)]
    pub related: Vec<MediaCardItem>,
}

/// Full Playlist Detail page payload (`yt.get_playlist`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PlaylistDetailData {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub author: Option<String>,
    pub year: Option<String>,
    pub duration: Option<String>,
    pub track_count: Option<u32>,
    pub privacy: Option<String>,
    #[serde(default)]
    pub owned: bool,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
    #[serde(default)]
    pub related: Vec<MediaCardItem>,
}

/// Podcast Show payload (`yt.get_podcast`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PodcastDetailData {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub episodes: Vec<EpisodeSummary>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EpisodeSummary {
    pub video_id: String,
    pub title: String,
    pub date: Option<String>,
    pub duration: Option<String>,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
}

/// Single Lyrics line (either synced with start/end ms or plain).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LyricLine {
    pub text: String,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LyricsData {
    #[serde(default)]
    pub has_timestamps: bool,
    #[serde(default)]
    pub lines: Vec<LyricLine>,
    pub source: Option<String>,
}

impl LyricsData {
    /// Returns the index of the lyric line active at `pos_ms`, handling both ranged and start-only timestamps.
    pub fn active_line_index(&self, pos_ms: u64) -> Option<usize> {
        if let Some(ix) = self.lines.iter().position(|line| {
            matches!((line.start_ms, line.end_ms), (Some(s), Some(e)) if pos_ms >= s && pos_ms <= e)
        }) {
            return Some(ix);
        }
        self.lines
            .iter()
            .enumerate()
            .rev()
            .find_map(|(ix, line)| match (line.start_ms, line.end_ms) {
                (Some(s), None) if pos_ms >= s => Some(ix),
                _ => None,
            })
    }

    /// Returns the lyric line index that auto-scroll should anchor to at `pos_ms`.
    /// Unlike `active_line_index`, this stays anchored to the most recent started line
    /// during inter-line gaps (`line[i].end_ms < pos_ms < line[i + 1].start_ms`) so
    /// lyric scrolling never jumps back to the top between lines.
    pub fn scroll_line_index(&self, pos_ms: u64) -> Option<usize> {
        if let Some(ix) = self.active_line_index(pos_ms) {
            return Some(ix);
        }
        self.lines
            .iter()
            .enumerate()
            .rev()
            .find_map(|(ix, line)| match line.start_ms {
                Some(s) if pos_ms >= s => Some(ix),
                _ => None,
            })
    }
}

/// Watch playlist / Up Next payload (`yt.get_watch_playlist`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WatchPlaylistData {
    pub playlist_id: Option<String>,
    pub lyrics_id: Option<String>,
    pub related_browse_id: Option<String>,
    #[serde(default)]
    pub tracks: Vec<TrackItem>,
}

/// Library collection payload.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibraryData {
    #[serde(default)]
    pub playlists: Vec<MediaCardItem>,
    #[serde(default)]
    pub songs: Vec<TrackItem>,
    #[serde(default)]
    pub albums: Vec<MediaCardItem>,
    #[serde(default)]
    pub artists: Vec<MediaCardItem>,
    #[serde(default)]
    pub subscriptions: Vec<MediaCardItem>,
    #[serde(default)]
    pub podcasts: Vec<MediaCardItem>,
    #[serde(default)]
    pub history: Vec<TrackItem>,
    #[serde(default)]
    pub uploads: Vec<TrackItem>,
}

/// Resolved direct audio stream returned by `yt-dlp` via sidecar.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ResolvedStream {
    pub video_id: String,
    pub url: String,
    #[serde(default)]
    pub http_headers: std::collections::HashMap<String, String>,
    pub ext: Option<String>,
    #[serde(default)]
    pub local_path: Option<String>,
    pub filesize: Option<u64>,
    pub abr_kbps: Option<f64>,
    pub duration_seconds: Option<u64>,
    pub expires_at_epoch: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn track_artist_line_formats_fallback_and_multiple_artists() {
        let mut tr = TrackItem::default();
        assert_eq!(tr.artist_line(), "Unknown Artist");

        tr.artists = vec![
            ArtistRef {
                name: "Daft Punk".into(),
                id: Some("UC_1".into()),
            },
            ArtistRef {
                name: "Todd Edwards".into(),
                id: None,
            },
        ];
        assert_eq!(tr.artist_line(), "Daft Punk, Todd Edwards");
    }

    #[test]
    fn deserializes_normalized_sidecar_payloads() {
        let search_json = json!({
            "query": "discovery",
            "filter": null,
            "scope": null,
            "top_result": {
                "kind": "album",
                "id": "MPREb_123",
                "title": "Discovery",
                "subtitle": "Daft Punk · 2001",
                "thumbnail_url": "https://example.com/cov.jpg",
                "browse_id": "MPREb_123",
                "is_explicit": false
            },
            "tracks": [{
                "video_id": "FGBhQbmPwH8",
                "title": "One More Time",
                "artists": [{"name": "Daft Punk", "id": "UC123"}],
                "album": {"name": "Discovery", "id": "MPREb_123"},
                "duration": "5:20",
                "duration_seconds": 320,
                "is_explicit": false,
                "result_type": "song"
            }],
            "albums": [],
            "artists": [],
            "playlists": [],
            "podcasts": []
        });
        let parsed: SearchResponseData = serde_json::from_value(search_json).unwrap();
        assert_eq!(parsed.query, "discovery");
        assert_eq!(parsed.top_result.as_ref().unwrap().title, "Discovery");
        assert_eq!(parsed.tracks.len(), 1);
        assert_eq!(parsed.tracks[0].duration_seconds, Some(320));

        let lyrics_json = json!({
            "has_timestamps": true,
            "lines": [
                {"text": "One more time", "start_ms": 1200, "end_ms": 4800},
                {"text": "We're gonna celebrate", "start_ms": 5000, "end_ms": 8200}
            ],
            "source": "LyricFind"
        });
        let lyrics: LyricsData = serde_json::from_value(lyrics_json).unwrap();
        assert!(lyrics.has_timestamps);
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[0].start_ms, Some(1200));

        let lib_json = json!({
            "playlists": [],
            "songs": [],
            "albums": [],
            "artists": [],
            "subscriptions": [],
            "podcasts": [],
            "history": [],
            "uploads": []
        });
        let lib: LibraryData = serde_json::from_value(lib_json).unwrap();
        assert!(lib.songs.is_empty());

        assert_eq!(lyrics.active_line_index(1500), Some(0));
        assert_eq!(lyrics.active_line_index(6000), Some(1));

        let lrc_only = LyricsData {
            has_timestamps: true,
            lines: vec![
                LyricLine {
                    text: "First".into(),
                    start_ms: Some(1000),
                    end_ms: None,
                },
                LyricLine {
                    text: "Second".into(),
                    start_ms: Some(4000),
                    end_ms: None,
                },
            ],
            source: None,
        };
        assert_eq!(lrc_only.active_line_index(500), None);
        assert_eq!(lrc_only.active_line_index(2500), Some(0));
        assert_eq!(lrc_only.active_line_index(4500), Some(1));
    }

    #[test]
    fn scroll_line_index_anchors_during_inter_line_gaps() {
        let timed = LyricsData {
            has_timestamps: true,
            lines: vec![
                LyricLine {
                    text: "Line 0".into(),
                    start_ms: Some(1000),
                    end_ms: Some(2000),
                },
                LyricLine {
                    text: "Line 1".into(),
                    start_ms: Some(3500),
                    end_ms: Some(5000),
                },
            ],
            source: None,
        };

        // Before first line: both active and scroll return None
        assert_eq!(timed.active_line_index(500), None);
        assert_eq!(timed.scroll_line_index(500), None);

        // Inside line 0
        assert_eq!(timed.active_line_index(1500), Some(0));
        assert_eq!(timed.scroll_line_index(1500), Some(0));

        // Inter-line gap (2000 < 2750 < 3500): active clears highlight, scroll stays anchored on line 0
        assert_eq!(timed.active_line_index(2750), None);
        assert_eq!(timed.scroll_line_index(2750), Some(0));

        // Inside line 1
        assert_eq!(timed.active_line_index(4000), Some(1));
        assert_eq!(timed.scroll_line_index(4000), Some(1));

        // Outro gap after final line: stays anchored on line 1
        assert_eq!(timed.active_line_index(6000), None);
        assert_eq!(timed.scroll_line_index(6000), Some(1));
    }

    #[test]
    fn single_release_card_detection_distinguishes_singles_from_eps_and_albums() {
        use super::{MediaCardItem, is_single_release_card};

        let single = MediaCardItem {
            kind: "album".into(),
            browse_id: Some("MPREb_single".into()),
            subtitle: "Single · 2026".into(),
            ..Default::default()
        };
        let ep = MediaCardItem {
            kind: "album".into(),
            browse_id: Some("MPREb_ep".into()),
            subtitle: "EP · 2026".into(),
            ..Default::default()
        };
        let album = MediaCardItem {
            kind: "album".into(),
            browse_id: Some("MPREb_album".into()),
            subtitle: "Album · 2026".into(),
            ..Default::default()
        };
        let song = MediaCardItem {
            kind: "song".into(),
            subtitle: "Single · 2026".into(),
            ..Default::default()
        };
        assert!(is_single_release_card(&single));
        assert!(!is_single_release_card(&ep));
        assert!(!is_single_release_card(&album));
        assert!(!is_single_release_card(&song));
    }
}
