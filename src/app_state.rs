use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui_kit::{
    component::{
        WindowExt,
        input::{InputEvent, InputState},
        notification::{Notification, NotificationType},
        slider::{SliderEvent, SliderState},
    },
    *,
};
use serde_json::json;
use souvlaki::MediaControlEvent;

use crate::{
    models::*,
    services::{
        art_processor::process_cover_ambient,
        audio_engine::{AudioEngine, AudioSnapshot},
        downloads::DesktopDownloads,
        http_client_impl::ReqwestHttpClient,
        notifications::show_system_notification,
        sidecar::SidecarClient,
        smtc::{SmtcController, default_ambient_tint},
        stream_resolver::StreamResolver,
        updater::{self, DesktopReleaseInfo, DesktopUpdateState},
    },
    ui::{
        components::{SearchNavTarget, collect_unified_nav_targets},
        theme::{sync_gpui_theme, system_is_dark},
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Explore,
    MoodPlaylists { title: String, params: String },
    Search,
    Album(String),
    Artist(String),
    Playlist(String),
    Podcast(String),
    Library,
    NowPlaying,
    Settings,
}

impl Route {
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn title(&self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Explore => "Explore",
            Self::MoodPlaylists { .. } => "Mood Playlists",
            Self::Search => "Search",
            Self::Album(_) => "Album",
            Self::Artist(_) => "Artist",
            Self::Playlist(_) => "Playlist",
            Self::Podcast(_) => "Podcast",
            Self::Library => "Library",
            Self::NowPlaying => "Now Playing",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RouteTransition {
    #[default]
    Fade,
    ExpandPlayer,
    CollapsePlayer,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightDrawerTab {
    Queue,
    Lyrics,
    Related,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFilter {
    All,
    Songs,
    Albums,
    Artists,
    Playlists,
    Videos,
    Podcasts,
}

impl SearchFilter {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Songs,
        Self::Albums,
        Self::Artists,
        Self::Playlists,
        Self::Videos,
        Self::Podcasts,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Songs => "Songs",
            Self::Albums => "Albums",
            Self::Artists => "Artists",
            Self::Playlists => "Playlists",
            Self::Videos => "Videos",
            Self::Podcasts => "Podcasts",
        }
    }

    pub fn api_filter(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Songs => Some("songs"),
            Self::Albums => Some("albums"),
            Self::Artists => Some("artists"),
            Self::Playlists => Some("playlists"),
            Self::Videos => Some("videos"),
            Self::Podcasts => Some("podcasts"),
        }
    }

    pub fn from_index(ix: usize) -> Self {
        Self::ALL.get(ix).copied().unwrap_or(Self::All)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|x| *x == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryTab {
    Playlists,
    Songs,
    Downloads,
    Albums,
    Artists,
    Podcasts,
    Recent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoverTab {
    All,
    Charts,
    Moods,
    Genres,
}

impl DiscoverTab {
    pub const ALL: [Self; 4] = [Self::All, Self::Charts, Self::Moods, Self::Genres];
    pub const LABELS: [&'static str; 4] = ["All", "Charts", "Moods", "Genres"];

    pub fn from_index(ix: usize) -> Self {
        Self::ALL.get(ix).copied().unwrap_or(Self::All)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|x| *x == self).unwrap_or(0)
    }
}

impl LibraryTab {
    pub const ALL: [Self; 7] = [
        Self::Playlists,
        Self::Songs,
        Self::Downloads,
        Self::Albums,
        Self::Artists,
        Self::Podcasts,
        Self::Recent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playlists => "Playlists",
            Self::Songs => "Songs",
            Self::Downloads => "Downloads",
            Self::Albums => "Albums",
            Self::Artists => "Artists",
            Self::Podcasts => "Podcasts",
            Self::Recent => "Recently Played",
        }
    }

    pub fn from_index(ix: usize) -> Self {
        Self::ALL.get(ix).copied().unwrap_or(Self::Playlists)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|x| *x == self).unwrap_or(0)
    }
}

/// Central GPUI root application entity holding navigation history, ytmusicapi caches,
/// audio engine state, ambient artwork, and interactive input/slider entities.
pub struct PulseMusicApp {
    pub route: Route,
    pub route_epoch: u64,
    pub route_transition: RouteTransition,
    pub history_back: Vec<Route>,
    pub history_forward: Vec<Route>,
    pub right_drawer_open: bool,
    pub right_drawer_tab: RightDrawerTab,
    pub hero_index: usize,
    pub last_hero_advance: std::time::Instant,
    pub title_search_open: bool,
    pub focus_handle: FocusHandle,

    pub config: AppConfig,

    pub sidecar: SidecarClient,
    pub resolver: StreamResolver,
    pub audio: Arc<AudioEngine>,
    pub audio_snapshot: AudioSnapshot,
    pub smtc: Option<Arc<SmtcController>>,
    pub last_ended_gen: u64,
    pub last_stalled_gen: u64,
    stalled_recovery_attempts: u32,

    pub active_accent: Hsla,
    pub blurred_cover: Option<Arc<RenderImage>>,
    pub muted: bool,
    pub pre_mute_volume: f32,
    pub shuffle: bool,
    pub repeat: RepeatMode,

    pub queue: Vec<TrackItem>,
    pub queue_index: Option<usize>,
    pub lyrics: LyricsData,
    pub lyrics_loading: bool,
    pub playback_error: Option<String>,

    // Page states & caches
    pub home_shelves: Vec<CatalogShelf>,
    pub home_loading: bool,
    pub home_error: Option<String>,

    pub explore_data: Option<ExploreData>,
    pub explore_loading: bool,
    pub discover_tab: DiscoverTab,
    pub mood_playlists: Vec<MediaCardItem>,
    pub mood_loading: bool,

    pub search_filter: SearchFilter,
    pub search_scope: Option<String>,
    pub search_suggestions: Vec<String>,
    pub search_results: Option<SearchResponseData>,
    pub search_error: Option<String>,
    pub search_loading: bool,
    pub live_search_results: Option<SearchResponseData>,
    pub live_search_loading: bool,
    live_search_seq: u64,

    pub album_detail: Option<AlbumDetailData>,
    pub album_loading: bool,
    pub artist_detail: Option<ArtistDetailData>,
    pub artist_loading: bool,
    pub artist_show_all_songs: bool,
    pub playlist_detail: Option<PlaylistDetailData>,
    pub playlist_loading: bool,
    pub podcast_detail: Option<PodcastDetailData>,
    pub podcast_loading: bool,

    pub library_tab: LibraryTab,
    pub library_loading: bool,

    // Interactive widget states
    pub search_input: Entity<InputState>,
    pub playlist_filter_input: Entity<InputState>,
    pub liked_filter_input: Entity<InputState>,
    pub discover_filter_input: Entity<InputState>,
    pub seek_slider: Entity<SliderState>,
    pub volume_slider: Entity<SliderState>,

    pub seeking_drag: bool,
    pub page_scroll: ScrollHandle,
    pub cinema_lyrics_scroll: ScrollHandle,
    pub drawer_lyrics_scroll: ScrollHandle,
    pub cinema_queue_scroll: ScrollHandle,
    pub drawer_queue_scroll: ScrollHandle,
    pub cinema_synced_key: Option<(String, Option<usize>)>,
    pub drawer_synced_key: Option<(String, Option<usize>)>,
    cinema_auto_gliding: bool,
    drawer_auto_gliding: bool,
    cinema_last_y: Option<f32>,
    drawer_last_y: Option<f32>,
    pub search_nav_index: Option<usize>,
    pub volume_popover_open: bool,
    pub volume_hover_btn: bool,
    pub volume_hover_bridge: bool,
    pub volume_hover_popover: bool,
    pub volume_dragging: bool,
    pub volume_track_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    volume_hover_epoch: u64,
    pub taste_profile: TasteProfile,
    active_listen_token: u64,
    active_listen_secs: f32,
    active_listen_recorded: bool,
    active_listen_history_recorded: bool,
    pub marquee_started_at: std::time::Instant,
    marquee_track_id: String,
    local_playlist_seq: u64,
    pub recommend_in_flight: bool,
    pub pending_next_after_recommend: bool,
    pub eq_modal_open: bool,
    pub sleep_timer_end: Option<std::time::Instant>,
    pub sleep_timer_total_mins: Option<u32>,
    pub sleep_timer_modal_open: bool,
    pub details_modal_open: bool,
    pub details_selected_artist: Option<ArtistRef>,
    pub details_artist_info: Option<ArtistDetailData>,
    pub details_artist_loading: bool,
    pub downloads: DesktopDownloads,
    pub update_state: DesktopUpdateState,
    pub update_prompt_open: bool,
    pub manually_queued_ids: HashSet<String>,
    last_scroll_recommend_at: std::time::Instant,
    pub smtc_rx: smol::channel::Receiver<MediaControlEvent>,
    _subscriptions: Vec<Subscription>,
    _tasks: Vec<Task<()>>,
}

impl PulseMusicApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut config = AppConfig::load();
        let taste_profile = TasteProfile::load();
        let sidecar = SidecarClient::start();
        let audio = Arc::new(AudioEngine::new());
        audio.set_eq(config.eq_enabled, config.eq_bands_db, config.bass_boost);
        let downloads = DesktopDownloads::new();
        {
            let audio_evict = audio.clone();
            let protected = downloads.downloaded_ids();
            std::thread::spawn(move || {
                audio_evict.evict_expired_cache(&protected);
            });
        }
        let resolver = StreamResolver::new(sidecar.clone(), audio.cache_dir().to_path_buf());
        let audio_snapshot = audio.snapshot();
        let (smtc_tx, smtc_rx) = smol::channel::unbounded();
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let smtc = Some(Arc::new(SmtcController::new(window, move |ev| {
            let _ = smtc_tx.send_blocking(ev);
        })));

        let active_accent = default_ambient_tint();
        let effective_dark = config.theme_mode.is_dark(system_is_dark(cx));
        config.dark_mode = effective_dark;
        sync_gpui_theme(effective_dark, active_accent, config.backdrop, Some(window), cx);

        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("What do you want to listen to?"));
        let playlist_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter tracks in playlist..."));
        let liked_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter liked songs..."));
        let discover_filter_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter moods & genres..."));
        let seek_slider = cx.new(|_| SliderState::new().min(0.0).max(100.0).step(0.5).default_value(0.0));
        let volume_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value((config.volume * 100.0).round())
        });

        let mut subscriptions = Vec::new();
        let weak_for_keys = cx.entity().downgrade();
        subscriptions.push(cx.intercept_keystrokes(move |event, window, cx| {
            let ks = &event.keystroke;
            if ks.modifiers.control && !ks.modifiers.alt && ks.key.eq_ignore_ascii_case("k") {
                cx.stop_propagation();
                let _ = weak_for_keys.update(cx, |app, cx| {
                    app.toggle_command_palette(window, cx);
                });
                return;
            }
            if ks.key == "escape" {
                let closed = weak_for_keys
                    .update(cx, |app, cx| app.handle_escape(window, cx))
                    .unwrap_or(false);
                if closed {
                    cx.stop_propagation();
                }
                return;
            }
            if (ks.key == "down" || ks.key == "up")
                && !ks.modifiers.control
                && !ks.modifiers.alt
                && !ks.modifiers.platform
            {
                let handled = weak_for_keys
                    .update(cx, |app, cx| {
                        if app.title_search_open {
                            app.move_search_selection(if ks.key == "down" { 1 } else { -1 }, cx);
                            true
                        } else if !app.any_text_input_focused(window, cx) {
                            let step = if ks.modifiers.shift { 0.01 } else { 0.03 };
                            let delta = if ks.key == "up" { step } else { -step };
                            app.adjust_volume_delta(delta, window, cx);
                            app.flash_volume_popover(cx);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if handled {
                    cx.stop_propagation();
                    return;
                }
            }
            if (ks.key == "enter" || ks.key == "return")
                && !ks.modifiers.control
                && !ks.modifiers.alt
                && !ks.modifiers.platform
            {
                let handled = weak_for_keys
                    .update(cx, |app, cx| {
                        if app.title_search_open
                            && !app.search_input.read(cx).focus_handle(cx).is_focused(window)
                        {
                            let q = app.search_input.read(cx).value().to_string();
                            app.activate_search_selection(&q, window, cx);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if handled {
                    cx.stop_propagation();
                    return;
                }
            }
            if ks.modifiers.alt && !ks.modifiers.control {
                if ks.key == "left" {
                    cx.stop_propagation();
                    let _ = weak_for_keys.update(cx, |app, cx| app.go_back(window, cx));
                    return;
                } else if ks.key == "right" {
                    cx.stop_propagation();
                    let _ = weak_for_keys.update(cx, |app, cx| app.go_forward(window, cx));
                    return;
                }
            }
            if (ks.key == " " || ks.key == "space")
                && !ks.modifiers.control
                && !ks.modifiers.alt
                && !ks.modifiers.platform
            {
                let input_focused = weak_for_keys
                    .read_with(cx, |app, cx| app.any_text_input_focused(window, cx))
                    .unwrap_or(false);
                if !input_focused {
                    cx.stop_propagation();
                    let _ = weak_for_keys.update(cx, |app, cx| {
                        app.toggle_play_pause(cx);
                    });
                }
            }
        }));
        subscriptions.push(cx.subscribe_in(
            &search_input,
            window,
            |this, state, event: &InputEvent, window, cx| match event {
                InputEvent::Focus => {
                    if !this.title_search_open {
                        this.open_unified_search(window, cx);
                    }
                }
                InputEvent::Change => {
                    let q = state.read(cx).value().to_string();
                    this.search_nav_index = None;
                    if !q.trim().is_empty()
                        && state.read(cx).focus_handle(cx).is_focused(window)
                    {
                        this.title_search_open = true;
                    }
                    this.fetch_live_search(q, cx);
                }
                InputEvent::PressEnter { .. } => {
                    let q = state.read(cx).value().to_string();
                    this.activate_search_selection(&q, window, cx);
                }
                _ => {}
            },
        ));
        subscriptions.push(cx.subscribe(
            &playlist_filter_input,
            |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &liked_filter_input,
            |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &discover_filter_input,
            |_this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &seek_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(_) => {
                    this.seeking_drag = true;
                }
                SliderEvent::Release(val) => {
                    this.seeking_drag = false;
                    let dur = this.audio_snapshot.duration_secs.max(1.0);
                    let target = (val.end() / 100.0) * dur;
                    this.audio.seek(target);
                    this.audio_snapshot.position_secs = target;
                    this.reset_lyric_scroll_sync();
                    cx.notify();
                }
            },
        ));
        subscriptions.push(cx.subscribe(
            &volume_slider,
            |this, _, event: &SliderEvent, cx| {
                let (SliderEvent::Change(val) | SliderEvent::Release(val)) = event;
                let vol = (val.end() / 100.0).clamp(0.0, 1.0);
                this.config.volume = vol;
                this.muted = vol <= 0.001;
                this.audio.set_volume(vol);
                if matches!(event, SliderEvent::Release(_)) {
                    this.config.save();
                }
                cx.notify();
            },
        ));

        let poll_task = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(65))
                    .await;
                let alive = this.update_in(cx, |app, window, cx| {
                    while let Ok(ev) = app.smtc_rx.try_recv() {
                        app.handle_smtc_event(ev, window, cx);
                    }
                    let snap = app.audio.snapshot();
                    let ended = snap.ended_generation != app.last_ended_gen;
                    let stalled = snap.stalled_generation != app.last_stalled_gen;
                    let mut changed = snap.is_playing != app.audio_snapshot.is_playing
                        || snap.is_loading != app.audio_snapshot.is_loading
                        || (snap.position_secs - app.audio_snapshot.position_secs).abs() > 0.25
                        || snap.is_playing;

                    app.audio_snapshot = snap.clone();

                    if app.route == Route::Home
                        && !app.title_search_open
                        && !app.home_shelves.is_empty()
                        && app.last_hero_advance.elapsed() >= Duration::from_secs(6)
                    {
                        app.hero_index = app.hero_index.wrapping_add(1);
                        app.last_hero_advance = std::time::Instant::now();
                        changed = true;
                    }

                    if !app.seeking_drag {
                        let pct = if snap.duration_secs > 0.0 {
                            (snap.position_secs / snap.duration_secs * 100.0).clamp(0.0, 100.0)
                        } else {
                            0.0
                        };
                        app.seek_slider.update(cx, |slider, cx| {
                            slider.set_value(pct, window, cx);
                        });
                    }

                    if !app.lyrics.lines.is_empty()
                        && let Some(track) = app.current_track().cloned()
                    {
                        let pos_ms = (snap.position_secs * 1000.0) as u64;
                        let active_ix = app.lyrics.scroll_line_index(pos_ms);
                        let moved_cinema = step_lyric_scroll(
                            &app.cinema_lyrics_scroll,
                            &track.video_id,
                            active_ix,
                            &mut app.cinema_synced_key,
                            &mut app.cinema_auto_gliding,
                            &mut app.cinema_last_y,
                        );
                        let moved_drawer = step_lyric_scroll(
                            &app.drawer_lyrics_scroll,
                            &track.video_id,
                            active_ix,
                            &mut app.drawer_synced_key,
                            &mut app.drawer_auto_gliding,
                            &mut app.drawer_last_y,
                        );
                        if moved_cinema || moved_drawer {
                            changed = true;
                        }
                    }

                    if snap.is_playing {
                        app.active_listen_secs += 0.065;
                        let cur_token = app.audio.current_token();
                        if should_record_recently_played(
                            snap.is_playing,
                            app.active_listen_secs,
                            app.active_listen_history_recorded,
                            cur_token,
                            app.active_listen_token,
                        ) && let Some(cur) = app.current_track().cloned()
                        {
                            app.active_listen_history_recorded = true;
                            app.audio.touch_cache(&cur.video_id);
                            app.record_recently_played(cur);
                            changed = true;
                        }
                        if app.active_listen_secs >= 7.0
                            && !app.active_listen_recorded
                            && cur_token == app.active_listen_token
                            && let Some(cur) = app.current_track().cloned()
                        {
                            app.active_listen_recorded = true;
                            app.taste_profile.record_engagement(&cur, 2.0);
                            app.taste_profile.save();
                            app.replenish_recommendations_if_needed(cx);
                        }
                    }

                    if app.config.autoplay_radio
                        && app.queue_index.is_some_and(|ix| ix + 3 >= app.queue.len())
                    {
                        app.replenish_recommendations_if_needed(cx);
                    }

                    // Infinite Up Next queue: auto-fetch ~15 more similar tracks when scrolled near bottom
                    let viewing_cinema_queue =
                        app.route == Route::NowPlaying && app.right_drawer_tab == RightDrawerTab::Queue;
                    let viewing_drawer_queue =
                        app.right_drawer_open && app.right_drawer_tab == RightDrawerTab::Queue;
                    if !app.recommend_in_flight
                        && !app.queue.is_empty()
                        && app.last_scroll_recommend_at.elapsed() >= Duration::from_secs(2)
                        && (viewing_cinema_queue || viewing_drawer_queue)
                    {
                        let handle = if viewing_cinema_queue {
                            &app.cinema_queue_scroll
                        } else {
                            &app.drawer_queue_scroll
                        };
                        let max_y = handle.max_offset().y.as_f32();
                        let cur_y = -handle.offset().y.as_f32();
                        if should_load_more_queue_on_scroll(cur_y, max_y) {
                            app.last_scroll_recommend_at = std::time::Instant::now();
                            app.load_more_queue_recommendations(cx);
                            changed = true;
                        }
                    }

                    app.sync_marquee_timer();
                    if app.route == Route::NowPlaying && app.current_track().is_some() {
                        changed = true;
                    }

                    // Poll sleep timer expiration and live countdown updates
                    if let Some(end_at) = app.sleep_timer_end {
                        if std::time::Instant::now() >= end_at {
                            app.sleep_timer_end = None;
                            app.sleep_timer_total_mins = None;
                            app.audio.pause();
                            if let Some(smtc) = &app.smtc {
                                smtc.set_playback(false, snap.position_secs);
                            }
                            app.toast(
                                NotificationType::Info,
                                "Sleep timer ended — playback paused",
                                window,
                                cx,
                            );
                            changed = true;
                        } else if app.sleep_timer_modal_open || app.route == Route::NowPlaying {
                            changed = true;
                        }
                    }

                    // Follow OS light/dark theme when System theme mode is active
                    if app.config.theme_mode == ThemeModePref::System {
                        let sys_dark = system_is_dark(cx);
                        if sys_dark != app.config.dark_mode {
                            app.config.dark_mode = sys_dark;
                            sync_gpui_theme(
                                sys_dark,
                                app.active_accent,
                                app.config.backdrop,
                                Some(window),
                                cx,
                            );
                            changed = true;
                        }
                    }

                    if stalled {
                        app.last_stalled_gen = snap.stalled_generation;
                        app.recover_stalled_track(cx);
                    } else if ended {
                        app.last_ended_gen = snap.ended_generation;
                        app.on_track_finished(window, cx);
                    }

                    if let Some(smtc) = &app.smtc
                        && snap.is_playing
                        && (snap.position_secs as u64) % 3 == 0
                    {
                        smtc.set_playback(true, snap.position_secs);
                    }

                    if changed {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });

        let mut app = Self {
            route: Route::Home,
            history_back: Vec::new(),
            history_forward: Vec::new(),
            right_drawer_open: false,
            right_drawer_tab: RightDrawerTab::Queue,
            route_epoch: 0,
            route_transition: RouteTransition::Fade,
            hero_index: 0,
            last_hero_advance: std::time::Instant::now(),
            title_search_open: false,
            focus_handle,
            config,
            sidecar,
            resolver,
            audio,
            audio_snapshot,
            smtc,
            last_ended_gen: 0,
            last_stalled_gen: 0,
            stalled_recovery_attempts: 0,
            active_accent,
            blurred_cover: None,
            muted: false,
            pre_mute_volume: 0.78,
            shuffle: false,
            repeat: RepeatMode::Off,
            queue: Vec::new(),
            queue_index: None,
            lyrics: LyricsData::default(),
            lyrics_loading: false,
            playback_error: None,
            home_shelves: Vec::new(),
            home_loading: true,
            home_error: None,
            explore_data: None,
            explore_loading: false,
            discover_tab: DiscoverTab::All,
            mood_playlists: Vec::new(),
            mood_loading: false,
            search_filter: SearchFilter::All,
            search_scope: None,
            search_suggestions: Vec::new(),
            search_results: None,
            search_error: None,
            search_loading: false,
            live_search_results: None,
            live_search_loading: false,
            live_search_seq: 0,
            album_detail: None,
            album_loading: false,
            artist_detail: None,
            artist_loading: false,
            artist_show_all_songs: false,
            playlist_detail: None,
            playlist_loading: false,
            podcast_detail: None,
            podcast_loading: false,
            library_tab: LibraryTab::Playlists,
            library_loading: false,
            search_input,
            playlist_filter_input,
            liked_filter_input,
            discover_filter_input,
            seek_slider,
            volume_slider,
            seeking_drag: false,
            page_scroll: ScrollHandle::new(),
            cinema_lyrics_scroll: ScrollHandle::new(),
            drawer_lyrics_scroll: ScrollHandle::new(),
            cinema_queue_scroll: ScrollHandle::new(),
            drawer_queue_scroll: ScrollHandle::new(),
            cinema_synced_key: None,
            drawer_synced_key: None,
            cinema_auto_gliding: false,
            drawer_auto_gliding: false,
            cinema_last_y: None,
            drawer_last_y: None,
            search_nav_index: None,
            volume_popover_open: false,
            volume_hover_btn: false,
            volume_hover_bridge: false,
            volume_hover_popover: false,
            volume_dragging: false,
            volume_track_bounds: Rc::new(Cell::new(None)),
            volume_hover_epoch: 0,
            taste_profile,
            active_listen_token: 0,
            active_listen_secs: 0.0,
            active_listen_recorded: false,
            active_listen_history_recorded: false,
            marquee_started_at: std::time::Instant::now(),
            marquee_track_id: String::new(),
            local_playlist_seq: 0,
            recommend_in_flight: false,
            pending_next_after_recommend: false,
            eq_modal_open: false,
            sleep_timer_end: None,
            sleep_timer_total_mins: None,
            sleep_timer_modal_open: false,
            details_modal_open: false,
            details_selected_artist: None,
            details_artist_info: None,
            details_artist_loading: false,
            downloads,
            update_state: DesktopUpdateState::Idle,
            update_prompt_open: false,
            manually_queued_ids: HashSet::new(),
            last_scroll_recommend_at: std::time::Instant::now(),
            smtc_rx,
            _subscriptions: subscriptions,
            _tasks: vec![poll_task],
        };

        app.load_home(cx);
        app.load_explore(cx);
        if updater::is_release_build() {
            app.check_updates_on_startup(cx);
        }
        app
    }

    pub fn current_track(&self) -> Option<&TrackItem> {
        self.queue_index.and_then(|ix| self.queue.get(ix))
    }

    pub fn toast(&self, kind: NotificationType, msg: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        let msg: SharedString = msg.into();
        let note = match kind {
            NotificationType::Info => Notification::info(msg),
            NotificationType::Success => Notification::success(msg),
            NotificationType::Warning => Notification::warning(msg),
            NotificationType::Error => Notification::error(msg),
        };
        window.push_notification(note, cx);
    }

    pub fn can_go_back(&self) -> bool {
        !self.history_back.is_empty()
    }

    pub fn navigate(&mut self, next: Route, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search_overlays(window, cx);
        if !push_history(&mut self.route, &mut self.history_back, &mut self.history_forward, next.clone()) {
            cx.notify();
            return;
        }
        self.route_transition = RouteTransition::Fade;
        self.route_epoch = self.route_epoch.wrapping_add(1);
        if next == Route::Home {
            self.last_hero_advance = std::time::Instant::now();
        }
        self.on_route_entered(&next, window, cx);
        cx.notify();
    }

    pub fn expand_now_playing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search_overlays(window, cx);
        if !push_history(
            &mut self.route,
            &mut self.history_back,
            &mut self.history_forward,
            Route::NowPlaying,
        ) {
            cx.notify();
            return;
        }
        self.route_transition = RouteTransition::ExpandPlayer;
        self.route_epoch = self.route_epoch.wrapping_add(1);
        self.on_route_entered(&Route::NowPlaying, window, cx);
        cx.notify();
    }

    pub fn collapse_now_playing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search_overlays(window, cx);
        let target = if let Some(prev) = step_back(
            &mut self.route,
            &mut self.history_back,
            &mut self.history_forward,
        ) {
            prev
        } else {
            if self.route == Route::Home {
                cx.notify();
                return;
            }
            self.route = Route::Home;
            self.history_forward.clear();
            Route::Home
        };
        self.route_transition = RouteTransition::CollapsePlayer;
        self.route_epoch = self.route_epoch.wrapping_add(1);
        if target == Route::Home {
            self.last_hero_advance = std::time::Instant::now();
        }
        self.on_route_entered(&target, window, cx);
        cx.notify();
    }

    pub fn open_unified_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.title_search_open = true;
        self.search_nav_index = None;
        self.search_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.live_search_results = None;
        self.live_search_loading = false;
        self.search_input.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    pub fn toggle_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.title_search_open {
            self.close_search_overlays(window, cx);
        } else {
            self.open_unified_search(window, cx);
        }
    }

    pub fn handle_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.eq_modal_open {
            self.eq_modal_open = false;
            self.focus_handle.focus(window, cx);
            cx.notify();
            return true;
        }
        if self.sleep_timer_modal_open {
            self.sleep_timer_modal_open = false;
            self.focus_handle.focus(window, cx);
            cx.notify();
            return true;
        }
        if self.details_modal_open {
            self.details_modal_open = false;
            self.focus_handle.focus(window, cx);
            cx.notify();
            return true;
        }
        if self.title_search_open {
            self.close_search_overlays(window, cx);
            return true;
        }
        if self.right_drawer_open {
            self.right_drawer_open = false;
            self.focus_handle.focus(window, cx);
            cx.notify();
            return true;
        }
        if self.volume_popover_open {
            self.close_volume_popover(cx);
            return true;
        }
        false
    }

    pub fn close_volume_popover(&mut self, cx: &mut Context<Self>) {
        self.volume_hover_epoch = self.volume_hover_epoch.wrapping_add(1);
        self.volume_hover_btn = false;
        self.volume_hover_bridge = false;
        self.volume_hover_popover = false;
        self.volume_dragging = false;
        self.volume_popover_open = false;
        cx.notify();
    }

    pub fn set_volume_hover(&mut self, zone: u8, hovered: bool, cx: &mut Context<Self>) {
        match zone {
            0 => self.volume_hover_btn = hovered,
            1 => self.volume_hover_bridge = hovered,
            _ => self.volume_hover_popover = hovered,
        }
        self.volume_hover_epoch = self.volume_hover_epoch.wrapping_add(1);
        if hovered {
            if !self.volume_popover_open {
                self.volume_popover_open = true;
            }
            cx.notify();
            return;
        }
        if !self.volume_hover_btn
            && !self.volume_hover_bridge
            && !self.volume_hover_popover
            && !self.volume_dragging
        {
            let epoch = self.volume_hover_epoch;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(220))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.volume_hover_epoch == epoch
                        && !app.volume_hover_btn
                        && !app.volume_hover_bridge
                        && !app.volume_hover_popover
                        && !app.volume_dragging
                        && app.volume_popover_open
                    {
                        app.volume_popover_open = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn set_volume_dragging(&mut self, dragging: bool, cx: &mut Context<Self>) {
        self.volume_dragging = dragging;
        if dragging {
            self.volume_hover_epoch = self.volume_hover_epoch.wrapping_add(1);
            self.volume_popover_open = true;
            cx.notify();
        } else {
            self.config.save();
            if !self.volume_hover_btn
                && !self.volume_hover_bridge
                && !self.volume_hover_popover
                && self.volume_popover_open
            {
                self.set_volume_hover(2, false, cx);
            } else {
                cx.notify();
            }
        }
    }

    pub fn set_volume_level(
        &mut self,
        vol: f32,
        save: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let vol = vol.clamp(0.0, 1.0);
        self.config.volume = vol;
        self.muted = vol <= 0.001;
        if !self.muted {
            self.pre_mute_volume = vol;
        }
        self.audio.set_volume(vol);
        if save {
            self.config.save();
        }
        self.volume_slider
            .update(cx, |s, cx| s.set_value((vol * 100.0).round(), window, cx));
        cx.notify();
    }

    pub fn flash_volume_popover(&mut self, cx: &mut Context<Self>) {
        self.volume_hover_epoch = self.volume_hover_epoch.wrapping_add(1);
        self.volume_popover_open = true;
        cx.notify();
        if !self.volume_hover_btn
            && !self.volume_hover_bridge
            && !self.volume_hover_popover
            && !self.volume_dragging
        {
            let epoch = self.volume_hover_epoch;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(1400))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.volume_hover_epoch == epoch
                        && !app.volume_hover_btn
                        && !app.volume_hover_bridge
                        && !app.volume_hover_popover
                        && !app.volume_dragging
                        && app.volume_popover_open
                    {
                        app.volume_popover_open = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn set_volume_from_cursor_y(
        &mut self,
        cursor_y: Pixels,
        save: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(bounds) = self.volume_track_bounds.get()
            && bounds.size.height > px(16.0)
        {
            // Match the 16px thumb's half-height inset so the knob center tracks the cursor.
            let pad = px(8.0);
            let top = bounds.origin.y + pad;
            let usable = bounds.size.height - pad * 2.0;
            let ratio = ((cursor_y - top) / usable).clamp(0.0, 1.0);
            self.set_volume_level(1.0 - ratio, save, window, cx);
        }
    }

    pub fn close_search_overlays(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.title_search_open = false;
        self.search_nav_index = None;
        self.live_search_results = None;
        self.live_search_loading = false;
        self.search_input
            .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    pub fn remove_recent_search(&mut self, query: &str, cx: &mut Context<Self>) {
        self.config.recent_searches.retain(|s| s != query);
        self.config.save();
        self.search_nav_index = None;
        cx.notify();
    }

    pub fn clear_recent_searches(&mut self, cx: &mut Context<Self>) {
        self.config.recent_searches.clear();
        self.config.save();
        self.search_nav_index = None;
        cx.notify();
    }

    pub fn move_search_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let q = self.search_input.read(cx).value().to_string();
        let targets = collect_unified_nav_targets(
            &q,
            &self.config.recent_searches,
            self.live_search_results.as_ref(),
        );
        if targets.is_empty() {
            self.search_nav_index = None;
            return;
        }
        let next = match (self.search_nav_index, delta >= 0) {
            (None, true) => 0,
            (None, false) => targets.len() - 1,
            (Some(cur), true) => (cur + 1) % targets.len(),
            (Some(cur), false) => if cur == 0 { targets.len() - 1 } else { cur - 1 },
        };
        self.search_nav_index = Some(next);
        cx.notify();
    }

    pub fn activate_search_selection(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ix) = self.search_nav_index
            && let Some(target) = collect_unified_nav_targets(
                query,
                &self.config.recent_searches,
                self.live_search_results.as_ref(),
            )
            .get(ix)
            .cloned()
        {
            match target {
                SearchNavTarget::Track(tr) => self.play_live_track(tr, window, cx),
                SearchNavTarget::Card(card) => self.open_live_card(&card, window, cx),
                SearchNavTarget::ViewAll(q) => {
                    self.close_search_overlays(window, cx);
                    self.search_input.update(cx, |s, cx| s.set_value(q.clone(), window, cx));
                    self.navigate(Route::Search, window, cx);
                    self.run_search(q, cx);
                }
                SearchNavTarget::RecentSearch(q) => {
                    self.search_nav_index = None;
                    self.search_input
                        .update(cx, |s, cx| s.set_value(q.clone(), window, cx));
                    self.title_search_open = true;
                    self.fetch_live_search(q, cx);
                    self.search_input.read(cx).focus_handle(cx).focus(window, cx);
                    cx.notify();
                }
                SearchNavTarget::QuickJump { route, library_tab } => {
                    if let Some(tab) = library_tab {
                        self.library_tab = tab;
                    }
                    if route == Route::NowPlaying {
                        self.expand_now_playing(window, cx);
                    } else {
                        self.navigate(route, window, cx);
                    }
                }
            }
            return;
        }

        let trimmed = query.trim().to_string();
        if !trimmed.is_empty() {
            self.close_search_overlays(window, cx);
            self.search_input
                .update(cx, |s, cx| s.set_value(trimmed.clone(), window, cx));
            self.navigate(Route::Search, window, cx);
            self.run_search(trimmed, cx);
        }
    }

    pub fn any_text_input_focused(&self, window: &Window, cx: &App) -> bool {
        [
            &self.search_input,
            &self.playlist_filter_input,
            &self.liked_filter_input,
            &self.discover_filter_input,
        ]
        .iter()
        .any(|inp| inp.read(cx).focus_handle(cx).is_focused(window))
    }

    pub fn play_live_track(&mut self, track: TrackItem, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search_overlays(window, cx);
        self.play_track(track, None, true, cx);
    }

    pub fn open_live_card(&mut self, card: &MediaCardItem, window: &mut Window, cx: &mut Context<Self>) {
        self.close_search_overlays(window, cx);
        self.open_card(card, window, cx);
    }

    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = step_back(&mut self.route, &mut self.history_back, &mut self.history_forward) {
            self.route_transition = RouteTransition::Back;
            self.route_epoch = self.route_epoch.wrapping_add(1);
            self.on_route_entered(&prev, window, cx);
            cx.notify();
        }
    }

    pub fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = step_forward(&mut self.route, &mut self.history_back, &mut self.history_forward) {
            self.route_transition = RouteTransition::Fade;
            self.route_epoch = self.route_epoch.wrapping_add(1);
            self.on_route_entered(&next, window, cx);
            cx.notify();
        }
    }

    fn on_route_entered(&mut self, route: &Route, _window: &mut Window, cx: &mut Context<Self>) {
        ReqwestHttpClient::prioritize_new_view();
        self.page_scroll.set_offset(point(px(0.), px(0.)));
        self.close_volume_popover(cx);
        match route {
            Route::Home if self.home_shelves.is_empty() => self.load_home(cx),
            Route::Explore if self.explore_data.is_none() => self.load_explore(cx),
            Route::MoodPlaylists { params, .. } => self.load_mood_playlists(params.clone(), cx),
            Route::Album(id) => self.load_album(id.clone(), cx),
            Route::Artist(id) => {
                self.artist_show_all_songs = false;
                self.load_artist(id.clone(), cx);
            }
            Route::Playlist(id) => self.load_playlist(id.clone(), cx),
            Route::Podcast(id) => self.load_podcast(id.clone(), cx),
            Route::Library => self.load_library(cx),
            Route::NowPlaying => self.marquee_started_at = std::time::Instant::now(),
            _ => {}
        }
    }

    pub fn sync_marquee_timer(&mut self) {
        let key = self
            .current_track()
            .map(|t| format!("{}\0{}", t.video_id, t.title))
            .unwrap_or_default();
        if self.marquee_track_id != key {
            self.marquee_track_id = key;
            self.marquee_started_at = std::time::Instant::now();
        }
    }

    fn track_from_card(card: &MediaCardItem) -> Option<TrackItem> {
        let vid = card.video_id.as_ref().filter(|v| !v.is_empty())?;
        Some(TrackItem {
            video_id: vid.clone(),
            title: card.title.clone(),
            artists: if card.subtitle.is_empty() {
                Vec::new()
            } else {
                vec![ArtistRef {
                    name: card.subtitle.clone(),
                    id: None,
                }]
            },
            thumbnail_url: card.thumbnail_url.clone(),
            is_explicit: card.is_explicit,
            result_type: card.kind.clone(),
            ..Default::default()
        })
    }

    pub fn enqueue_card_end(&mut self, card: &MediaCardItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(vid) = card.video_id.as_ref().filter(|v| !v.is_empty()) {
            let track = self
                .find_track_by_id(vid)
                .or_else(|| Self::track_from_card(card));
            if let Some(tr) = track {
                self.enqueue_end(tr, window, cx);
            }
        }
    }

    pub fn open_card(&mut self, card: &MediaCardItem, window: &mut Window, cx: &mut Context<Self>) {
        let kind = card.kind.as_str();
        if let Some(track) = Self::track_from_card(card) {
            self.play_track(track, None, true, cx);
            return;
        }
        if kind == "artist" {
            let id = card
                .browse_id
                .as_ref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&card.id)
                .clone();
            if !id.is_empty() {
                self.navigate(Route::Artist(id), window, cx);
            }
            return;
        }
        if kind == "podcast" {
            let pid = card
                .browse_id
                .clone()
                .or_else(|| card.playlist_id.clone())
                .unwrap_or_else(|| card.id.clone());
            self.navigate(Route::Podcast(pid), window, cx);
            return;
        }
        if kind == "album" || card.browse_id.as_deref().is_some_and(|b| b.starts_with("MPREb")) {
            let id = card
                .browse_id
                .as_ref()
                .filter(|s| !s.is_empty())
                .unwrap_or(&card.id)
                .clone();
            if !id.is_empty() {
                if crate::models::catalog::is_single_release_card(card) {
                    let sidecar = self.sidecar.clone();
                    cx.spawn(async move |this, cx| {
                        let res = sidecar
                            .call::<AlbumDetailData>("get_album", json!({ "browse_id": id }))
                            .await;
                        let _ = this.update(cx, |app, cx| match res {
                            Ok(data) if data.tracks.len() == 1 => {
                                let track = data.tracks[0].clone();
                                app.play_track(track, None, true, cx);
                            }
                            Ok(data) if data.tracks.len() > 1 => {
                                app.history_back.push(app.route.clone());
                                app.history_forward.clear();
                                app.route = Route::Album(id.clone());
                                app.route_transition = RouteTransition::Fade;
                                app.route_epoch = app.route_epoch.wrapping_add(1);
                                app.album_detail = Some(data);
                                app.album_loading = false;
                                cx.notify();
                            }
                            _ => {
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                } else {
                    self.navigate(Route::Album(id), window, cx);
                }
                return;
            }
        }
        if let Some(pid) = &card.playlist_id {
            self.navigate(Route::Playlist(pid.clone()), window, cx);
        } else if let Some(bid) = &card.browse_id {
            if bid.starts_with("UC") {
                self.navigate(Route::Artist(bid.clone()), window, cx);
            } else if bid.starts_with("VL") || bid.starts_with("PL") || bid.starts_with("RD") {
                self.navigate(Route::Playlist(bid.clone()), window, cx);
            } else {
                self.navigate(Route::Album(bid.clone()), window, cx);
            }
        }
    }

    pub fn load_home(&mut self, cx: &mut Context<Self>) {
        self.home_loading = true;
        self.home_error = None;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<Vec<CatalogShelf>>("get_home", json!({ "limit": 12 }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.home_loading = false;
                match res {
                    Ok(shelves) => {
                        let hero_urls: Vec<String> = shelves
                            .iter()
                            .flat_map(|s| s.items.iter())
                            .filter_map(|it| it.thumbnail_url.as_deref())
                            .take(6)
                            .map(crate::ui::pages::home::hero_hd_url)
                            .collect();
                        ReqwestHttpClient::prefetch_urls_bg(hero_urls);
                        app.home_shelves = shelves;
                    }
                    Err(err) => app.home_error = Some(err.to_string()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_explore(&mut self, cx: &mut Context<Self>) {
        self.explore_loading = true;
        let sidecar = self.sidecar.clone();
        let country = self.config.country_code.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<ExploreData>("get_explore", json!({ "country": country }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.explore_loading = false;
                if let Ok(data) = res {
                    app.explore_data = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_mood_playlists(&mut self, params: String, cx: &mut Context<Self>) {
        self.mood_loading = true;
        self.mood_playlists.clear();
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<Vec<MediaCardItem>>("get_mood_playlists", json!({ "params": params }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.mood_loading = false;
                if let Ok(items) = res {
                    app.mood_playlists = items;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn fetch_live_search(&mut self, query: String, cx: &mut Context<Self>) {
        let trimmed = query.trim().to_string();
        self.live_search_seq = self.live_search_seq.wrapping_add(1);
        let seq = self.live_search_seq;

        if trimmed.is_empty() {
            self.search_suggestions.clear();
            self.live_search_results = None;
            self.live_search_loading = false;
            cx.notify();
            return;
        }

        self.live_search_loading = true;
        ReqwestHttpClient::prioritize_new_view();
        cx.notify();

        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(90))
                .await;

            let still_latest = this
                .read_with(cx, |app, _| app.live_search_seq == seq)
                .unwrap_or(false);
            if !still_latest {
                return;
            }

            let sug_fut = sidecar
                .call::<Vec<String>>("get_search_suggestions", json!({ "query": trimmed }));
            let search_fut = sidecar.call::<SearchResponseData>(
                "search",
                json!({ "query": trimmed, "filter": null, "scope": null, "limit": 10 }),
            );
            let (sug_res, search_res) = futures::join!(sug_fut, search_fut);

            let _ = this.update(cx, |app, cx| {
                if app.live_search_seq != seq {
                    return;
                }
                app.live_search_loading = false;
                if let Ok(suggestions) = sug_res {
                    app.search_suggestions = suggestions;
                }
                if let Ok(mut results) = search_res {
                    if !app.config.allow_explicit {
                        filter_search_explicit(&mut results);
                    }
                    app.live_search_results = Some(results);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn search_local_library(&self, query: &str, filter: Option<&str>) -> SearchResponseData {
        let q = query.trim().to_lowercase();
        let match_str = |s: &str| s.to_lowercase().contains(&q);
        let match_track = |t: &TrackItem| {
            match_str(&t.title)
                || match_str(&t.artist_line())
                || t.album.as_ref().is_some_and(|a| match_str(&a.name))
        };
        let match_card = |c: &MediaCardItem| match_str(&c.title) || match_str(&c.subtitle);

        let mut seen_vids = HashSet::new();
        let mut tracks = Vec::new();
        let want_tracks = matches!(filter, None | Some("songs") | Some("videos"));
        if want_tracks {
            for tr in self
                .config
                .liked_tracks
                .iter()
                .chain(self.config.recently_played.iter())
                .chain(self.config.local_playlists.iter().flat_map(|p| p.tracks.iter()))
                .chain(self.home_shelves.iter().flat_map(|s| s.tracks.iter()))
            {
                if match_track(tr) && seen_vids.insert(tr.video_id.clone()) {
                    tracks.push(tr.clone());
                }
            }
        }

        let albums = if matches!(filter, None | Some("albums")) {
            self.config
                .saved_albums
                .iter()
                .filter(|c| match_card(c))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let artists = if matches!(filter, None | Some("artists")) {
            self.config
                .followed_artists
                .iter()
                .filter(|c| match_card(c))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let playlists = if matches!(filter, None | Some("playlists")) {
            self.config
                .local_playlists
                .iter()
                .map(|p| p.to_card())
                .filter(|c| match_card(c))
                .collect()
        } else {
            Vec::new()
        };
        let podcasts = if matches!(filter, None | Some("podcasts")) {
            self.config
                .saved_podcasts
                .iter()
                .filter(|c| match_card(c))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };

        let top_result = if filter.is_none() {
            albums
                .first()
                .cloned()
                .or_else(|| artists.first().cloned())
                .or_else(|| playlists.first().cloned())
                .or_else(|| {
                    tracks.first().map(|t| MediaCardItem {
                        kind: "song".into(),
                        id: t.video_id.clone(),
                        title: t.title.clone(),
                        subtitle: t.artist_line(),
                        thumbnail_url: t.thumbnail_url.clone(),
                        video_id: Some(t.video_id.clone()),
                        is_explicit: t.is_explicit,
                        ..Default::default()
                    })
                })
        } else {
            None
        };

        SearchResponseData {
            query: query.to_string(),
            filter: filter.map(str::to_string),
            scope: Some("library".to_string()),
            top_result,
            tracks,
            albums,
            artists,
            playlists,
            podcasts,
        }
    }

    pub fn run_search(&mut self, query: String, cx: &mut Context<Self>) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        ReqwestHttpClient::prioritize_new_view();
        self.search_error = None;
        self.search_suggestions.clear();
        self.config.recent_searches.retain(|s| s != &q);
        self.config.recent_searches.insert(0, q.clone());
        self.config.recent_searches.truncate(6);
        self.config.save();

        let filter = self.search_filter.api_filter().map(str::to_string);
        let scope = self.search_scope.clone();

        if scope.as_deref() == Some("library") {
            self.search_loading = false;
            self.search_results = Some(self.search_local_library(&q, filter.as_deref()));
            cx.notify();
            return;
        }

        self.search_loading = true;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<SearchResponseData>(
                    "search",
                    json!({ "query": q, "filter": filter, "scope": scope, "limit": 30 }),
                )
                .await;
            let _ = this.update(cx, |app, cx| {
                app.search_loading = false;
                match res {
                    Ok(mut data) => {
                        app.search_error = None;
                        if !app.config.allow_explicit {
                            filter_search_explicit(&mut data);
                        }
                        app.search_results = Some(data);
                    }
                    Err(err) => {
                        app.search_results = None;
                        app.search_error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_album(&mut self, browse_id: String, cx: &mut Context<Self>) {
        if self
            .album_detail
            .as_ref()
            .is_some_and(|a| a.browse_id == browse_id && !a.tracks.is_empty())
        {
            self.album_loading = false;
            return;
        }
        if self.album_detail.as_ref().is_some_and(|a| a.browse_id != browse_id) {
            self.album_detail = None;
        }
        self.album_loading = true;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<AlbumDetailData>("get_album", json!({ "browse_id": browse_id }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.album_loading = false;
                if let Ok(data) = res {
                    if data.tracks.len() == 1 && app.route == Route::Album(browse_id.clone()) {
                        if let Some(prev) = app.history_back.pop() {
                            app.route = prev;
                        }
                        let track = data.tracks[0].clone();
                        app.play_track(track, None, true, cx);
                        cx.notify();
                        return;
                    }
                    app.album_detail = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_artist(&mut self, channel_id: String, cx: &mut Context<Self>) {
        if self.artist_detail.as_ref().is_some_and(|a| a.channel_id != channel_id) {
            self.artist_detail = None;
        }
        self.artist_loading = true;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<ArtistDetailData>("get_artist", json!({ "channel_id": channel_id }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.artist_loading = false;
                if let Ok(data) = res {
                    app.artist_detail = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_playlist(&mut self, playlist_id: String, cx: &mut Context<Self>) {
        if let Some(lp) = self
            .config
            .local_playlists
            .iter()
            .find(|p| p.id == playlist_id)
        {
            self.playlist_detail = Some(lp.to_detail());
            self.playlist_loading = false;
            cx.notify();
            return;
        }
        if self.playlist_detail.as_ref().is_some_and(|p| p.id != playlist_id) {
            self.playlist_detail = None;
        }
        self.playlist_loading = true;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<PlaylistDetailData>("get_playlist", json!({ "playlist_id": playlist_id }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.playlist_loading = false;
                if let Ok(data) = res {
                    app.playlist_detail = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_podcast(&mut self, podcast_id: String, cx: &mut Context<Self>) {
        if self.podcast_detail.as_ref().is_some_and(|p| p.id != podcast_id) {
            self.podcast_detail = None;
        }
        self.podcast_loading = true;
        let sidecar = self.sidecar.clone();
        cx.spawn(async move |this, cx| {
            let res = sidecar
                .call::<PodcastDetailData>("get_podcast", json!({ "podcast_id": podcast_id }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.podcast_loading = false;
                if let Ok(data) = res {
                    app.podcast_detail = Some(data);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_library(&mut self, cx: &mut Context<Self>) {
        self.library_loading = false;
        cx.notify();
    }

    /// Plays a track immediately, updates SMTC/ambient art/lyrics, and optionally populates Up Next via `get_watch_playlist`.
    pub fn play_track(
        &mut self,
        track: TrackItem,
        explicit_queue: Option<Vec<TrackItem>>,
        fetch_watch_radio: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(mut list) = explicit_queue {
            let ix = list
                .iter()
                .position(|t| t.video_id == track.video_id)
                .unwrap_or_else(|| {
                    list.insert(0, track.clone());
                    0
                });
            self.queue = list;
            self.queue_index = Some(ix);
        } else {
            // Selecting an uncontextual track (e.g. search, home spotlight, or recent) rebuilds
            // a fresh Up Next queue tailored to that song & mood instead of reusing an old queue.
            self.queue = vec![track.clone()];
            self.queue_index = Some(0);
        }

        self.start_active_track(fetch_watch_radio, cx);
    }

    pub fn start_active_track(&mut self, fetch_watch_radio: bool, cx: &mut Context<Self>) {
        let Some(track) = self.current_track().cloned() else {
            return;
        };

        self.stalled_recovery_attempts = 0;
        self.manually_queued_ids.remove(&track.video_id);
        // Immediately stop previous song, update player bar state, and swap active track metadata/artwork on click
        self.audio.stop();
        let token = self.audio.next_token();
        self.audio
            .set_pending_duration(track.duration_seconds.unwrap_or(0) as f32);
        self.audio.set_loading(true);
        self.audio_snapshot = self.audio.snapshot();
        self.playback_error = None;
        self.blurred_cover = None;
        self.lyrics_loading = true;
        self.lyrics = LyricsData::default();
        self.reset_lyric_scroll_sync();
        self.sync_marquee_timer();
        self.active_listen_token = token;
        self.active_listen_secs = 0.0;
        self.active_listen_recorded = false;
        self.active_listen_history_recorded = false;

        if let Some(smtc) = &self.smtc {
            smtc.set_metadata(
                &track.title,
                &track.artist_line(),
                track.album.as_ref().map(|a| a.name.as_str()),
                track.thumbnail_url.as_deref(),
                track.duration_seconds.unwrap_or(0) as f32,
            );
            smtc.set_playback(false, 0.0);
        }

        // 1. Play permanent download first if available; otherwise resolve stream (falling back to cached file offline)
        let resolver = self.resolver.clone();
        let audio = self.audio.clone();
        let downloads = self.downloads.clone();
        let video_id = track.video_id.clone();
        let quality = self.config.audio_quality;
        let volume = if self.muted { 0.0 } else { self.config.volume };
        let fallback_dur = track.duration_seconds;

        cx.spawn(async move |this, cx| {
            if let Some(dl_path) = downloads.local_file_for(&video_id) {
                let audio_ref = audio.clone();
                let res = smol::unblock(move || {
                    audio_ref.play_local_path(token, &dl_path, fallback_dur, volume)
                })
                .await;
                if res.is_ok() {
                    let _ = this.update(cx, |app, cx| {
                        if app.audio.current_token() != token {
                            return;
                        }
                        app.playback_error = None;
                        if let Some(smtc) = &app.smtc {
                            smtc.set_playback(true, 0.0);
                        }
                        app.prefetch_next_track(cx);
                        cx.notify();
                    });
                    return;
                }
            }

            let mut attempt: u32 = 0;
            loop {
                let still_active = this
                    .read_with(cx, |app, _| app.audio.current_token() == token)
                    .unwrap_or(false);
                if !still_active {
                    return;
                }

                let res = async {
                    let stream = resolver.resolve(&video_id, quality).await?;
                    let audio_ref = audio.clone();
                    smol::unblock(move || {
                        audio_ref.play_resolved(token, &stream, fallback_dur, volume)
                    })
                    .await
                }
                .await;

                match res {
                    Ok(()) => {
                        let _ = this.update(cx, |app, cx| {
                            if app.audio.current_token() != token {
                                return;
                            }
                            app.playback_error = None;
                            if let Some(smtc) = &app.smtc {
                                smtc.set_playback(true, 0.0);
                            }
                            app.prefetch_next_track(cx);
                            cx.notify();
                        });
                        return;
                    }
                    Err(_err) => {
                        if let Some(cached_path) = audio.find_cached_file(&video_id) {
                            let audio_ref = audio.clone();
                            let cache_res = smol::unblock(move || {
                                audio_ref.play_local_path(token, &cached_path, fallback_dur, volume)
                            })
                            .await;
                            if cache_res.is_ok() {
                                let _ = this.update(cx, |app, cx| {
                                    if app.audio.current_token() != token {
                                        return;
                                    }
                                    app.playback_error = None;
                                    if let Some(smtc) = &app.smtc {
                                        smtc.set_playback(true, 0.0);
                                    }
                                    cx.notify();
                                });
                                return;
                            }
                        }
                        resolver.invalidate(&video_id, quality);
                        let _ = this.update(cx, |app, cx| {
                            if app.audio.current_token() != token {
                                return;
                            }
                            app.audio.set_loading(true);
                            app.playback_error = Some("Reconnecting".to_string());
                            cx.notify();
                        });
                        let wait_ms = match attempt {
                            0 => 800,
                            1 => 1500,
                            2 => 3000,
                            _ => 5000,
                        };
                        attempt = attempt.saturating_add(1);
                        cx.background_executor()
                            .timer(Duration::from_millis(wait_ms))
                            .await;
                    }
                }
            }
        })
        .detach();

        // 2. Ambient cover blur + dynamic theme tint (non-blocking background metadata)
        if let Some(cover_url) = track.thumbnail_url.clone() {
            cx.spawn(async move |this, cx| {
                if let Ok(art) = process_cover_ambient(cover_url).await {
                    let _ = this.update(cx, |app, cx| {
                        if app.audio.current_token() != token {
                            return;
                        }
                        app.blurred_cover = Some(art.blurred);
                        if app.config.dynamic_album_accent {
                            app.active_accent = art.accent;
                            let is_dark = app.config.theme_mode.is_dark(system_is_dark(cx));
                            sync_gpui_theme(
                                is_dark,
                                art.accent,
                                app.config.backdrop,
                                None,
                                cx,
                            );
                        }
                        cx.notify();
                    });
                }
            })
            .detach();
        }

        // 3. Lyrics (InnerTube + LRCLIB multi-source fallback) fetched & retried in the background without blocking audio start
        self.fetch_lyrics_for_track(track.clone(), token, cx);

        if fetch_watch_radio || (self.config.autoplay_radio && self.queue_index.is_some_and(|ix| ix + 3 >= self.queue.len())) {
            self.replenish_recommendations_if_needed(cx);
        }

        if let Some(q_ix) = self.queue_index {
            let upcoming_arts: Vec<String> = self
                .queue
                .iter()
                .skip(q_ix + 1)
                .take(5)
                .filter_map(|t| t.thumbnail_url.clone())
                .collect();
            ReqwestHttpClient::prefetch_urls_bg(upcoming_arts);
        }

        cx.notify();
    }

    pub fn recover_stalled_track(&mut self, cx: &mut Context<Self>) {
        let Some(track) = self.current_track().cloned() else {
            return;
        };
        let quality = self.config.audio_quality;
        if self.stalled_recovery_attempts >= 2 {
            self.playback_error = Some(format!(
                "Could not keep streaming \"{}\" — click Play to retry",
                track.title
            ));
            self.audio.set_loading(false);
            cx.notify();
            return;
        }
        self.stalled_recovery_attempts = self.stalled_recovery_attempts.saturating_add(1);
        let resume_pos = self.audio_snapshot.position_secs;
        let token = self.audio.next_token();
        self.audio.purge_track_cache(&track.video_id);
        self.resolver.invalidate(&track.video_id, quality);
        self.audio.set_loading(true);
        self.playback_error = None;
        cx.notify();

        let resolver = self.resolver.clone();
        let audio = self.audio.clone();
        let video_id = track.video_id.clone();
        let fallback_dur = track.duration_seconds;
        let volume = if self.muted { 0.0 } else { self.config.volume };

        cx.spawn(async move |this, cx| {
            let res = async {
                let stream = resolver.prefetch(&video_id, quality).await?;
                let audio_ref = audio.clone();
                smol::unblock(move || {
                    audio_ref.play_resolved(token, &stream, fallback_dur, volume)
                })
                .await
            }
            .await;

            let _ = this.update(cx, |app, cx| {
                if app.audio.current_token() != token {
                    return;
                }
                match res {
                    Ok(()) => {
                        app.playback_error = None;
                        if resume_pos > 2.5 {
                            app.audio.seek(resume_pos);
                        }
                        if let Some(smtc) = &app.smtc {
                            smtc.set_playback(true, resume_pos);
                        }
                    }
                    Err(err) => {
                        app.audio.set_loading(false);
                        app.playback_error = Some(format!("Stream recovery failed: {err}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn replenish_recommendations_if_needed(&mut self, cx: &mut Context<Self>) {
        if !self.config.autoplay_radio || self.recommend_in_flight {
            return;
        }
        let Some(ix) = self.queue_index else {
            return;
        };
        if ix + 3 < self.queue.len() && self.queue.len() > 1 {
            return;
        }
        self.fetch_queue_recommendations_inner(false, cx);
    }

    /// Loads ~15 more similar songs matching the active mood/track and tail of the queue (triggered on scroll).
    pub fn load_more_queue_recommendations(&mut self, cx: &mut Context<Self>) {
        if self.recommend_in_flight || self.queue.is_empty() {
            return;
        }
        self.fetch_queue_recommendations_inner(true, cx);
    }

    fn fetch_queue_recommendations_inner(&mut self, seed_from_tail: bool, cx: &mut Context<Self>) {
        if self.recommend_in_flight {
            return;
        }
        let Some(active_track) = self.current_track().cloned() else {
            self.pending_next_after_recommend = false;
            return;
        };
        let tail_track = if seed_from_tail {
            self.queue
                .last()
                .filter(|t| t.video_id != active_track.video_id)
                .cloned()
        } else {
            None
        };
        let primary_seed = tail_track
            .as_ref()
            .unwrap_or(&active_track)
            .video_id
            .clone();

        self.recommend_in_flight = true;
        let sidecar = self.sidecar.clone();
        let active_vid = active_track.video_id.clone();

        // Choose a distinct recent engaged or liked seed (or active track when extending from tail)
        let secondary_seed = if tail_track.is_some() {
            Some(active_vid.clone())
        } else {
            self.taste_profile
                .engaged_seeds
                .iter()
                .chain(self.config.liked_tracks.iter())
                .find(|t| !t.video_id.is_empty() && t.video_id != primary_seed)
                .map(|t| t.video_id.clone())
        };

        // Top affinity artist or current track's primary artist for fallback expansion
        let top_artist = active_track
            .artists
            .first()
            .map(|a| a.name.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| {
                self.taste_profile
                    .artist_scores
                    .iter()
                    .filter(|(_, s)| **s >= 2.0)
                    .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(name, _)| name.clone())
            });

        cx.spawn(async move |this, cx| {
            let mut candidates: Vec<TrackItem> = Vec::new();
            let mut watch_res = None;
            for attempt in 0..3u32 {
                if let Ok(w) = sidecar
                    .call::<WatchPlaylistData>(
                        "get_watch_playlist",
                        json!({ "video_id": primary_seed, "limit": 25 }),
                    )
                    .await
                {
                    watch_res = Some(w);
                    break;
                }
                if attempt < 2 {
                    cx.background_executor()
                        .timer(Duration::from_millis(1600 * (attempt as u64 + 1)))
                        .await;
                }
            }
            if let Some(w) = watch_res {
                candidates.extend(w.tracks);
            }

            if let Some(seed2) = secondary_seed
                && let Ok(w2) = sidecar
                    .call::<WatchPlaylistData>(
                        "get_watch_playlist",
                        json!({ "video_id": seed2, "limit": 25 }),
                    )
                    .await
            {
                candidates.extend(w2.tracks);
            }

            if candidates.len() < 18
                && let Some(artist_q) = top_artist
                && let Ok(sr) = sidecar
                    .call::<SearchResponseData>(
                        "search",
                        json!({ "query": artist_q, "filter": "songs", "scope": null, "limit": 20 }),
                    )
                    .await
            {
                candidates.extend(sr.tracks);
            }

            let _ = this.update(cx, |app, cx| {
                app.recommend_in_flight = false;
                let should_advance = std::mem::take(&mut app.pending_next_after_recommend);
                if candidates.is_empty() {
                    if should_advance {
                        app.audio.set_loading(false);
                    }
                    cx.notify();
                    return;
                }
                let existing: HashSet<String> =
                    app.queue.iter().map(|t| t.video_id.clone()).collect();

                let seed_ref = app.current_track().cloned();
                let picks = score_and_rank_recommendations(
                    &candidates,
                    &existing,
                    &app.taste_profile,
                    &app.config.liked_tracks,
                    seed_ref.as_ref(),
                    app.config.allow_explicit,
                    15,
                );
                let added = picks.len();
                app.queue.extend(picks);
                if should_advance {
                    if app.queue_index.is_some_and(|ix| ix + 1 < app.queue.len()) {
                        app.play_next(cx);
                    } else {
                        app.audio.set_loading(false);
                    }
                } else if added > 0 && !app.audio_snapshot.is_loading {
                    app.prefetch_next_track(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn prefetch_next_track(&self, cx: &mut Context<Self>) {
        if !self.config.prefetch_next_track {
            return;
        }
        let Some(ix) = self.queue_index else {
            return;
        };
        if let Some(next_track) = self.queue.get(ix + 1) {
            let resolver = self.resolver.clone();
            let vid = next_track.video_id.clone();
            let quality = self.config.audio_quality;
            cx.background_executor()
                .spawn(async move {
                    let _ = resolver.prefetch(&vid, quality).await;
                })
                .detach();
        }
    }

    pub fn toggle_play_pause(&mut self, cx: &mut Context<Self>) {
        if self.current_track().is_none() {
            if !self.queue.is_empty() {
                self.queue_index = Some(0);
                self.start_active_track(false, cx);
            }
            return;
        }
        let playing = self.audio.toggle_play_pause();
        if let Some(smtc) = &self.smtc {
            smtc.set_playback(playing, self.audio_snapshot.position_secs);
        }
        cx.notify();
    }

    pub fn play_next(&mut self, cx: &mut Context<Self>) {
        if self.queue.is_empty() {
            return;
        }
        if !self.active_listen_recorded
            && self.active_listen_secs < 5.0
            && let Some(cur_tr) = self.current_track().cloned()
        {
            self.taste_profile.record_engagement(&cur_tr, -0.8);
            self.taste_profile.save();
        }
        let cur = self.queue_index.unwrap_or(0);
        let next = if self.shuffle && self.queue.len() > 1 {
            let mut candidate = (cur + 3) % self.queue.len();
            if candidate == cur {
                candidate = (cur + 1) % self.queue.len();
            }
            candidate
        } else if cur + 1 < self.queue.len() {
            let n = cur + 1;
            if n + 3 >= self.queue.len() && self.config.autoplay_radio {
                self.fetch_queue_recommendations_inner(true, cx);
            }
            n
        } else if self.repeat == RepeatMode::All {
            0
        } else {
            self.pending_next_after_recommend = true;
            self.audio.set_loading(true);
            self.fetch_queue_recommendations_inner(true, cx);
            cx.notify();
            return;
        };
        self.queue_index = Some(next);
        self.start_active_track(false, cx);
    }

    pub fn play_previous(&mut self, cx: &mut Context<Self>) {
        if self.audio_snapshot.position_secs > 3.5 {
            self.audio.seek(0.0);
            self.audio_snapshot.position_secs = 0.0;
            self.reset_lyric_scroll_sync();
            cx.notify();
            return;
        }
        let Some(cur) = self.queue_index else {
            return;
        };
        if cur > 0 {
            self.queue_index = Some(cur - 1);
            self.start_active_track(false, cx);
        } else if self.repeat == RepeatMode::All && !self.queue.is_empty() {
            self.queue_index = Some(self.queue.len() - 1);
            self.start_active_track(false, cx);
        }
    }

    fn on_track_finished(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if self.repeat == RepeatMode::One {
            self.start_active_track(false, cx);
            return;
        }
        let Some(cur) = self.queue_index else {
            return;
        };
        if cur + 1 < self.queue.len() || self.repeat == RepeatMode::All {
            self.play_next(cx);
        } else if self.config.autoplay_radio {
            self.pending_next_after_recommend = true;
            self.audio.set_loading(true);
            self.fetch_queue_recommendations_inner(true, cx);
            cx.notify();
        }
    }

    pub fn toggle_mute(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.muted {
            self.muted = false;
            let vol = self.pre_mute_volume.max(0.25);
            self.config.volume = vol;
            self.audio.set_volume(vol);
            self.volume_slider.update(cx, |s, cx| s.set_value(vol * 100.0, window, cx));
        } else {
            self.pre_mute_volume = self.config.volume;
            self.muted = true;
            self.audio.set_volume(0.0);
            self.volume_slider.update(cx, |s, cx| s.set_value(0.0, window, cx));
        }
        cx.notify();
    }

    pub fn enqueue_next(&mut self, track: TrackItem, window: &mut Window, cx: &mut Context<Self>) {
        if self.current_track().is_some_and(|c| c.video_id == track.video_id) {
            return;
        }
        let vid = track.video_id.clone();
        let title = track.title.clone();
        if let Some(ix) = self.queue_index {
            self.queue.insert((ix + 1).min(self.queue.len()), track);
        } else {
            self.queue.push(track);
        }
        self.manually_queued_ids.insert(vid);
        self.toast(NotificationType::Info, format!("Playing next: {title}"), window, cx);
        cx.notify();
    }

    pub fn toggle_queue_track(&mut self, track: TrackItem, window: &mut Window, cx: &mut Context<Self>) {
        if self.current_track().is_some_and(|c| c.video_id == track.video_id) {
            return;
        }
        if self.manually_queued_ids.contains(&track.video_id) {
            let vid = track.video_id.clone();
            let cur_id = self.current_track().map(|c| c.video_id.clone());
            let mut removed = 0usize;
            let cur_ix = self.queue_index;
            self.queue.retain(|t| {
                if t.video_id == vid && cur_id.as_deref() != Some(t.video_id.as_str()) {
                    removed += 1;
                    false
                } else {
                    true
                }
            });
            if let Some(cid) = cur_id {
                self.queue_index = self.queue.iter().position(|t| t.video_id == cid).or(cur_ix);
            }
            self.manually_queued_ids.remove(&vid);
            if removed > 0 {
                self.toast(NotificationType::Info, format!("Removed from Queue: {}", track.title), window, cx);
            }
            cx.notify();
        } else {
            self.enqueue_next(track, window, cx);
        }
    }

    pub fn enqueue_end(&mut self, track: TrackItem, window: &mut Window, cx: &mut Context<Self>) {
        if self.current_track().is_some_and(|c| c.video_id == track.video_id) {
            return;
        }
        let vid = track.video_id.clone();
        let title = track.title.clone();
        self.queue.push(track);
        self.manually_queued_ids.insert(vid);
        if self.queue_index.is_none() {
            self.queue_index = Some(0);
            self.start_active_track(false, cx);
        }
        self.toast(NotificationType::Info, format!("Added to queue: {title}"), window, cx);
        cx.notify();
    }

    pub fn retry_lyrics(&mut self, cx: &mut Context<Self>) {
        let Some(track) = self.current_track().cloned() else {
            return;
        };
        let token = self.audio.current_token();
        self.lyrics_loading = true;
        self.lyrics = LyricsData::default();
        cx.notify();
        self.fetch_lyrics_for_track(track, token, cx);
    }

    fn fetch_lyrics_for_track(&mut self, track: TrackItem, token: u64, cx: &mut Context<Self>) {
        let sidecar = self.sidecar.clone();
        let vid_for_lyrics = track.video_id.clone();
        let title_hint = track.title.clone();
        let artist_hint = track.artist_line();
        let dur_hint = track.duration_seconds;

        cx.spawn(async move |this, cx| {
            let mut data_opt: Option<LyricsData> = None;
            for attempt in 0..3u32 {
                let still_active = this
                    .read_with(cx, |app, _| app.audio.current_token() == token)
                    .unwrap_or(false);
                if !still_active {
                    return;
                }
                if let Ok(data) = sidecar
                    .call::<LyricsData>("get_lyrics", json!({ "video_id": vid_for_lyrics }))
                    .await
                    && !data.lines.is_empty()
                {
                    data_opt = Some(data);
                    break;
                }
                if attempt < 2 {
                    cx.background_executor()
                        .timer(Duration::from_millis(1200 * (attempt as u64 + 1)))
                        .await;
                }
            }

            if data_opt.as_ref().is_none_or(|d| d.lines.is_empty()) {
                let still_active = this
                    .read_with(cx, |app, _| app.audio.current_token() == token)
                    .unwrap_or(false);
                if !still_active {
                    return;
                }
                if let Some(lrc) = smol::unblock(move || {
                    fetch_lrclib_lyrics(&title_hint, &artist_hint, dur_hint)
                })
                .await
                {
                    data_opt = Some(lrc);
                }
            }

            let _ = this.update(cx, |app, cx| {
                if app.audio.current_token() != token {
                    return;
                }
                app.lyrics_loading = false;
                if let Some(data) = data_opt {
                    app.lyrics = data;
                    app.reset_lyric_scroll_sync();
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeModePref, window: &mut Window, cx: &mut Context<Self>) {
        self.config.theme_mode = mode;
        let is_dark = mode.is_dark(system_is_dark(cx));
        self.config.dark_mode = is_dark;
        self.config.save();
        sync_gpui_theme(is_dark, self.active_accent, self.config.backdrop, Some(window), cx);
        cx.notify();
    }

    pub fn set_eq_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.config.eq_enabled = enabled;
        self.audio
            .set_eq(enabled, self.config.eq_bands_db, self.config.bass_boost);
        self.config.save();
        cx.notify();
    }

    pub fn apply_eq_preset(&mut self, preset_name: &str, cx: &mut Context<Self>) {
        if let Some(p) = EQ_PRESETS.iter().find(|p| p.name == preset_name) {
            self.config.eq_enabled = true;
            self.config.eq_preset = p.name.to_string();
            self.config.eq_bands_db = p.bands_db;
            self.config.bass_boost = p.bass_boost;
            self.audio
                .set_eq(true, self.config.eq_bands_db, self.config.bass_boost);
            self.config.save();
            cx.notify();
        }
    }

    pub fn set_eq_band(&mut self, band_ix: usize, gain_db: f32, cx: &mut Context<Self>) {
        if band_ix < 5 {
            self.config.eq_enabled = true;
            self.config.eq_preset = "Custom".to_string();
            self.config.eq_bands_db[band_ix] = gain_db.clamp(-12.0, 12.0);
            self.audio
                .set_eq(true, self.config.eq_bands_db, self.config.bass_boost);
            self.config.save();
            cx.notify();
        }
    }

    pub fn set_bass_boost(&mut self, boost: f32, cx: &mut Context<Self>) {
        self.config.eq_enabled = true;
        self.config.eq_preset = "Custom".to_string();
        self.config.bass_boost = boost.clamp(0.0, 1.0);
        self.audio
            .set_eq(true, self.config.eq_bands_db, self.config.bass_boost);
        self.config.save();
        cx.notify();
    }

    pub fn set_sleep_timer(&mut self, mins: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        match mins {
            Some(m) if m > 0 => {
                self.sleep_timer_end =
                    Some(std::time::Instant::now() + Duration::from_secs(m as u64 * 60));
                self.sleep_timer_total_mins = Some(m);
                self.toast(
                    NotificationType::Success,
                    format!("Sleep timer set for {m} min"),
                    window,
                    cx,
                );
            }
            _ => {
                self.sleep_timer_end = None;
                self.sleep_timer_total_mins = None;
                self.toast(NotificationType::Info, "Sleep timer turned off", window, cx);
            }
        }
        cx.notify();
    }

    pub fn sleep_remaining_secs(&self) -> Option<u64> {
        self.sleep_timer_end.map(|end| {
            end.saturating_duration_since(std::time::Instant::now())
                .as_secs()
        })
    }

    pub fn open_artist_ref(&mut self, artist: ArtistRef, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = artist.id.as_ref().filter(|s| !s.trim().is_empty()) {
            self.navigate(Route::Artist(id.clone()), window, cx);
            return;
        }
        let clean_name = strip_play_stats_text(&artist.name);
        if clean_name.is_empty() || clean_name == "Unknown Artist" {
            return;
        }
        self.search_input
            .update(cx, |s, cx| s.set_value(clean_name.clone(), window, cx));
        self.search_filter = SearchFilter::Artists;
        self.navigate(Route::Search, window, cx);
        self.run_search(clean_name, cx);
    }

    pub fn open_details_modal(&mut self, cx: &mut Context<Self>) {
        self.details_modal_open = true;
        let Some(track) = self.current_track().cloned() else {
            self.details_selected_artist = None;
            self.details_artist_info = None;
            self.details_artist_loading = false;
            cx.notify();
            return;
        };
        if let Some(first) = track.artists.first().cloned() {
            self.select_details_artist(first, cx);
        } else {
            self.details_selected_artist = None;
            self.details_artist_info = None;
            self.details_artist_loading = false;
            cx.notify();
        }
    }

    pub fn select_details_artist(&mut self, artist: ArtistRef, cx: &mut Context<Self>) {
        self.details_selected_artist = Some(artist.clone());
        let aid = artist.id.clone().filter(|id| !id.trim().is_empty());
        let target_name = strip_play_stats_text(&artist.name);
        if let Some(aid) = aid {
            if self
                .details_artist_info
                .as_ref()
                .is_some_and(|a| a.channel_id == aid)
            {
                self.details_artist_loading = false;
                cx.notify();
                return;
            }
            self.details_artist_info = None;
            self.details_artist_loading = true;
            let sidecar = self.sidecar.clone();
            cx.spawn(async move |this, cx| {
                let res = sidecar
                    .call::<ArtistDetailData>("get_artist", json!({ "channel_id": aid }))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    let still_selected = app
                        .details_selected_artist
                        .as_ref()
                        .and_then(|s| s.id.as_deref())
                        == Some(aid.as_str());
                    if !still_selected {
                        return;
                    }
                    app.details_artist_loading = false;
                    if let Ok(info) = res {
                        app.details_artist_info = Some(info);
                    }
                    cx.notify();
                });
            })
            .detach();
        } else if !target_name.is_empty() && target_name != "Unknown Artist" {
            self.details_artist_info = None;
            self.details_artist_loading = true;
            let sidecar = self.sidecar.clone();
            let req_name = artist.name.clone();
            cx.spawn(async move |this, cx| {
                let search_res = sidecar
                    .call::<SearchResponseData>(
                        "search",
                        json!({ "query": target_name, "filter": "artists" }),
                    )
                    .await;
                let resolved_id = search_res
                    .ok()
                    .and_then(|sr| pick_best_artist_browse_id(&target_name, &sr.artists));
                let res = if let Some(cid) = resolved_id {
                    sidecar
                        .call::<ArtistDetailData>("get_artist", json!({ "channel_id": cid }))
                        .await
                        .ok()
                } else {
                    None
                };
                let _ = this.update(cx, |app, cx| {
                    let still_selected = app
                        .details_selected_artist
                        .as_ref()
                        .is_some_and(|s| {
                            s.id.as_deref().unwrap_or("").trim().is_empty()
                                && s.name.eq_ignore_ascii_case(&req_name)
                        });
                    if !still_selected {
                        return;
                    }
                    app.details_artist_loading = false;
                    app.details_artist_info = res;
                    cx.notify();
                });
            })
            .detach();
        } else {
            self.details_artist_info = None;
            self.details_artist_loading = false;
        }
        cx.notify();
    }

    pub fn set_allow_explicit(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.config.allow_explicit = enabled;
        self.config.save();
        if !enabled {
            if let Some(sr) = self.search_results.as_mut() {
                filter_search_explicit(sr);
            }
            if let Some(lr) = self.live_search_results.as_mut() {
                filter_search_explicit(lr);
            }
        } else {
            let q = self.search_input.read_with(cx, |inp, _| inp.text().to_string());
            if !q.trim().is_empty() && self.route == Route::Search {
                self.run_search(q, cx);
            }
        }
        cx.notify();
    }

    pub fn downloads_mb(&self) -> f32 {
        self.downloads.total_size_bytes() as f32 / (1024.0 * 1024.0)
    }

    pub fn toggle_download_track(
        &mut self,
        track: TrackItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.downloads.is_downloaded(&track.video_id) {
            self.downloads.remove_download(&track.video_id);
            self.toast(NotificationType::Info, "Removed from Downloads", window, cx);
            cx.notify();
            return;
        }
        if self.downloads.is_downloading(&track.video_id) {
            return;
        }
        self.toast(
            NotificationType::Info,
            format!("Downloading \"{}\"...", track.title),
            window,
            cx,
        );
        let downloads = self.downloads.clone();
        let resolver = self.resolver.clone();
        let quality = self.config.audio_quality;
        let audio = self.audio.clone();
        let title = track.title.clone();
        cx.spawn_in(window, async move |this, cx| {
            let res: anyhow::Result<()> = async {
                if let Some(cached) = audio.find_cached_file(&track.video_id) {
                    let dl = downloads.clone();
                    let tr = track.clone();
                    smol::unblock(move || dl.copy_from_local_file(&tr, &cached)).await?;
                    return Ok(());
                }
                let stream = resolver.resolve(&track.video_id, quality).await?;
                if let Some(local) = stream.local_path.as_deref() {
                    let p = std::path::PathBuf::from(local);
                    if p.exists() {
                        let dl = downloads.clone();
                        let tr = track.clone();
                        smol::unblock(move || dl.copy_from_local_file(&tr, &p)).await?;
                        return Ok(());
                    }
                }
                let dl = downloads.clone();
                let tr = track.clone();
                smol::unblock(move || {
                    dl.download_track(&tr, &stream.url, &stream.http_headers, stream.filesize, None)
                })
                .await?;
                Ok(())
            }
            .await;
            let _ = this.update_in(cx, |app, window, cx| {
                match res {
                    Ok(()) => {
                        show_system_notification("Downloaded", &title);
                        app.toast(
                            NotificationType::Success,
                            format!("Downloaded \"{title}\""),
                            window,
                            cx,
                        );
                    }
                    Err(_) => {
                        show_system_notification("Download failed", &title);
                        app.toast(NotificationType::Error, "Download failed", window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn download_album(
        &mut self,
        album_title: String,
        tracks: Vec<TrackItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if tracks.is_empty() {
            return;
        }
        let total = tracks.len();
        self.toast(
            NotificationType::Info,
            format!("Downloading \"{album_title}\" ({total} songs)..."),
            window,
            cx,
        );
        show_system_notification(
            &format!("Downloading {album_title}"),
            &format!("0/{total} songs"),
        );
        let downloads = self.downloads.clone();
        let resolver = self.resolver.clone();
        let audio = self.audio.clone();
        let quality = self.config.audio_quality;
        cx.spawn_in(window, async move |this, cx| {
            let mut ok_count = 0usize;
            let mut fail_count = 0usize;
            for (idx, tr) in tracks.into_iter().enumerate() {
                if downloads.is_downloaded(&tr.video_id) {
                    ok_count += 1;
                    continue;
                }
                let res: anyhow::Result<()> = async {
                    if let Some(cached) = audio.find_cached_file(&tr.video_id) {
                        let dl = downloads.clone();
                        let t = tr.clone();
                        smol::unblock(move || dl.copy_from_local_file(&t, &cached)).await?;
                        return Ok(());
                    }
                    let stream = resolver.resolve(&tr.video_id, quality).await?;
                    if let Some(local) = stream.local_path.as_deref() {
                        let p = std::path::PathBuf::from(local);
                        if p.exists() {
                            let dl = downloads.clone();
                            let t = tr.clone();
                            smol::unblock(move || dl.copy_from_local_file(&t, &p)).await?;
                            return Ok(());
                        }
                    }
                    let dl = downloads.clone();
                    let t = tr.clone();
                    smol::unblock(move || {
                        dl.download_track(&t, &stream.url, &stream.http_headers, stream.filesize, None)
                    })
                    .await?;
                    Ok(())
                }
                .await;
                if res.is_ok() {
                    ok_count += 1;
                } else {
                    fail_count += 1;
                }
                if idx + 1 == total || (idx + 1) % 2 == 0 {
                    show_system_notification(
                        &format!("Downloading {album_title}"),
                        &format!("{}/{total} songs", idx + 1),
                    );
                }
            }
            let _ = this.update_in(cx, |app, window, cx| {
                if fail_count == 0 {
                    let msg = format!("Downloaded \"{album_title}\" ({ok_count} songs)");
                    show_system_notification("Album downloaded", &msg);
                    app.toast(NotificationType::Success, msg, window, cx);
                } else {
                    let msg = format!("\"{album_title}\": {ok_count} saved, {fail_count} failed");
                    show_system_notification("Album download partial", &msg);
                    app.toast(NotificationType::Warning, msg, window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_auto_update(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.config.auto_update = enabled;
        self.config.save();
        if enabled && updater::is_release_build() {
            if let DesktopUpdateState::Available(info) = self.update_state.clone() {
                self.download_update(info, window, cx);
            }
        }
        cx.notify();
    }

    fn check_updates_on_startup(&mut self, cx: &mut Context<Self>) {
        if !updater::is_release_build() {
            return;
        }
        self.update_state = DesktopUpdateState::Checking;
        cx.spawn(async move |this, cx| {
            let found = smol::unblock(updater::fetch_latest_release).await;
            let _ = this.update(cx, |app, cx| {
                let Some(info) = found else {
                    app.update_state = DesktopUpdateState::Idle;
                    cx.notify();
                    return;
                };
                let existing = updater::updates_dir().join(&info.asset_name);
                if existing.is_file() {
                    app.update_state = DesktopUpdateState::ReadyToInstall {
                        info: info.clone(),
                        installer_path: existing,
                    };
                    app.update_prompt_open = true;
                    show_system_notification(
                        &format!("Resona v{} ready", info.version),
                        "Open Resona to install and restart.",
                    );
                    cx.notify();
                    return;
                }
                if app.config.auto_update {
                    app.update_state = DesktopUpdateState::Downloading {
                        info: info.clone(),
                        percent: 0,
                        downloaded_bytes: 0,
                        total_bytes: 0,
                    };
                    let info_bg = info.clone();
                    cx.spawn(async move |this2, cx2| {
                        let res = smol::unblock(move || {
                            updater::download_update(&info_bg, &|pct, done, tot| {
                                if pct == 25 || pct == 50 || pct == 75 || pct == 100 {
                                    let _ = (done, tot);
                                }
                            })
                        })
                        .await;
                        let _ = this2.update(cx2, |app2, cx2| {
                            match res {
                                Ok(path) => {
                                    app2.update_state = DesktopUpdateState::ReadyToInstall {
                                        info: info.clone(),
                                        installer_path: path.clone(),
                                    };
                                    if app2.audio_snapshot.is_playing {
                                        app2.update_prompt_open = true;
                                        show_system_notification(
                                            &format!("Resona v{} ready", info.version),
                                            "Install & restart when ready.",
                                        );
                                    } else {
                                        let _ = updater::launch_installer_and_exit(&path);
                                    }
                                }
                                Err(e) => {
                                    app2.update_state = DesktopUpdateState::Error(e.to_string());
                                }
                            }
                            cx2.notify();
                        });
                    })
                    .detach();
                } else {
                    show_system_notification(
                        &format!("Update available: v{}", info.version),
                        "Open Settings to download and install.",
                    );
                    app.update_state = DesktopUpdateState::Available(info);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn check_updates_manual(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !updater::is_release_build() {
            self.toast(
                NotificationType::Info,
                "Auto-update runs on release builds only",
                window,
                cx,
            );
            return;
        }
        self.update_state = DesktopUpdateState::Checking;
        cx.spawn_in(window, async move |this, cx| {
            let found = smol::unblock(updater::fetch_latest_release).await;
            let _ = this.update_in(cx, |app, window, cx| {
                match found {
                    Some(info) => {
                        app.update_state = DesktopUpdateState::Available(info.clone());
                        if app.config.auto_update {
                            app.download_update(info, window, cx);
                        }
                    }
                    None => {
                        app.update_state = DesktopUpdateState::Idle;
                        app.toast(NotificationType::Success, "You're up to date", window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn download_update(
        &mut self,
        info: DesktopReleaseInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_state = DesktopUpdateState::Downloading {
            info: info.clone(),
            percent: 0,
            downloaded_bytes: 0,
            total_bytes: 0,
        };
        show_system_notification(
            &format!("Downloading Resona v{}", info.version),
            "Starting download...",
        );
        self.toast(
            NotificationType::Info,
            format!("Downloading v{}...", info.version),
            window,
            cx,
        );
        let info_bg = info.clone();
        cx.spawn_in(window, async move |this, cx| {
            let res = smol::unblock(move || {
                updater::download_update(&info_bg, &|_pct, _done, _tot| {})
            })
            .await;
            let _ = this.update_in(cx, |app, window, cx| {
                match res {
                    Ok(path) => {
                        app.update_state = DesktopUpdateState::ReadyToInstall {
                            info: info.clone(),
                            installer_path: path.clone(),
                        };
                        show_system_notification(
                            &format!("Resona v{} ready", info.version),
                            "Download complete. Ready to install.",
                        );
                        if app.config.auto_update && !app.audio_snapshot.is_playing {
                            let _ = updater::launch_installer_and_exit(&path);
                        } else {
                            app.update_prompt_open = true;
                        }
                    }
                    Err(e) => {
                        app.update_state = DesktopUpdateState::Error(e.to_string());
                        show_system_notification("Update download failed", &e.to_string());
                        app.toast(NotificationType::Error, "Update download failed", window, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn install_ready_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let DesktopUpdateState::ReadyToInstall { installer_path, .. } = &self.update_state {
            self.update_prompt_open = false;
            if let Err(e) = updater::launch_installer_and_exit(installer_path) {
                self.toast(NotificationType::Error, e.to_string(), window, cx);
            }
            cx.notify();
        }
    }

    pub fn dismiss_update_prompt(&mut self, cx: &mut Context<Self>) {
        self.update_prompt_open = false;
        cx.notify();
    }

    pub fn clear_downloads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.downloads.clear_all();
        self.toast(NotificationType::Success, "Downloads cleared", window, cx);
        cx.notify();
    }

    pub fn export_backup_interactive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dir = dirs::download_dir()
            .or_else(dirs::document_dir)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let cfg = self.config.clone();
        let taste = self.taste_profile.clone();
        let rx = cx.prompt_for_new_path(&dir, Some("resona-backup.json"));
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let write_res =
                    smol::unblock(move || crate::models::export_unified_backup_to(&path, &cfg, &taste))
                        .await;
                let _ = this.update_in(cx, |app, window, cx| match write_res {
                    Ok(()) => app.toast(
                        NotificationType::Success,
                        "Cross-platform backup exported",
                        window,
                        cx,
                    ),
                    Err(e) => app.toast(
                        NotificationType::Error,
                        format!("Export failed: {e}"),
                        window,
                        cx,
                    ),
                });
            }
        })
        .detach();
    }

    pub fn import_backup_interactive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current_cfg = self.config.clone();
        let current_taste = self.taste_profile.clone();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select Resona Backup (.json)".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let load_res = smol::unblock(move || {
                    crate::models::import_unified_backup_from(&path, &current_cfg, &current_taste)
                })
                .await;
                let _ = this.update_in(cx, |app, window, cx| match load_res {
                    Ok((mut imported, imported_taste)) => {
                        let is_dark = imported.theme_mode.is_dark(system_is_dark(cx));
                        imported.dark_mode = is_dark;
                        app.config = imported;
                        app.config.save();
                        app.taste_profile = imported_taste;
                        app.taste_profile.save();
                        app.audio.set_eq(
                            app.config.eq_enabled,
                            app.config.eq_bands_db,
                            app.config.bass_boost,
                        );
                        app.audio.set_volume(if app.muted { 0.0 } else { app.config.volume });
                        app.volume_slider.update(cx, |s, cx| {
                            s.set_value((app.config.volume * 100.0).round(), window, cx)
                        });
                        sync_gpui_theme(
                            is_dark,
                            app.active_accent,
                            app.config.backdrop,
                            Some(window),
                            cx,
                        );
                        app.toast(
                            NotificationType::Success,
                            "Backup restored successfully",
                            window,
                            cx,
                        );
                        cx.notify();
                    }
                    Err(e) => app.toast(
                        NotificationType::Error,
                        format!("Import failed: {e}"),
                        window,
                        cx,
                    ),
                });
            }
        })
        .detach();
    }

    pub fn adjust_volume_delta(&mut self, delta: f32, window: &mut Window, cx: &mut Context<Self>) {
        let base = if self.muted { 0.0 } else { self.config.volume };
        let vol = (base + delta).clamp(0.0, 1.0);
        self.config.volume = vol;
        self.muted = vol <= 0.001;
        if !self.muted {
            self.pre_mute_volume = vol;
        }
        self.audio.set_volume(vol);
        self.config.save();
        self.volume_slider
            .update(cx, |s, cx| s.set_value((vol * 100.0).round(), window, cx));
        cx.notify();
    }

    pub fn is_track_liked(&self, video_id: &str) -> bool {
        if video_id.is_empty() {
            return false;
        }
        self.config
            .liked_tracks
            .iter()
            .any(|t| t.video_id == video_id)
            || self
                .queue
                .iter()
                .any(|t| t.video_id == video_id && t.like_status.as_deref() == Some("LIKE"))
    }

    /// Starts an Artist Shuffle mix or Artist Radio stream with automatic fallback to Top Songs.
    pub fn start_artist_mix(
        &mut self,
        shuffle: bool,
        radio: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(artist) = self.artist_detail.clone() else {
            return;
        };
        self.shuffle = shuffle;
        self.audio.set_loading(true);
        self.playback_error = None;
        cx.notify();

        let sidecar = self.sidecar.clone();
        let pid = if shuffle {
            artist.shuffle_id.clone().or_else(|| artist.radio_id.clone())
        } else {
            artist.radio_id.clone().or_else(|| artist.shuffle_id.clone())
        };
        let seed_vid = artist.top_songs.first().map(|t| t.video_id.clone());
        let fallback_tracks = artist.top_songs.clone();
        let artist_name = artist.name.clone();
        let win = window.window_handle();

        cx.spawn(async move |this, cx| {
            let params = if let Some(p) = pid {
                json!({ "playlist_id": p, "radio": radio, "shuffle": shuffle, "limit": 30 })
            } else if let Some(vid) = &seed_vid {
                json!({ "video_id": vid, "radio": true, "shuffle": shuffle, "limit": 30 })
            } else {
                json!({})
            };

            let watch_res = if params.as_object().is_some_and(|m| !m.is_empty()) {
                sidecar
                    .call::<WatchPlaylistData>("get_watch_playlist", params)
                    .await
            } else {
                Err(anyhow::anyhow!("No artist mix endpoint available"))
            };

            let _ = this.update(cx, |app, cx| match watch_res {
                Ok(watch) if !watch.tracks.is_empty() => {
                    if let Some(first) = watch.tracks.first().cloned() {
                        app.play_track(first, Some(watch.tracks), false, cx);
                    }
                }
                _ if !fallback_tracks.is_empty() => {
                    let mut list = fallback_tracks;
                    if shuffle {
                        rotate_for_shuffle(&mut list);
                    }
                    if let Some(first) = list.first().cloned() {
                        app.play_track(first, Some(list), true, cx);
                    }
                }
                _ => {
                    app.audio.set_loading(false);
                    let _ = win.update(cx, |_, window, cx| {
                        app.toast(
                            NotificationType::Warning,
                            format!("Could not start {artist_name} mix right now"),
                            window,
                            cx,
                        );
                    });
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn reset_lyric_scroll_sync(&mut self) {
        self.cinema_synced_key = None;
        self.drawer_synced_key = None;
        self.cinema_auto_gliding = false;
        self.drawer_auto_gliding = false;
        self.cinema_last_y = None;
        self.drawer_last_y = None;
    }

    pub fn sync_library_from_track(&mut self, track: &TrackItem) {
        sync_library_collections_from_track(
            &mut self.config.saved_albums,
            &mut self.config.followed_artists,
            track,
        );
    }

    pub fn record_recently_played(&mut self, track: TrackItem) {
        if push_recently_played_track(&mut self.config.recently_played, track.clone()) {
            self.sync_library_from_track(&track);
            self.config.save();
        }
    }

    pub fn clear_recently_played(&mut self, cx: &mut Context<Self>) {
        self.config.recently_played.clear();
        self.config.save();
        cx.notify();
    }

    pub fn synced_songs(&self) -> Vec<TrackItem> {
        merge_synced_songs(&self.config.liked_tracks, &self.config.recently_played)
    }

    pub fn create_local_playlist(
        &mut self,
        title: String,
        description: String,
        tracks: Vec<TrackItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        let clean_title = title.trim();
        let final_title = if clean_title.is_empty() {
            "Untitled Playlist".to_string()
        } else {
            clean_title.to_string()
        };
        let clean_desc = description.trim();
        let desc_opt = (!clean_desc.is_empty()).then(|| clean_desc.to_string());
        self.local_playlist_seq = self.local_playlist_seq.wrapping_add(1);
        let ts = unix_secs_now();
        let mut id = format!("local_pl_{ts}_{}", self.local_playlist_seq);
        while self.config.local_playlists.iter().any(|p| p.id == id) {
            self.local_playlist_seq = self.local_playlist_seq.wrapping_add(1);
            id = format!("local_pl_{ts}_{}", self.local_playlist_seq);
        }
        let thumb = tracks.first().and_then(|t| t.thumbnail_url.clone());
        self.config.local_playlists.insert(
            0,
            LocalPlaylist {
                id: id.clone(),
                title: final_title,
                description: desc_opt,
                tracks,
                thumbnail_url: thumb,
                updated_at: ts,
            },
        );
        self.config.save();
        self.toast(NotificationType::Success, "Playlist created", window, cx);
        cx.notify();
        id
    }

    pub fn edit_local_playlist(
        &mut self,
        playlist_id: &str,
        title: String,
        description: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clean_title = title.trim();
        if clean_title.is_empty() {
            self.toast(NotificationType::Warning, "Playlist title cannot be empty", window, cx);
            return;
        }
        let clean_desc = description.trim();
        let desc_opt = (!clean_desc.is_empty()).then(|| clean_desc.to_string());
        let mut updated_detail = None;
        if let Some(lp) = self
            .config
            .local_playlists
            .iter_mut()
            .find(|p| p.id == playlist_id)
        {
            lp.title = clean_title.to_string();
            lp.description = desc_opt;
            lp.updated_at = unix_secs_now();
            updated_detail = Some(lp.to_detail());
        }
        if let Some(detail) = updated_detail {
            if self.playlist_detail.as_ref().is_some_and(|p| p.id == playlist_id) {
                self.playlist_detail = Some(detail);
            }
            self.config.save();
            self.toast(NotificationType::Success, "Playlist updated", window, cx);
            cx.notify();
        }
    }

    pub fn delete_local_playlist(
        &mut self,
        playlist_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.config.local_playlists.len();
        self.config.local_playlists.retain(|p| p.id != playlist_id);
        if self.config.local_playlists.len() != before {
            self.config.save();
            if self.playlist_detail.as_ref().is_some_and(|p| p.id == playlist_id) {
                self.playlist_detail = None;
            }
            self.toast(NotificationType::Warning, "Playlist deleted", window, cx);
            cx.notify();
        }
    }

    pub fn is_playlist_saved(&self, catalog_id: &str) -> bool {
        if catalog_id.is_empty() {
            return false;
        }
        let saved_id = format!("saved_{catalog_id}");
        self.config
            .local_playlists
            .iter()
            .any(|p| p.id == catalog_id || p.id == saved_id)
    }

    pub fn save_catalog_playlist_locally(
        &mut self,
        pl: &PlaylistDetailData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if pl.id.is_empty() {
            return;
        }
        let saved_id = format!("saved_{}", pl.id);
        if self.is_playlist_saved(&pl.id) {
            self.config
                .local_playlists
                .retain(|p| p.id != pl.id && p.id != saved_id);
            self.config.save();
            self.toast(
                NotificationType::Info,
                "Removed playlist from Library",
                window,
                cx,
            );
        } else {
            let thumb = pl
                .thumbnail_url
                .clone()
                .or_else(|| pl.tracks.first().and_then(|t| t.thumbnail_url.clone()));
            self.config.local_playlists.insert(
                0,
                LocalPlaylist {
                    id: saved_id,
                    title: pl.title.clone(),
                    description: pl.description.clone(),
                    tracks: pl.tracks.clone(),
                    thumbnail_url: thumb,
                    updated_at: unix_secs_now(),
                },
            );
            self.config.save();
            self.toast(
                NotificationType::Success,
                "Saved playlist to Library",
                window,
                cx,
            );
        }
        cx.notify();
    }

    pub fn is_album_saved(&self, album_id: &str) -> bool {
        !album_id.is_empty()
            && self
                .config
                .saved_albums
                .iter()
                .any(|a| a.id == album_id || a.browse_id.as_deref() == Some(album_id))
    }

    pub fn toggle_save_album(
        &mut self,
        album: &AlbumDetailData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if album.browse_id.is_empty() {
            return;
        }
        if self.is_album_saved(&album.browse_id) {
            self.config
                .saved_albums
                .retain(|a| a.id != album.browse_id && a.browse_id.as_deref() != Some(&album.browse_id));
            self.config.save();
            self.toast(NotificationType::Info, "Removed album from Library", window, cx);
        } else {
            let artist_line = album
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let subtitle = if !artist_line.is_empty() {
                artist_line
            } else {
                album.album_type.clone().unwrap_or_else(|| "Album".to_string())
            };
            self.config.saved_albums.insert(
                0,
                MediaCardItem {
                    kind: "album".to_string(),
                    id: album.browse_id.clone(),
                    title: album.title.clone(),
                    subtitle,
                    thumbnail_url: album.thumbnail_url.clone(),
                    browse_id: Some(album.browse_id.clone()),
                    playlist_id: album.audio_playlist_id.clone(),
                    ..Default::default()
                },
            );
            self.config.save();
            self.toast(NotificationType::Success, "Saved album to Library", window, cx);
        }
        cx.notify();
    }

    pub fn is_artist_followed(&self, channel_id: &str) -> bool {
        !channel_id.is_empty()
            && self
                .config
                .followed_artists
                .iter()
                .any(|a| a.id == channel_id || a.browse_id.as_deref() == Some(channel_id))
    }

    pub fn toggle_follow_artist(
        &mut self,
        artist: &ArtistDetailData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if artist.channel_id.is_empty() {
            return;
        }
        if self.is_artist_followed(&artist.channel_id) {
            self.config.followed_artists.retain(|a| {
                a.id != artist.channel_id && a.browse_id.as_deref() != Some(&artist.channel_id)
            });
            self.config.save();
            self.toast(NotificationType::Info, "Unfollowed artist", window, cx);
        } else {
            let subtitle = artist
                .subscribers
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Artist".to_string());
            self.config.followed_artists.insert(
                0,
                MediaCardItem {
                    kind: "artist".to_string(),
                    id: artist.channel_id.clone(),
                    title: artist.name.clone(),
                    subtitle,
                    thumbnail_url: artist.thumbnail_url.clone(),
                    browse_id: Some(artist.channel_id.clone()),
                    ..Default::default()
                },
            );
            self.config.save();
            self.toast(NotificationType::Success, "Following artist", window, cx);
        }
        cx.notify();
    }

    pub fn is_podcast_saved(&self, podcast_id: &str) -> bool {
        !podcast_id.is_empty()
            && self
                .config
                .saved_podcasts
                .iter()
                .any(|p| p.id == podcast_id || p.browse_id.as_deref() == Some(podcast_id))
    }

    fn podcast_card_from_detail(podcast: &PodcastDetailData) -> MediaCardItem {
        let subtitle = podcast
            .author
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Podcast".to_string());
        MediaCardItem {
            kind: "podcast".to_string(),
            id: podcast.id.clone(),
            title: podcast.title.clone(),
            subtitle,
            thumbnail_url: podcast.thumbnail_url.clone(),
            browse_id: Some(podcast.id.clone()),
            ..Default::default()
        }
    }

    pub fn sync_podcast_card(&mut self, podcast: &PodcastDetailData, cx: &mut Context<Self>) {
        if podcast.id.is_empty() || self.is_podcast_saved(&podcast.id) {
            return;
        }
        self.config
            .saved_podcasts
            .insert(0, Self::podcast_card_from_detail(podcast));
        self.config.save();
        cx.notify();
    }

    pub fn toggle_save_podcast(
        &mut self,
        podcast: &PodcastDetailData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if podcast.id.is_empty() {
            return;
        }
        if self.is_podcast_saved(&podcast.id) {
            self.config
                .saved_podcasts
                .retain(|p| p.id != podcast.id && p.browse_id.as_deref() != Some(&podcast.id));
            self.config.save();
            self.toast(NotificationType::Info, "Removed podcast from Library", window, cx);
        } else {
            self.config
                .saved_podcasts
                .insert(0, Self::podcast_card_from_detail(podcast));
            self.config.save();
            self.toast(NotificationType::Success, "Saved podcast to Library", window, cx);
        }
        cx.notify();
    }

    fn find_track_by_id(&self, video_id: &str) -> Option<TrackItem> {
        self.queue
            .iter()
            .chain(self.config.liked_tracks.iter())
            .chain(self.config.recently_played.iter())
            .chain(
                self.config
                    .local_playlists
                    .iter()
                    .flat_map(|p| p.tracks.iter()),
            )
            .chain(self.home_shelves.iter().flat_map(|s| s.tracks.iter()))
            .chain(
                self.explore_data
                    .iter()
                    .flat_map(|e| e.chart_songs.iter().chain(e.trending.iter())),
            )
            .chain(self.album_detail.iter().flat_map(|a| a.tracks.iter()))
            .chain(self.playlist_detail.iter().flat_map(|p| p.tracks.iter()))
            .chain(self.artist_detail.iter().flat_map(|a| a.top_songs.iter()))
            .chain(self.search_results.iter().flat_map(|r| r.tracks.iter()))
            .chain(self.live_search_results.iter().flat_map(|r| r.tracks.iter()))
            .find(|t| t.video_id == video_id)
            .cloned()
    }

    pub fn toggle_like_track(&mut self, video_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let was_liked = self.is_track_liked(&video_id);
        let next = if was_liked { "INDIFFERENT" } else { "LIKE" };

        if was_liked {
            self.config
                .liked_tracks
                .retain(|t| t.video_id != video_id);
        } else if let Some(mut tr) = self.find_track_by_id(&video_id) {
            tr.like_status = Some("LIKE".to_string());
            self.config.liked_tracks.retain(|t| t.video_id != video_id);
            self.config.liked_tracks.insert(0, tr.clone());
            self.taste_profile.record_engagement(&tr, 4.0);
            self.taste_profile.save();
        }
        self.config.save();

        for t in &mut self.queue {
            if t.video_id == video_id {
                t.like_status = Some(next.to_string());
            }
        }
        self.toast(
            NotificationType::Success,
            if was_liked {
                "Removed from Liked Songs"
            } else {
                "Added to Liked Songs"
            },
            window,
            cx,
        );
        cx.notify();
    }

    fn handle_smtc_event(&mut self, ev: MediaControlEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            MediaControlEvent::Play => {
                self.audio.play();
                if let Some(smtc) = &self.smtc {
                    smtc.set_playback(true, self.audio_snapshot.position_secs);
                }
            }
            MediaControlEvent::Pause => {
                self.audio.pause();
                if let Some(smtc) = &self.smtc {
                    smtc.set_playback(false, self.audio_snapshot.position_secs);
                }
            }
            MediaControlEvent::Toggle => self.toggle_play_pause(cx),
            MediaControlEvent::Next => self.play_next(cx),
            MediaControlEvent::Previous => self.play_previous(cx),
            MediaControlEvent::Stop => self.audio.stop(),
            MediaControlEvent::SetPosition(pos) => {
                let target = pos.0.as_secs_f32();
                self.audio.seek(target);
                self.audio_snapshot.position_secs = target;
                self.reset_lyric_scroll_sync();
            }
            MediaControlEvent::Raise => window.activate_window(),
            _ => {}
        }
        cx.notify();
    }
}

/// Rotates a track list deterministically using current subsecond clock entropy for instant shuffle starts.
pub fn rotate_for_shuffle(tracks: &mut [TrackItem]) {
    let len = tracks.len();
    if len > 1 {
        let rot = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize)
            .unwrap_or(1)
            % len;
        tracks.rotate_left(rot.max(1) % len);
    }
}

/// Computes the target `ScrollHandle` Y offset to keep the active lyric line comfortably centered.
/// In GPUI, `handle.bounds_for_item(ix)` returns unscrolled layout bounds (`window.layout_bounds`),
/// so `desired_top - item_top` directly gives the target scroll offset.
pub(crate) fn compute_lyric_scroll_target_y(
    vp_top: f32,
    vp_height: f32,
    item_top: f32,
    item_height: f32,
    max_scroll: f32,
) -> f32 {
    let desired_top = vp_top + vp_height * 0.38 - item_height * 0.5;
    (desired_top - item_top).clamp(-max_scroll.max(0.0), 0.0)
}

/// Smoothly centers the currently active lyric line inside its scrollable viewport without fighting manual scrolling.
fn step_lyric_scroll(
    handle: &ScrollHandle,
    current_vid: &str,
    active_ix: Option<usize>,
    synced_key: &mut Option<(String, Option<usize>)>,
    gliding: &mut bool,
    last_auto_y: &mut Option<f32>,
) -> bool {
    let vp = handle.bounds();
    if vp.size.height <= px(0.) {
        return false;
    }

    let desired_key = Some((current_vid.to_string(), active_ix));
    let target_y = if let Some(ix) = active_ix {
        let Some(item_b) = handle.bounds_for_item(ix) else {
            return false;
        };
        if *synced_key != desired_key {
            *synced_key = desired_key;
            *gliding = true;
            *last_auto_y = None;
        }
        if !*gliding {
            return false;
        }
        let max_scroll = handle.max_offset().y.as_f32().max(0.0);
        compute_lyric_scroll_target_y(
            vp.top().as_f32(),
            vp.size.height.as_f32(),
            item_b.origin.y.as_f32(),
            item_b.size.height.as_f32(),
            max_scroll,
        )
    } else {
        if handle.children_count() == 0 {
            return false;
        }
        if *synced_key != desired_key {
            *synced_key = desired_key;
            *gliding = true;
            *last_auto_y = None;
        }
        if !*gliding {
            return false;
        }
        0.0
    };

    let cur = handle.offset();
    if let Some(prev_y) = *last_auto_y
        && (cur.y.as_f32() - prev_y).abs() > 10.0
    {
        *gliding = false;
        *last_auto_y = None;
        return false;
    }

    let max_scroll = handle.max_offset().y.as_f32().max(0.0);
    let diff = target_y - cur.y.as_f32();
    if diff.abs() <= 1.0 {
        handle.set_offset(point(cur.x, px(target_y)));
        *gliding = false;
        *last_auto_y = None;
        return true;
    }

    let step_y = (cur.y.as_f32() + diff * 0.28).clamp(-max_scroll, 0.0);
    handle.set_offset(point(cur.x, px(step_y)));
    *last_auto_y = Some(step_y);
    true
}

pub fn should_load_more_queue_on_scroll(cur_y: f32, max_y: f32) -> bool {
    max_y > 20.0 && cur_y >= max_y - 140.0
}

fn push_history(
    current: &mut Route,
    back: &mut Vec<Route>,
    forward: &mut Vec<Route>,
    next: Route,
) -> bool {
    if *current == next {
        return false;
    }
    let prev = std::mem::replace(current, next);
    back.push(prev);
    forward.clear();
    true
}

fn step_back(current: &mut Route, back: &mut Vec<Route>, forward: &mut Vec<Route>) -> Option<Route> {
    let prev = back.pop()?;
    let cur = std::mem::replace(current, prev.clone());
    forward.push(cur);
    Some(prev)
}

fn step_forward(current: &mut Route, back: &mut Vec<Route>, forward: &mut Vec<Route>) -> Option<Route> {
    let next = forward.pop()?;
    let cur = std::mem::replace(current, next.clone());
    back.push(cur);
    Some(next)
}

pub(crate) fn should_record_recently_played(
    is_playing: bool,
    active_listen_secs: f32,
    already_recorded: bool,
    current_token: u64,
    active_token: u64,
) -> bool {
    is_playing
        && !already_recorded
        && active_listen_secs >= 5.0
        && current_token == active_token
}

pub(crate) fn push_recently_played_track(list: &mut Vec<TrackItem>, track: TrackItem) -> bool {
    if track.video_id.trim().is_empty() {
        return false;
    }
    list.retain(|t| t.video_id != track.video_id);
    list.insert(0, track);
    list.truncate(50);
    true
}

fn unix_secs_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn merge_synced_songs(
    liked_tracks: &[TrackItem],
    recently_played: &[TrackItem],
) -> Vec<TrackItem> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for tr in liked_tracks.iter().chain(recently_played.iter()) {
        if !tr.video_id.is_empty() && seen.insert(tr.video_id.clone()) {
            out.push(tr.clone());
        }
    }
    out
}

pub(crate) fn sync_library_collections_from_track(
    saved_albums: &mut Vec<MediaCardItem>,
    followed_artists: &mut Vec<MediaCardItem>,
    track: &TrackItem,
) {
    if let Some(alb) = &track.album {
        let alb_name = alb.name.trim();
        if let Some(alb_id) = alb.id.as_deref().map(str::trim).filter(|s| !s.is_empty())
            && !alb_name.is_empty()
            && !saved_albums
                .iter()
                .any(|c| c.id == alb_id || c.browse_id.as_deref() == Some(alb_id))
        {
            saved_albums.insert(
                0,
                MediaCardItem {
                    kind: "album".to_string(),
                    id: alb_id.to_string(),
                    title: alb_name.to_string(),
                    subtitle: track.artist_line(),
                    thumbnail_url: track.thumbnail_url.clone(),
                    browse_id: Some(alb_id.to_string()),
                    is_explicit: track.is_explicit,
                    ..Default::default()
                },
            );
        }
    }

    for artist in &track.artists {
        let art_name = artist.name.trim();
        if let Some(art_id) = artist.id.as_deref().map(str::trim).filter(|s| !s.is_empty())
            && !art_name.is_empty()
            && !followed_artists
                .iter()
                .any(|c| c.id == art_id || c.browse_id.as_deref() == Some(art_id))
        {
            followed_artists.insert(
                0,
                MediaCardItem {
                    kind: "artist".to_string(),
                    id: art_id.to_string(),
                    title: art_name.to_string(),
                    subtitle: "Artist".to_string(),
                    thumbnail_url: track.thumbnail_url.clone(),
                    browse_id: Some(art_id.to_string()),
                    ..Default::default()
                },
            );
        }
    }
}

/// Removes explicit tracks/cards (and unmarked duplicates of explicit songs) when explicit content is disabled.
pub fn filter_search_explicit(data: &mut SearchResponseData) {
    let mut explicit_keys: HashSet<String> = HashSet::new();
    for tr in &data.tracks {
        if tr.is_explicit && !is_clean_edit_title(&tr.title) {
            explicit_keys.insert(canonical_track_key(&tr.title, &tr.artists));
        }
    }
    if let Some(top) = &data.top_result
        && top.is_explicit
        && !is_clean_edit_title(&top.title)
    {
        let guess_art = top
            .subtitle
            .split(['·', '•'])
            .nth(1)
            .map(str::trim)
            .unwrap_or("");
        if !guess_art.is_empty() {
            explicit_keys.insert(canonical_track_key(
                &top.title,
                &[ArtistRef {
                    name: guess_art.to_string(),
                    id: None,
                }],
            ));
        }
    }
    if data.top_result.as_ref().is_some_and(|c| c.is_explicit) {
        data.top_result = None;
    }
    data.tracks.retain(|t| {
        !t.is_explicit
            && (is_clean_edit_title(&t.title)
                || !explicit_keys.contains(&canonical_track_key(&t.title, &t.artists)))
    });
    data.albums.retain(|c| !c.is_explicit);
    data.playlists.retain(|c| !c.is_explicit);
    data.podcasts.retain(|c| !c.is_explicit);
}

fn title_keywords(title: &str) -> HashSet<String> {
    title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 4)
        .filter(|w| {
            !matches!(
                *w,
                "from" | "with" | "feat" | "official" | "audio" | "video" | "song" | "remix" | "version" | "music"
            )
        })
        .map(str::to_string)
        .collect()
}

/// Scores and diversifies candidate Up Next tracks using seed affinity, listens, Likes, explicit filter, and skip penalties.
pub fn score_and_rank_recommendations(
    candidates: &[TrackItem],
    existing_ids: &HashSet<String>,
    taste: &TasteProfile,
    liked_tracks: &[TrackItem],
    seed_track: Option<&TrackItem>,
    allow_explicit: bool,
    limit: usize,
) -> Vec<TrackItem> {
    let liked_artists: HashSet<String> = liked_tracks
        .iter()
        .flat_map(|t| t.artists.iter())
        .map(|a| a.name.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "unknown artist")
        .collect();
    let seed_history_artists: HashSet<String> = taste
        .engaged_seeds
        .iter()
        .flat_map(|t| t.artists.iter())
        .map(|a| a.name.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "unknown artist")
        .collect();
    let current_seed_artists: HashSet<String> = seed_track
        .map(|s| {
            s.artists
                .iter()
                .map(|a| a.name.trim().to_lowercase())
                .filter(|n| !n.is_empty() && n != "unknown artist")
                .collect()
        })
        .unwrap_or_default();
    let seed_album = seed_track
        .and_then(|s| s.album.as_ref())
        .map(|a| a.name.trim().to_lowercase())
        .filter(|n| !n.is_empty());
    let seed_words = seed_track
        .map(|s| title_keywords(&s.title))
        .unwrap_or_default();
    let skipped: HashSet<&str> = taste
        .skipped_video_ids
        .iter()
        .map(String::as_str)
        .collect();

    let mut seen_pool = HashSet::new();
    let mut pool: Vec<(f32, TrackItem)> = Vec::new();
    for (idx, tr) in candidates.iter().enumerate() {
        if tr.video_id.is_empty()
            || existing_ids.contains(&tr.video_id)
            || (!allow_explicit && tr.is_explicit)
            || !seen_pool.insert(tr.video_id.clone())
        {
            continue;
        }
        let mut score = (candidates.len().saturating_sub(idx)) as f32 * 0.08;
        if tr.result_type.eq_ignore_ascii_case("song") || tr.result_type.is_empty() {
            score += 0.9;
        } else if tr.result_type.eq_ignore_ascii_case("video") {
            score -= 0.7;
        }
        if skipped.contains(tr.video_id.as_str()) {
            score -= 12.0;
        }
        for a in &tr.artists {
            let key = a.name.trim().to_lowercase();
            if key.is_empty() || key == "unknown artist" {
                continue;
            }
            if current_seed_artists.contains(&key) {
                score += 3.8;
            }
            if let Some(w) = taste.artist_scores.get(&key) {
                score += w.min(12.0) * 0.85;
            }
            if liked_artists.contains(&key) {
                score += 2.6;
            }
            if seed_history_artists.contains(&key) {
                score += 1.4;
            }
        }
        if let Some(sa) = seed_album.as_deref()
            && tr
                .album
                .as_ref()
                .is_some_and(|a| a.name.trim().eq_ignore_ascii_case(sa))
        {
            score += 2.2;
        }
        if !seed_words.is_empty() {
            let cand_words = title_keywords(&tr.title);
            let overlap = seed_words.intersection(&cand_words).count() as f32;
            score += (overlap * 0.8).min(2.4);
        }
        if liked_tracks.iter().any(|l| l.video_id == tr.video_id) {
            score += 2.2;
        }
        pool.push((score, tr.clone()));
    }

    let mut selected = Vec::with_capacity(limit.min(pool.len()));
    let mut artist_counts: HashMap<String, usize> = HashMap::new();
    let mut prev_artist = String::new();
    while selected.len() < limit && !pool.is_empty() {
        let mut best_pos = 0;
        let mut best_adj = f32::NEG_INFINITY;
        for (i, (base_score, tr)) in pool.iter().enumerate() {
            let main_artist = tr
                .artists
                .first()
                .map(|a| a.name.trim().to_lowercase())
                .unwrap_or_default();
            let rep = artist_counts.get(&main_artist).copied().unwrap_or(0) as f32;
            let consecutive_penalty = if !main_artist.is_empty() && main_artist == prev_artist {
                2.5
            } else {
                0.0
            };
            let adj = base_score - rep * 2.2 - consecutive_penalty;
            if adj > best_adj {
                best_adj = adj;
                best_pos = i;
            }
        }
        let (_, chosen) = pool.remove(best_pos);
        if let Some(a) = chosen.artists.first() {
            let key = a.name.trim().to_lowercase();
            prev_artist = key.clone();
            *artist_counts.entry(key).or_insert(0) += 1;
        }
        selected.push(chosen);
    }
    selected
}

fn percent_encode_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for b in raw.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

pub fn parse_lrc_lines(synced_lrc: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    for raw_line in synced_lrc.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix('[')
            && let Some((tag, text_raw)) = rest.split_once(']')
        {
            let parts: Vec<&str> = tag.split(':').collect();
            if parts.len() == 2
                && let Ok(mins) = parts[0].trim().parse::<u64>()
                && let Ok(secs_f) = parts[1].trim().parse::<f64>()
            {
                let start_ms = mins * 60_000 + (secs_f * 1000.0).round() as u64;
                let text = text_raw.trim();
                let final_text = if text.is_empty() { "♪".to_string() } else { text.to_string() };
                out.push(LyricLine {
                    text: final_text,
                    start_ms: Some(start_ms),
                    end_ms: None,
                });
            }
        }
    }
    out
}

fn fetch_lrclib_lyrics(title: &str, artist: &str, duration_secs: Option<u64>) -> Option<LyricsData> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return None;
    }
    let clean_artist = strip_play_stats_text(artist);
    let primary_artist = clean_artist.split(',').next().unwrap_or("").trim();
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(6))
        .no_proxy()
        .user_agent("Resona/0.1 (Desktop Music Player)")
        .build()
        .ok()?;

    let mut url = format!(
        "https://lrclib.net/api/get?track_name={}&artist_name={}",
        percent_encode_query(clean_title),
        percent_encode_query(primary_artist),
    );
    if let Some(d) = duration_secs.filter(|d| *d > 0) {
        url.push_str(&format!("&duration={d}"));
    }

    let mut json_val: Option<serde_json::Value> = client
        .get(&url)
        .send()
        .ok()
        .filter(|r| r.status().is_success())
        .and_then(|r| r.json().ok());

    if json_val.is_none() {
        let search_q = format!("{clean_title} {primary_artist}").trim().to_string();
        let search_url = format!(
            "https://lrclib.net/api/search?q={}",
            percent_encode_query(&search_q)
        );
        if let Some(arr) = client
            .get(&search_url)
            .send()
            .ok()
            .filter(|r| r.status().is_success())
            .and_then(|r| r.json::<Vec<serde_json::Value>>().ok())
        {
            json_val = arr.into_iter().find(|v| {
                v.get("syncedLyrics").and_then(|s| s.as_str()).is_some_and(|s| !s.is_empty())
                    || v.get("plainLyrics").and_then(|s| s.as_str()).is_some_and(|s| !s.is_empty())
            });
        }
    }

    let val = json_val?;
    if let Some(synced) = val.get("syncedLyrics").and_then(|s| s.as_str()) {
        let lines = parse_lrc_lines(synced);
        if !lines.is_empty() {
            return Some(LyricsData {
                has_timestamps: true,
                lines,
                source: Some("LRCLIB".to_string()),
            });
        }
    }
    if let Some(plain) = val.get("plainLyrics").and_then(|s| s.as_str()) {
        let lines: Vec<LyricLine> = plain
            .lines()
            .map(|l| LyricLine {
                text: l.trim().to_string(),
                start_ms: None,
                end_ms: None,
            })
            .filter(|l| !l.text.is_empty())
            .collect();
        if !lines.is_empty() {
            return Some(LyricsData {
                has_timestamps: false,
                lines,
                source: Some("LRCLIB".to_string()),
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{
        LibraryTab, RepeatMode, Route, RouteTransition, compute_lyric_scroll_target_y,
        merge_synced_songs, push_history, push_recently_played_track,
        score_and_rank_recommendations, should_load_more_queue_on_scroll,
        should_record_recently_played, step_back, step_forward,
        sync_library_collections_from_track,
    };
    use crate::models::{
        AlbumRef, ArtistRef, TasteProfile, TrackItem, is_safe_https_url, is_valid_video_id,
        strip_play_stats_text,
    };
    use std::collections::HashSet;

    #[test]
    fn repeat_mode_cycles_correctly() {
        assert_eq!(RepeatMode::Off.cycle(), RepeatMode::All);
        assert_eq!(RepeatMode::All.cycle(), RepeatMode::One);
        assert_eq!(RepeatMode::One.cycle(), RepeatMode::Off);
    }

    #[test]
    fn route_titles_are_human_readable() {
        assert_eq!(Route::Home.title(), "Home");
        assert_eq!(Route::Explore.title(), "Explore");
        assert_eq!(Route::Album("MPREb".into()).title(), "Album");
        assert_eq!(Route::Artist("UC123".into()).title(), "Artist");
        assert_eq!(Route::NowPlaying.title(), "Now Playing");
        assert_eq!(Route::Settings.title(), "Settings");
    }

    #[test]
    fn route_history_navigation_stack() {
        let mut cur = Route::Home;
        let mut back = Vec::new();
        let mut forward = Vec::new();

        assert!(!push_history(&mut cur, &mut back, &mut forward, Route::Home));
        assert!(push_history(&mut cur, &mut back, &mut forward, Route::Explore));
        assert!(push_history(
            &mut cur,
            &mut back,
            &mut forward,
            Route::Album("MPREb_1".into())
        ));
        assert_eq!(cur, Route::Album("MPREb_1".into()));
        assert_eq!(back, vec![Route::Home, Route::Explore]);

        assert_eq!(step_back(&mut cur, &mut back, &mut forward), Some(Route::Explore));
        assert_eq!(cur, Route::Explore);
        assert_eq!(forward, vec![Route::Album("MPREb_1".into())]);

        assert_eq!(
            step_forward(&mut cur, &mut back, &mut forward),
            Some(Route::Album("MPREb_1".into()))
        );
        assert!(forward.is_empty());

        // Branching from Explore clears forward history
        assert_eq!(step_back(&mut cur, &mut back, &mut forward), Some(Route::Explore));
        assert!(push_history(&mut cur, &mut back, &mut forward, Route::Search));
        assert!(forward.is_empty());
        assert_eq!(back, vec![Route::Home, Route::Explore]);
    }

    #[test]
    fn recommendation_engine_prefers_engaged_artists_and_excludes_existing_and_skips() {
        let mut taste = TasteProfile::default();
        let loved_track = TrackItem {
            video_id: "seed_1".into(),
            title: "Loved Track".into(),
            artists: vec![ArtistRef {
                name: "Arijit Singh".into(),
                id: None,
            }],
            ..Default::default()
        };
        taste.record_engagement(&loved_track, 2.0);
        let skip_track = TrackItem {
            video_id: "skip_me".into(),
            title: "Skipped".into(),
            artists: vec![ArtistRef {
                name: "Random".into(),
                id: None,
            }],
            ..Default::default()
        };
        taste.record_engagement(&skip_track, -0.8);

        let candidates = vec![
            skip_track,
            TrackItem {
                video_id: "already_q".into(),
                title: "In Queue".into(),
                artists: vec![],
                ..Default::default()
            },
            TrackItem {
                video_id: "other_1".into(),
                title: "Other".into(),
                artists: vec![ArtistRef {
                    name: "Other Artist".into(),
                    id: None,
                }],
                ..Default::default()
            },
            TrackItem {
                video_id: "arijit_hit".into(),
                title: "Kesariya".into(),
                artists: vec![ArtistRef {
                    name: "Arijit Singh".into(),
                    id: None,
                }],
                ..Default::default()
            },
        ];

        let mut existing = HashSet::new();
        existing.insert("already_q".to_string());
        let recs = score_and_rank_recommendations(
            &candidates,
            &existing,
            &taste,
            &[loved_track],
            None,
            true,
            10,
        );
        assert_eq!(recs.len(), 3);
        assert!(recs.iter().all(|r| r.video_id != "already_q"));
        assert_eq!(recs[0].video_id, "arijit_hit");
        assert_eq!(recs.last().unwrap().video_id, "skip_me");

        // Explicit filtering hides explicit tracks when allow_explicit == false
        let mut exp_candidates = candidates.clone();
        exp_candidates.push(TrackItem {
            video_id: "exp_1".into(),
            title: "Explicit Song".into(),
            is_explicit: true,
            ..Default::default()
        });
        let filtered = score_and_rank_recommendations(
            &exp_candidates,
            &existing,
            &taste,
            &[],
            None,
            false,
            10,
        );
        assert!(filtered.iter().all(|r| r.video_id != "exp_1"));
    }

    #[test]
    fn stats_scrub_and_security_validators_work() {
        assert_eq!(
            strip_play_stats_text("92.5M monthly audience · 109K subscribers"),
            ""
        );
        assert!(is_valid_video_id("qDIQ6HXu5Rg"));
        assert!(!is_valid_video_id("../secret"));
        assert!(!is_valid_video_id("ab"));
        assert!(is_safe_https_url("https://rr1.googlevideo.com/videoplayback?id=1"));
        assert!(!is_safe_https_url("http://insecure.example.com/a"));
        assert!(!is_safe_https_url("https://ok.example.com/a\r\nX-Inject: 1"));
    }

    #[test]
    fn explicit_dedup_key_and_updater_validators_work() {
        use super::{canonical_track_key, filter_search_explicit, is_clean_edit_title, updater};
        use crate::models::SearchResponseData;

        let art = vec![ArtistRef {
            name: "Artist X".into(),
            id: None,
        }];
        assert_eq!(
            canonical_track_key("Song XYZ (Explicit)", &art),
            canonical_track_key("Song XYZ (Official Video)", &art)
        );
        assert!(is_clean_edit_title("Song XYZ (Clean)"));
        assert!(!is_clean_edit_title("Song XYZ (Official Audio)"));

        let mut sr = SearchResponseData {
            tracks: vec![
                TrackItem {
                    video_id: "exp1".into(),
                    title: "Song XYZ".into(),
                    artists: art.clone(),
                    is_explicit: true,
                    ..Default::default()
                },
                TrackItem {
                    video_id: "dup1".into(),
                    title: "Song XYZ (Official Video)".into(),
                    artists: art.clone(),
                    is_explicit: false,
                    ..Default::default()
                },
                TrackItem {
                    video_id: "cln1".into(),
                    title: "Song XYZ (Clean)".into(),
                    artists: art,
                    is_explicit: false,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        filter_search_explicit(&mut sr);
        assert_eq!(sr.tracks.len(), 1);
        assert_eq!(sr.tracks[0].video_id, "cln1");

        assert!(updater::is_newer_semver("v1.2.0", "1.1.9"));
        assert!(!updater::is_newer_semver("v1.0.0", "1.0.0"));
        assert!(!updater::is_newer_semver("0.9.9", "1.0.0"));
        assert!(updater::is_allowed_update_url("https://github.com/ALPHAX28/Resona/releases/download/v1.0.0/Resona-Setup-v1.0.0.exe"));
        assert!(!updater::is_allowed_update_url("https://evil.example.com/Resona.exe"));
        assert!(!updater::is_allowed_update_url("http://github.com/a.exe"));
    }

    #[test]
    fn recently_played_requires_five_seconds_active_playback() {
        // Instant skip (0s) or 1s listen or 4.9s listen must NOT record
        assert!(!should_record_recently_played(true, 0.0, false, 1, 1));
        assert!(!should_record_recently_played(true, 1.0, false, 1, 1));
        assert!(!should_record_recently_played(true, 4.95, false, 1, 1));
        // Paused even at >= 5s must NOT record
        assert!(!should_record_recently_played(false, 5.5, false, 1, 1));
        // Stale token after skipping to another song must NOT record
        assert!(!should_record_recently_played(true, 5.5, false, 2, 1));
        // Already recorded once for this listen must NOT record again
        assert!(!should_record_recently_played(true, 6.0, true, 1, 1));
        // Exactly 5.0s while playing and matching token SHOULD record
        assert!(should_record_recently_played(true, 5.0, false, 7, 7));
    }

    #[test]
    fn recently_played_dedups_moves_to_front_and_caps_at_fifty() {
        let mut list = Vec::new();
        for i in 0..55 {
            let tr = TrackItem {
                video_id: format!("vid_{i}"),
                title: format!("Track {i}"),
                ..Default::default()
            };
            assert!(push_recently_played_track(&mut list, tr));
        }
        assert_eq!(list.len(), 50);
        assert_eq!(list[0].video_id, "vid_54");
        assert_eq!(list[49].video_id, "vid_5");

        // Replaying an existing track moves it to index 0 without duplicating
        let replay = TrackItem {
            video_id: "vid_10".to_string(),
            title: "Track 10".to_string(),
            ..Default::default()
        };
        assert!(push_recently_played_track(&mut list, replay));
        assert_eq!(list.len(), 50);
        assert_eq!(list[0].video_id, "vid_10");
        assert_eq!(list.iter().filter(|t| t.video_id == "vid_10").count(), 1);

        // Empty video_id is ignored
        assert!(!push_recently_played_track(&mut list, TrackItem::default()));
    }

    #[test]
    fn tabs_and_route_transition_cover_recent_and_default() {
        assert_eq!(LibraryTab::ALL.len(), 7);
        assert!(LibraryTab::ALL.contains(&LibraryTab::Downloads));
        assert!(LibraryTab::ALL.contains(&LibraryTab::Recent));
        assert_eq!(LibraryTab::Downloads.label(), "Downloads");
        assert_eq!(LibraryTab::Recent.label(), "Recently Played");
        assert_eq!(LibraryTab::from_index(LibraryTab::Recent.index()), LibraryTab::Recent);

        assert_eq!(RouteTransition::default(), RouteTransition::Fade);
    }

    #[test]
    fn sync_library_collections_auto_adds_unique_albums_and_artists() {
        let mut albums = Vec::new();
        let mut artists = Vec::new();

        let tr = TrackItem {
            video_id: "vid_1".into(),
            title: "Digital Love".into(),
            artists: vec![
                ArtistRef {
                    name: "Daft Punk".into(),
                    id: Some("UC_dp".into()),
                },
                ArtistRef {
                    name: "Guest Without Id".into(),
                    id: None,
                },
            ],
            album: Some(AlbumRef {
                name: "Discovery".into(),
                id: Some("MPREb_disc".into()),
            }),
            thumbnail_url: Some("https://example.com/disc.jpg".into()),
            ..Default::default()
        };

        sync_library_collections_from_track(&mut albums, &mut artists, &tr);
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].id, "MPREb_disc");
        assert_eq!(artists.len(), 1);
        assert_eq!(artists[0].id, "UC_dp");

        // Re-syncing same track does not duplicate entries
        sync_library_collections_from_track(&mut albums, &mut artists, &tr);
        assert_eq!(albums.len(), 1);
        assert_eq!(artists.len(), 1);

        // Merged synced songs puts liked first and deduplicates recently played
        let liked = vec![tr.clone()];
        let recent = vec![
            tr,
            TrackItem {
                video_id: "vid_2".into(),
                title: "Face to Face".into(),
                ..Default::default()
            },
        ];
        let synced = merge_synced_songs(&liked, &recent);
        assert_eq!(synced.len(), 2);
        assert_eq!(synced[0].video_id, "vid_1");
        assert_eq!(synced[1].video_id, "vid_2");
    }

    #[test]
    fn lyric_scroll_target_uses_unscrolled_item_bounds_and_clamps() {
        // Viewport top=100, height=500, item height=40 => desired_top = 100 + 190 - 20 = 270
        // Unscrolled item_top=490 => target scroll offset = 270 - 490 = -220 (independent of cur_y)
        let mid = compute_lyric_scroll_target_y(100.0, 500.0, 490.0, 40.0, 900.0);
        assert!((mid - (-220.0)).abs() < 1e-4);

        // Next line 56px lower (unscrolled item_top=546) => target = -276
        let next = compute_lyric_scroll_target_y(100.0, 500.0, 546.0, 40.0, 900.0);
        assert!((next - (-276.0)).abs() < 1e-4);

        // Clamping at 0.0 (top) and -max_scroll (bottom)
        let top_clamp = compute_lyric_scroll_target_y(100.0, 500.0, 120.0, 40.0, 900.0);
        assert!((top_clamp - 0.0).abs() < 1e-4);
        let bot_clamp = compute_lyric_scroll_target_y(100.0, 500.0, 1500.0, 40.0, 900.0);
        assert!((bot_clamp - (-900.0)).abs() < 1e-4);
    }

    #[test]
    fn scroll_near_queue_bottom_triggers_next_batch() {
        assert!(!should_load_more_queue_on_scroll(0.0, 0.0));
        assert!(!should_load_more_queue_on_scroll(100.0, 600.0));
        assert!(should_load_more_queue_on_scroll(465.0, 600.0));
        assert!(should_load_more_queue_on_scroll(600.0, 600.0));
    }

    #[test]
    fn strip_stats_and_lrc_and_backup_and_theme_work() {
        use super::parse_lrc_lines;
        use crate::models::{AppConfig, ThemeModePref, strip_play_stats_text};

        assert_eq!(strip_play_stats_text("Shreya Ghoshal • 881M plays"), "Shreya Ghoshal");
        assert_eq!(strip_play_stats_text("24M views · 1.2M monthly listeners"), "");
        assert_eq!(
            strip_play_stats_text("Arijit Singh, Vishal Mishra"),
            "Arijit Singh, Vishal Mishra"
        );

        assert!(ThemeModePref::System.is_dark(true));
        assert!(!ThemeModePref::System.is_dark(false));
        assert!(ThemeModePref::Dark.is_dark(false));
        assert!(!ThemeModePref::Light.is_dark(true));

        let lrc = "[00:12.50]First line\n[01:02.00]\nInvalid line\n[02:10.25]Ending";
        let parsed = parse_lrc_lines(lrc);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].text, "First line");
        assert_eq!(parsed[0].start_ms, Some(12_500));
        assert_eq!(parsed[1].text, "♪");
        assert_eq!(parsed[1].start_ms, Some(62_000));
        assert_eq!(parsed[2].start_ms, Some(130_250));

        let dir = std::env::temp_dir().join(format!("resona_backup_test_{}", std::process::id()));
        let bak_path = dir.join("backup.json");
        let mut cfg = AppConfig::default();
        cfg.eq_enabled = true;
        cfg.eq_preset = "Bass Boost".to_string();
        cfg.bass_boost = 0.65;
        cfg.theme_mode = ThemeModePref::System;
        cfg.export_backup_to(&bak_path).unwrap();
        let restored = AppConfig::import_backup_from(&bak_path).unwrap();
        assert!(restored.eq_enabled);
        assert_eq!(restored.eq_preset, "Bass Boost");
        assert!((restored.bass_boost - 0.65).abs() < 1e-6);
        assert_eq!(restored.theme_mode, ThemeModePref::System);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pick_best_artist_browse_id_prefers_exact_match() {
        use super::pick_best_artist_browse_id;
        use crate::models::MediaCardItem;

        let list = vec![
            MediaCardItem {
                kind: "artist".to_string(),
                title: "Ed Sheeran Tribute".to_string(),
                browse_id: Some("UCtribute".to_string()),
                ..Default::default()
            },
            MediaCardItem {
                kind: "artist".to_string(),
                title: "Ed Sheeran".to_string(),
                browse_id: Some("".to_string()),
                ..Default::default()
            },
            MediaCardItem {
                kind: "artist".to_string(),
                title: "ed sheeran".to_string(),
                browse_id: Some("UClmXPfaYhXOYsNn_QUyheWQ".to_string()),
                ..Default::default()
            },
        ];
        assert_eq!(
            pick_best_artist_browse_id("Ed Sheeran", &list).as_deref(),
            Some("UClmXPfaYhXOYsNn_QUyheWQ")
        );
        assert_eq!(
            pick_best_artist_browse_id("Other Artist", &list).as_deref(),
            Some("UCtribute")
        );
        assert_eq!(pick_best_artist_browse_id("Ed Sheeran", &[]), None);
    }
}

pub(crate) fn pick_best_artist_browse_id(
    target_name: &str,
    artists: &[MediaCardItem],
) -> Option<String> {
    let norm = target_name.trim();
    let candidates: Vec<&MediaCardItem> = artists
        .iter()
        .filter(|a| a.browse_id.as_deref().is_some_and(|id| !id.trim().is_empty()))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let chosen = candidates
        .iter()
        .find(|a| a.title.trim().eq_ignore_ascii_case(norm))
        .unwrap_or(&candidates[0]);
    chosen.browse_id.clone()
}
