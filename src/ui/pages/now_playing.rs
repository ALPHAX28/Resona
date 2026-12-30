use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    base::ElementExt as _,
    component::{
        Icon, Sizable, h_flex, scroll::ScrollableElement, slider::Slider, spinner::Spinner, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use super::frosted_pill_button;
use crate::{
    app_state::{PulseMusicApp, RepeatMode, RightDrawerTab},
    models::{ArtistRef, strip_play_stats_text},
    ui::{
        components::{cover_art, floating_icon_orb, format_duration, segmented_glass_tabs},
        theme::GlassPalette,
    },
};

#[derive(IntoElement)]
struct MarqueeTitle {
    text: SharedString,
    color: Hsla,
    elapsed_secs: f32,
}

impl RenderOnce for MarqueeTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let box_width_state =
            window.use_keyed_state("np-marquee-box-w", cx, |_, _| 360.0_f32);
        let container_w = *box_width_state.read(cx);

        let mut font = window.text_style().font();
        font.weight = FontWeight::BOLD;
        let font_size = px(26.);
        let text_str = self.text.as_ref();
        let text_w = if text_str.is_empty() {
            0.0
        } else {
            let run = TextRun {
                len: text_str.len(),
                font,
                color: self.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .layout_line(text_str, font_size, &[run], None)
                .width
                .as_f32()
        };

        let overflows = text_w > container_w + 1.0;
        let gap_px = 56.0_f32;
        let offset = if overflows {
            let cycle_dist = text_w + gap_px;
            let pause_secs = 1.4_f32;
            let speed_px_per_sec = 36.0_f32;
            let total_cycle = pause_secs + cycle_dist / speed_px_per_sec;
            let t = self.elapsed_secs.max(0.0) % total_cycle;
            if t <= pause_secs {
                0.0
            } else {
                ((t - pause_secs) * speed_px_per_sec).min(cycle_dist)
            }
        } else {
            0.0
        };

        let box_w_measure = box_width_state.clone();
        div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .on_prepaint(move |bounds, window, cx| {
                let measured = bounds.size.width.as_f32();
                if measured > 1.0 && (measured - *box_w_measure.read(cx)).abs() > 0.5 {
                    let st = box_w_measure.clone();
                    window.on_next_frame(move |_, cx| {
                        st.update(cx, |v, _| *v = measured);
                    });
                }
            })
            .child(if overflows {
                h_flex()
                    .whitespace_nowrap()
                    .ml(px(-offset))
                    .text_size(font_size)
                    .font_weight(FontWeight::BOLD)
                    .text_color(self.color)
                    .child(self.text.clone())
                    .child(div().w(px(gap_px)).flex_shrink_0())
                    .child(self.text)
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .text_center()
                    .text_size(font_size)
                    .font_weight(FontWeight::BOLD)
                    .text_color(self.color)
                    .child(self.text)
                    .into_any_element()
            })
    }
}

pub fn render(
    app: &mut PulseMusicApp,
    compact_viewport: bool,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let track = app.current_track().cloned();
    let snap = &app.audio_snapshot;
    let is_liked = track
        .as_ref()
        .is_some_and(|t| t.like_status.as_deref() == Some("LIKE") || app.is_track_liked(&t.video_id));

    let repeat_icon = match app.repeat {
        RepeatMode::One => AppIcon::Repeat1,
        _ => AppIcon::Repeat,
    };

    let cover_px = if compact_viewport { 210.0 } else { 276.0 };

    let left_stage = v_flex()
        .flex_1()
        .min_w(px(320.))
        .py_2()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            div()
                .rounded(px(24.))
                .shadow_2xl()
                .border_1()
                .border_color(if snap.is_playing {
                    palette.accent.opacity(0.55)
                } else {
                    palette.specular_border
                })
                .child(cover_art(
                    track.as_ref().and_then(|t| t.thumbnail_url.as_deref()),
                    cover_px,
                    24.0,
                    palette,
                )),
        )
        .child(
            h_flex()
                .h(px(36.))
                .items_end()
                .gap_1p5()
                .children(snap.spectrum.iter().map(|lvl| {
                    let h = (lvl * 34.0).clamp(4.0, 34.0);
                    div()
                        .w(px(5.))
                        .h(px(h))
                        .rounded_full()
                        .bg(palette.accent.opacity(0.92))
                })),
        )
        .child(
            h_flex()
                .w_full()
                .max_w(px(460.))
                .items_center()
                .justify_between()
                .gap_3()
                .child(div().w(px(38.)).flex_shrink_0())
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .child(MarqueeTitle {
                            text: track
                                .as_ref()
                                .map(|t| t.title.clone())
                                .unwrap_or_else(|| "Select a track to play".into())
                                .into(),
                            color: palette.text_primary,
                            elapsed_secs: app.marquee_started_at.elapsed().as_secs_f32(),
                        })
                        .child({
                            let artist_refs: Vec<ArtistRef> = track
                                .as_ref()
                                .map(|t| {
                                    t.artists
                                        .iter()
                                        .filter_map(|a| {
                                            let cleaned = strip_play_stats_text(&a.name);
                                            if cleaned.is_empty() {
                                                None
                                            } else {
                                                Some(ArtistRef {
                                                    name: cleaned,
                                                    id: a.id.clone(),
                                                })
                                            }
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            if artist_refs.is_empty() {
                                div()
                                    .id("cinema-artist-link")
                                    .max_w_full()
                                    .truncate()
                                    .text_center()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(palette.text_muted)
                                    .child(
                                        track
                                            .as_ref()
                                            .map(|t| t.artist_line())
                                            .unwrap_or_else(|| "Resona Cinema".into()),
                                    )
                                    .into_any_element()
                            } else {
                                let len = artist_refs.len();
                                h_flex()
                                    .max_w_full()
                                    .justify_center()
                                    .flex_wrap()
                                    .children(artist_refs.into_iter().enumerate().map(|(ix, art)| {
                                        let a_click = art.clone();
                                        let label = if ix + 1 < len {
                                            format!("{}, ", art.name)
                                        } else {
                                            art.name.clone()
                                        };
                                        div()
                                            .id(("cinema-artist-item", ix))
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(palette.text_muted)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(palette.text_primary))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.open_artist_ref(a_click.clone(), window, cx);
                                            }))
                                            .child(label)
                                    }))
                                    .into_any_element()
                            }
                        }),
                )
                .child(
                    div()
                        .w(px(38.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_end()
                        .when_some(track.as_ref().map(|t| t.video_id.clone()), |this, vid| {
                            this.child(
                                floating_icon_orb(
                                    "cinema-like",
                                    AppIcon::Heart,
                                    38.0,
                                    is_liked,
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.toggle_like_track(vid.clone(), window, cx);
                                })),
                            )
                        }),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .max_w(px(460.))
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(palette.text_muted)
                        .child(format_duration(snap.position_secs)),
                )
                .child(div().flex_1().child(Slider::new(&app.seek_slider)))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(palette.text_muted)
                        .child(format_duration(snap.duration_secs)),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .justify_center()
                .gap_3p5()
                .child(
                    floating_icon_orb(
                        "cinema-shuffle",
                        AppIcon::Shuffle,
                        38.0,
                        app.shuffle,
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.shuffle = !this.shuffle;
                        cx.notify();
                    })),
                )
                .child(
                    floating_icon_orb(
                        "cinema-prev",
                        AppIcon::SkipBack,
                        42.0,
                        false,
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.play_previous(cx))),
                )
                .child({
                    let play_orb = div()
                        .id("cinema-play")
                        .size(px(60.))
                        .rounded_full()
                        .bg(palette.cta_bg)
                        .border_1()
                        .border_color(if snap.is_playing {
                            palette.accent.opacity(0.50)
                        } else {
                            hsla(0., 0., 0., 0.)
                        })
                        .shadow_2xl()
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.opacity(0.90))
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_play_pause(cx)))
                        .child(if snap.is_loading {
                            Spinner::new().color(palette.cta_fg).into_any_element()
                        } else {
                            Icon::new(if snap.is_playing {
                                AppIcon::Pause
                            } else {
                                AppIcon::Play
                            })
                            .text_color(palette.cta_fg)
                            .into_any_element()
                        });

                    if snap.is_playing && !snap.is_loading {
                        play_orb
                            .with_animation(
                                "cinema-play-pulse",
                                Animation::new(Duration::from_millis(1900))
                                    .repeat()
                                    .with_easing(pulsating_between(0.88, 1.0)),
                                |el, a| el.opacity(a),
                            )
                            .into_any_element()
                    } else {
                        play_orb.into_any_element()
                    }
                })
                .child(
                    floating_icon_orb(
                        "cinema-next",
                        AppIcon::SkipForward,
                        42.0,
                        false,
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.play_next(cx))),
                )
                .child(
                    floating_icon_orb(
                        "cinema-repeat",
                        repeat_icon,
                        38.0,
                        app.repeat != RepeatMode::Off,
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.repeat = this.repeat.cycle();
                        cx.notify();
                    })),
                ),
        )
        .child(
            h_flex()
                .w(px(190.))
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .id("cinema-vol-mute")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_mute(window, cx);
                        }))
                        .child(
                            Icon::new(if app.muted {
                                AppIcon::VolumeX
                            } else {
                                AppIcon::Volume2
                            })
                            .small()
                            .text_color(palette.text_muted),
                        ),
                )
                .child(div().flex_1().child(Slider::new(&app.volume_slider))),
        )
        .child({
            let eq_on = app.config.eq_enabled;
            let sleep_rem = app.sleep_remaining_secs();
            let timer_label = if let Some(s) = sleep_rem {
                format!("{:02}:{:02}", s / 60, s % 60)
            } else {
                "Timer".to_string()
            };
            h_flex()
                .w_full()
                .max_w(px(360.))
                .h(px(40.))
                .px_1p5()
                .items_center()
                .justify_between()
                .rounded_full()
                .bg(palette.pill_bg)
                .border_1()
                .border_color(palette.specular_border)
                .child(
                    h_flex()
                        .id("cinema-eq-slot")
                        .flex_1()
                        .h_full()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.eq_modal_open = true;
                            this.sleep_timer_modal_open = false;
                            this.details_modal_open = false;
                            cx.notify();
                        }))
                        .child(
                            Icon::new(AppIcon::SlidersVertical)
                                .xsmall()
                                .text_color(if eq_on { palette.accent } else { palette.text_muted }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if eq_on { palette.accent } else { palette.text_primary })
                                .child(if eq_on { "EQ On" } else { "Equalizer" }),
                        ),
                )
                .child(div().w(px(1.)).h(px(18.)).bg(palette.subtle_border))
                .child(
                    h_flex()
                        .id("cinema-timer-slot")
                        .flex_1()
                        .h_full()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sleep_timer_modal_open = true;
                            this.eq_modal_open = false;
                            this.details_modal_open = false;
                            cx.notify();
                        }))
                        .child(
                            Icon::new(AppIcon::Timer)
                                .xsmall()
                                .text_color(if sleep_rem.is_some() {
                                    palette.accent
                                } else {
                                    palette.text_muted
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if sleep_rem.is_some() {
                                    palette.accent
                                } else {
                                    palette.text_primary
                                })
                                .child(timer_label),
                        ),
                )
                .child(div().w(px(1.)).h(px(18.)).bg(palette.subtle_border))
                .child(
                    h_flex()
                        .id("cinema-details-slot")
                        .flex_1()
                        .h_full()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.eq_modal_open = false;
                            this.sleep_timer_modal_open = false;
                            this.open_details_modal(cx);
                        }))
                        .child(
                            Icon::new(AppIcon::Info)
                                .xsmall()
                                .text_color(palette.text_muted),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Details"),
                        ),
                )
        });

    let pos_ms = (app.audio_snapshot.position_secs * 1000.0) as u64;
    let lyrics = &app.lyrics;
    let active_ix = lyrics.active_line_index(pos_ms);

    let cinema_lyrics: AnyElement = if app.lyrics_loading {
        v_flex()
            .flex_1()
            .min_h_0()
            .py_12()
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(palette.text_muted)
                    .child("Loading synced lyrics..."),
            )
            .into_any_element()
    } else if lyrics.lines.is_empty() {
        v_flex()
            .flex_1()
            .min_h_0()
            .py_12()
            .gap_3()
            .items_start()
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(palette.text_muted)
                    .child("No synced lyrics available for this track."),
            )
            .child(
                frosted_pill_button("cinema-lyrics-retry", AppIcon::RefreshCw, "Try Again", palette)
                    .on_click(cx.listener(|this, _, _, cx| this.retry_lyrics(cx))),
            )
            .into_any_element()
    } else {
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(
                v_flex()
                    .id("cinema-lyrics-scroll")
                    .size_full()
                    .track_scroll(&app.cinema_lyrics_scroll)
                    .overflow_y_scroll()
                    .gap_3()
                    .py_4()
                    .pr_4()
                    .children(lyrics.lines.iter().enumerate().map(|(ix, line)| {
                        let active = active_ix == Some(ix);
                        let seek_ms = line.start_ms;
                        div()
                            .id(("cinema-lyric-line", ix))
                            .px_4()
                            .py_2()
                            .rounded(px(14.))
                            .bg(if active {
                                palette.pill_bg
                            } else {
                                hsla(0., 0., 0., 0.)
                            })
                            .border_1()
                            .border_color(if active {
                                palette.subtle_border
                            } else {
                                hsla(0., 0., 0., 0.)
                            })
                            .when(seek_ms.is_some(), |this| {
                                this.cursor_pointer().hover(|s| s.bg(palette.card_hover_bg))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(ms) = seek_ms {
                                    let target = ms as f32 / 1000.0;
                                    this.audio.seek(target);
                                    this.audio_snapshot.position_secs = target;
                                    this.cinema_synced_key = None;
                                    this.drawer_synced_key = None;
                                    cx.notify();
                                }
                            }))
                            .when(active, |this| {
                                this.text_size(px(32.))
                                    .line_height(px(40.))
                                    .font_weight(FontWeight::BOLD)
                            })
                            .when(!active, |this| {
                                this.text_size(px(24.))
                                    .line_height(px(34.))
                                    .font_weight(FontWeight::SEMIBOLD)
                            })
                            .text_color(if active {
                                palette.text_primary
                            } else if lyrics.has_timestamps {
                                palette.text_muted.opacity(if palette.is_dark { 0.45 } else { 0.68 })
                            } else {
                                palette.text_primary.opacity(0.90)
                            })
                            .child(if line.text.is_empty() {
                                "♪".to_string()
                            } else {
                                line.text.clone()
                            })
                    }))
                    .when_some(lyrics.source.clone(), |this, src| {
                        this.child(
                            div()
                                .pt_4()
                                .px_4()
                                .text_size(px(12.))
                                .text_color(palette.text_muted)
                                .child(src),
                        )
                    }),
            )
            .vertical_scrollbar(&app.cinema_lyrics_scroll)
            .into_any_element()
    };

    let right_stage = v_flex()
        .flex_1()
        .min_w(px(320.))
        .h(px(if compact_viewport { 400.0 } else { 470.0 }))
        .py_2()
        .gap_4()
        .child(
            h_flex().child(segmented_glass_tabs(
                "cinema-right-tabs",
                &["Synced Lyrics", "Up Next Queue"],
                if app.right_drawer_tab == RightDrawerTab::Queue { 1 } else { 0 },
                palette,
                cx,
                |this, ix, _, cx| {
                    this.right_drawer_tab = if ix == 1 {
                        RightDrawerTab::Queue
                    } else {
                        RightDrawerTab::Lyrics
                    };
                    cx.notify();
                },
            )),
        )
        .child(if app.right_drawer_tab == RightDrawerTab::Queue {
            let cur_ix = app.queue_index;
            let fetching_more = app.recommend_in_flight;
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    v_flex()
                        .id("cinema-queue-scroll")
                        .size_full()
                        .min_h_0()
                        .gap_1()
                        .track_scroll(&app.cinema_queue_scroll)
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .children(app.queue.iter().enumerate().map(|(ix, t)| {
                            let is_cur = cur_ix == Some(ix);
                            h_flex()
                                .id(("cinema-q", ix))
                                .min_h(px(58.))
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .px_4()
                                .py_2()
                                .rounded(px(14.))
                                .cursor_pointer()
                                .bg(if is_cur {
                                    palette.pill_bg
                                } else {
                                    hsla(0., 0., 0., 0.)
                                })
                                .border_1()
                                .border_color(if is_cur {
                                    palette.active_ring
                                } else {
                                    hsla(0., 0., 0., 0.)
                                })
                                .hover(|s| s.bg(palette.card_hover_bg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.queue_index = Some(ix);
                                    this.start_active_track(false, cx);
                                }))
                                .child(
                                    h_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_3()
                                        .items_center()
                                        .child(cover_art(t.thumbnail_url.as_deref(), 44.0, 9.0, palette))
                                        .child(
                                            v_flex()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(15.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(palette.text_primary)
                                                        .child(t.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(13.))
                                                        .text_color(palette.text_muted)
                                                        .child(t.artist_line()),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(t.duration.clone().unwrap_or_default()),
                                )
                        }))
                        .when(!app.queue.is_empty(), |this| {
                            this.child(if fetching_more {
                                h_flex()
                                    .w_full()
                                    .py_3()
                                    .px_4()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .child(Spinner::new().xsmall().color(palette.accent))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(palette.text_muted)
                                            .child("Finding 15 similar tracks..."),
                                    )
                                    .into_any_element()
                            } else {
                                h_flex()
                                    .id("cinema-q-load-more")
                                    .w_full()
                                    .py_3()
                                    .px_4()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.85))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.load_more_queue_recommendations(cx);
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(palette.text_muted)
                                            .child("Scroll down for 15 more similar tracks"),
                                    )
                                    .into_any_element()
                            })
                        }),
                )
                .vertical_scrollbar(&app.cinema_queue_scroll)
                .into_any_element()
        } else {
            cinema_lyrics.into_any_element()
        });

    let top_bar = h_flex()
        .relative()
        .w_full()
        .pt(px(74.))
        .px_8()
        .items_center()
        .child(
            frosted_pill_button("np-back", AppIcon::ArrowLeft, "Back", palette).on_click(
                cx.listener(|this, _, window, cx| {
                    this.collapse_now_playing(window, cx);
                }),
            ),
        )
        .with_animation(
            ("np-topbar-in", app.route_epoch),
            Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
            |el, d| el.opacity(0.25 + 0.75 * d).mt(px((1.0 - d) * 4.0)),
        );

    let animated_left = left_stage.with_animation(
        ("np-left-in", app.route_epoch),
        Animation::new(Duration::from_millis(280)).with_easing(ease_out_quint()),
        |el, d| el.opacity(0.30 + 0.70 * d).mt(px((1.0 - d) * 10.0)),
    );
    let animated_right = right_stage.with_animation(
        ("np-right-in", app.route_epoch),
        Animation::new(Duration::from_millis(320)).with_easing(ease_out_quint()),
        |el, d| el.opacity(0.25 + 0.75 * d).mt(px((1.0 - d) * 14.0)),
    );

    let content = if compact_viewport {
        v_flex()
            .relative()
            .w_full()
            .pt_2()
            .pb_2()
            .px_8()
            .gap_6()
            .child(animated_left)
            .child(animated_right)
            .into_any_element()
    } else {
        h_flex()
            .relative()
            .w_full()
            .pt_2()
            .pb_2()
            .px_8()
            .gap_10()
            .items_center()
            .child(animated_left)
            .child(animated_right)
            .into_any_element()
    };

    v_flex().w_full().child(top_bar).child(content)
}
