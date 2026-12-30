use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, h_flex, scroll::ScrollableElement, spinner::Spinner, switch::Switch, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use crate::{
    app_state::PulseMusicApp,
    models::{ArtistRef, EQ_BAND_LABELS, EQ_PRESETS, strip_play_stats_text},
    ui::{
        components::{cover_art, floating_icon_orb, format_duration, truncate_words},
        theme::GlassPalette,
    },
};

pub fn render_modals(
    app: &mut PulseMusicApp,
    vw: f32,
    cx: &mut Context<PulseMusicApp>,
) -> Option<AnyElement> {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let modal_card: AnyElement = if app.eq_modal_open {
        render_eq_modal(app, vw, palette, cx).into_any_element()
    } else if app.sleep_timer_modal_open {
        render_timer_modal(app, vw, palette, cx).into_any_element()
    } else if app.details_modal_open {
        render_details_modal(app, vw, palette, cx).into_any_element()
    } else if app.update_prompt_open {
        render_update_modal(app, vw, palette, cx).into_any_element()
    } else {
        return None;
    };

    Some(
        div()
            .id("resona-modal-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(hsla(0., 0., 0., if palette.is_dark { 0.56 } else { 0.28 }))
            .on_click(cx.listener(|this, _, _, cx| {
                this.eq_modal_open = false;
                this.sleep_timer_modal_open = false;
                this.details_modal_open = false;
                this.update_prompt_open = false;
                cx.notify();
            }))
            .child(modal_card)
            .with_animation(
                "modal-scrim-fade",
                Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
                |el, d| el.opacity(d),
            )
            .into_any_element(),
    )
}

fn render_eq_modal(
    app: &PulseMusicApp,
    vw: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let enabled = app.config.eq_enabled;
    let active_preset = app.config.eq_preset.clone();
    let bands = app.config.eq_bands_db;
    let bass_boost = app.config.bass_boost;
    let steps_db: [f32; 9] = [-12.0, -9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0, 12.0];
    let boost_steps: [f32; 5] = [0.0, 0.25, 0.50, 0.75, 1.0];

    v_flex()
        .id("eq-modal-card")
        .w(px((vw - 48.0).clamp(320.0, 560.0)))
        .p_5()
        .gap_4()
        .rounded(px(22.))
        .bg(palette.modal_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(
                            div()
                                .size(px(36.))
                                .rounded_full()
                                .bg(palette.accent.opacity(if enabled { 0.20 } else { 0.10 }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(AppIcon::SlidersVertical)
                                        .small()
                                        .text_color(if enabled { palette.accent } else { palette.text_muted }),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(palette.text_primary)
                                        .child("Audio Equalizer"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(palette.text_muted)
                                        .child("Live 5-band DSP + Bass Boost"),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(
                            Switch::new("eq-modal-master-switch")
                                .checked(enabled)
                                .on_click(cx.listener(|this, next: &bool, _, cx| {
                                    this.set_eq_enabled(*next, cx);
                                })),
                        )
                        .child(
                            floating_icon_orb("eq-modal-close", AppIcon::X, 32.0, false, false, palette)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.eq_modal_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .children(EQ_PRESETS.iter().enumerate().map(|(ix, preset)| {
                    let is_cur = enabled && active_preset == preset.name;
                    let pname = preset.name;
                    div()
                        .id(("eq-preset", ix))
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .cursor_pointer()
                        .bg(if is_cur { palette.cta_bg } else { palette.pill_bg })
                        .border_1()
                        .border_color(if is_cur { palette.cta_bg } else { palette.subtle_border })
                        .hover(|s| if is_cur { s } else { s.bg(palette.card_hover_bg) })
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_cur { palette.cta_fg } else { palette.text_primary })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_eq_preset(pname, cx);
                        }))
                        .child(pname)
                })),
        )
        .child(
            v_flex()
                .w_full()
                .gap_2p5()
                .p_3p5()
                .rounded(px(16.))
                .bg(palette.card_bg)
                .border_1()
                .border_color(palette.subtle_border)
                .children((0..5).map(|b_ix| {
                    let gain = bands[b_ix];
                    let label = EQ_BAND_LABELS[b_ix];
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(52.))
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(label),
                        )
                        .child(
                            div()
                                .id(("eq-dec", b_ix))
                                .size(px(26.))
                                .rounded_full()
                                .bg(palette.pill_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|s| s.bg(palette.card_hover_bg))
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let cur = this.config.eq_bands_db[b_ix];
                                    this.set_eq_band(b_ix, cur - 1.5, cx);
                                }))
                                .child("−"),
                        )
                        .child(
                            h_flex()
                                .flex_1()
                                .gap_1()
                                .items_center()
                                .children(steps_db.iter().enumerate().map(|(s_ix, &step_val)| {
                                    let filled = if step_val == 0.0 {
                                        true
                                    } else if step_val > 0.0 {
                                        gain >= step_val - 1.0
                                    } else {
                                        gain <= step_val + 1.0
                                    };
                                    let bar_col = if !enabled {
                                        palette.pill_bg
                                    } else if step_val == 0.0 && gain.abs() < 1.5 {
                                        palette.text_primary
                                    } else if filled && step_val != 0.0 {
                                        palette.accent
                                    } else {
                                        palette.pill_bg
                                    };
                                    div()
                                        .id(("eq-seg", b_ix * 20 + s_ix))
                                        .flex_1()
                                        .h(px(if step_val == 0.0 { 14. } else { 10. }))
                                        .rounded_full()
                                        .bg(bar_col)
                                        .cursor_pointer()
                                        .hover(|s| s.bg(palette.active_ring))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.set_eq_band(b_ix, step_val, cx);
                                        }))
                                })),
                        )
                        .child(
                            div()
                                .id(("eq-inc", b_ix))
                                .size(px(26.))
                                .rounded_full()
                                .bg(palette.pill_bg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|s| s.bg(palette.card_hover_bg))
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let cur = this.config.eq_bands_db[b_ix];
                                    this.set_eq_band(b_ix, cur + 1.5, cx);
                                }))
                                .child("+"),
                        )
                        .child(
                            div()
                                .w(px(58.))
                                .text_right()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if enabled && gain.abs() >= 0.5 {
                                    palette.accent
                                } else {
                                    palette.text_muted
                                })
                                .child(format!("{gain:+.1} dB")),
                        )
                })),
        )
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .p_3p5()
                .rounded(px(16.))
                .bg(palette.card_bg)
                .border_1()
                .border_color(palette.subtle_border)
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Bass Boost"),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(palette.text_muted)
                                .child("Warm 85 Hz low-shelf punch"),
                        ),
                )
                .child(
                    h_flex()
                        .gap_1p5()
                        .children(boost_steps.iter().enumerate().map(|(ix, &val)| {
                            let pct = (val * 100.0).round() as u32;
                            let active = enabled && (bass_boost - val).abs() < 0.08;
                            div()
                                .id(("eq-bass", ix))
                                .px_2p5()
                                .py_1()
                                .rounded_full()
                                .cursor_pointer()
                                .bg(if active { palette.cta_bg } else { palette.pill_bg })
                                .border_1()
                                .border_color(if active { palette.cta_bg } else { palette.subtle_border })
                                .hover(|s| if active { s } else { s.bg(palette.card_hover_bg) })
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if active { palette.cta_fg } else { palette.text_primary })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_bass_boost(val, cx);
                                }))
                                .child(format!("{pct}%"))
                        })),
                ),
        )
}

fn render_timer_modal(
    app: &PulseMusicApp,
    vw: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let remaining = app.sleep_remaining_secs();
    let presets_mins: [u32; 6] = [5, 15, 30, 45, 60, 90];

    v_flex()
        .id("timer-modal-card")
        .w(px((vw - 48.0).clamp(320.0, 440.0)))
        .p_5()
        .gap_4()
        .rounded(px(22.))
        .bg(palette.modal_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(
                            div()
                                .size(px(36.))
                                .rounded_full()
                                .bg(palette.accent.opacity(if remaining.is_some() { 0.22 } else { 0.12 }))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(AppIcon::Timer)
                                        .small()
                                        .text_color(if remaining.is_some() {
                                            palette.accent
                                        } else {
                                            palette.text_primary
                                        }),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(palette.text_primary)
                                        .child("Sleep Timer"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(palette.text_muted)
                                        .child("Pause playback automatically when timer finishes"),
                                ),
                        ),
                )
                .child(
                    floating_icon_orb("timer-modal-close", AppIcon::X, 32.0, false, false, palette)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sleep_timer_modal_open = false;
                            cx.notify();
                        })),
                ),
        )
        .when_some(remaining, |this, secs| {
            let mm = secs / 60;
            let ss = secs % 60;
            this.child(
                h_flex()
                    .w_full()
                    .p_4()
                    .rounded(px(16.))
                    .bg(palette.card_bg)
                    .border_1()
                    .border_color(palette.accent.opacity(0.45))
                    .items_center()
                    .justify_between()
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.accent)
                                    .child("ACTIVE COUNTDOWN"),
                            )
                            .child(
                                div()
                                    .text_size(px(26.))
                                    .font_weight(FontWeight::EXTRA_BOLD)
                                    .text_color(palette.text_primary)
                                    .child(format!("{mm:02}:{ss:02}")),
                            ),
                    )
                    .child(
                        h_flex()
                            .id("timer-turn-off")
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(palette.pill_bg)
                            .border_1()
                            .border_color(palette.specular_border)
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.card_hover_bg))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.text_primary)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.set_sleep_timer(None, window, cx);
                            }))
                            .child("Turn Off"),
                    ),
            )
        })
        .child(
            h_flex()
                .w_full()
                .gap_2p5()
                .flex_wrap()
                .children(presets_mins.iter().enumerate().map(|(ix, &mins)| {
                    let is_active =
                        app.sleep_timer_total_mins == Some(mins) && remaining.is_some();
                    div()
                        .id(("timer-opt", ix))
                        .w(px(120.))
                        .py_3()
                        .rounded(px(14.))
                        .bg(if is_active { palette.cta_bg } else { palette.card_bg })
                        .border_1()
                        .border_color(if is_active {
                            palette.cta_bg
                        } else {
                            palette.subtle_border
                        })
                        .cursor_pointer()
                        .hover(|s| if is_active { s } else { s.bg(palette.card_hover_bg).border_color(palette.active_ring) })
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if is_active {
                            palette.cta_fg
                        } else {
                            palette.text_primary
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.set_sleep_timer(Some(mins), window, cx);
                            this.sleep_timer_modal_open = false;
                        }))
                        .child(format!("{mins} min"))
                })),
        )
}

fn detail_kv_row(label: &'static str, value: String, palette: GlassPalette) -> impl IntoElement {
    h_flex()
        .w_full()
        .py_2()
        .justify_between()
        .items_center()
        .gap_4()
        .border_t_1()
        .border_color(palette.subtle_border)
        .child(
            div()
                .text_size(px(12.5))
                .text_color(palette.text_muted)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .text_right()
                .truncate()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.text_primary)
                .child(value),
        )
}

fn render_details_modal(
    app: &PulseMusicApp,
    vw: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let Some(track) = app.current_track().cloned() else {
        return div().into_any_element();
    };
    let dur_text = if app.audio_snapshot.duration_secs > 0.0 {
        format_duration(app.audio_snapshot.duration_secs)
    } else {
        track.duration.clone().unwrap_or_else(|| "--:--".to_string())
    };
    let is_liked = track.like_status.as_deref() == Some("LIKE") || app.is_track_liked(&track.video_id);
    let artist_refs: Vec<ArtistRef> = track
        .artists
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
        .collect();
    let album_opt = track.album.clone();
    let vid_like = track.video_id.clone();

    v_flex()
        .id("details-modal-card")
        .w(px((vw - 48.0).clamp(340.0, 560.0)))
        .max_h(px(640.))
        .p_5()
        .gap_4()
        .rounded(px(22.))
        .bg(palette.modal_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_3()
                        .child(cover_art(track.thumbnail_url.as_deref(), 54.0, 12.0, palette))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(16.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(palette.text_primary)
                                        .child(track.title.clone()),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(track.artist_line()),
                                ),
                        ),
                )
                .child(
                    floating_icon_orb("details-modal-close", AppIcon::X, 32.0, false, false, palette)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.details_modal_open = false;
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .id("details-modal-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .gap_4()
                .child(
                    v_flex()
                        .w_full()
                        .p_4()
                        .rounded(px(16.))
                        .bg(palette.card_bg)
                        .border_1()
                        .border_color(palette.subtle_border)
                        .child(
                            div()
                                .pb_2()
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Song Details"),
                        )
                        .child(detail_kv_row("Title", track.title.clone(), palette))
                        .child(detail_kv_row("Artists", track.artist_line(), palette))
                        .when_some(album_opt.clone(), |this, alb| {
                            this.child(detail_kv_row("Album", alb.name, palette))
                        })
                        .child(detail_kv_row("Duration", dur_text, palette))
                        .child(
                            h_flex()
                                .pt_3()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    h_flex()
                                        .id("details-like-pill")
                                        .px_3p5()
                                        .py_1p5()
                                        .gap_1p5()
                                        .items_center()
                                        .rounded_full()
                                        .bg(if is_liked { palette.cta_bg } else { palette.pill_bg })
                                        .border_1()
                                        .border_color(if is_liked {
                                            palette.cta_bg
                                        } else {
                                            palette.specular_border
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.toggle_like_track(vid_like.clone(), window, cx);
                                        }))
                                        .child(
                                            Icon::new(AppIcon::Heart).xsmall().text_color(
                                                if is_liked { palette.cta_fg } else { palette.text_primary },
                                            ),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(if is_liked {
                                                    palette.cta_fg
                                                } else {
                                                    palette.text_primary
                                                })
                                                .child(if is_liked { "Liked" } else { "Like Track" }),
                                        ),
                                )
                                .when_some(
                                    album_opt.and_then(|a| a.id.filter(|id| !id.is_empty())),
                                    |this, alb_id| {
                                        this.child(
                                            h_flex()
                                                .id("details-view-album")
                                                .px_3p5()
                                                .py_1p5()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_full()
                                                .bg(palette.pill_bg)
                                                .border_1()
                                                .border_color(palette.specular_border)
                                                .cursor_pointer()
                                                .hover(|s| s.bg(palette.card_hover_bg))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.details_modal_open = false;
                                                    this.navigate(
                                                        crate::app_state::Route::Album(alb_id.clone()),
                                                        window,
                                                        cx,
                                                    );
                                                }))
                                                .child(Icon::new(AppIcon::DiscAlbum).xsmall().text_color(palette.text_primary))
                                                .child(
                                                    div()
                                                        .text_size(px(12.5))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(palette.text_primary)
                                                        .child("View Album"),
                                                ),
                                        )
                                    },
                                ),
                        ),
                )
                .when(!artist_refs.is_empty(), |this| {
                    this.child(
                        v_flex()
                            .w_full()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text_primary)
                                    .child("Artists"),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .flex_wrap()
                                    .children(artist_refs.iter().cloned().enumerate().map(|(ix, art)| {
                                        let is_selected = app
                                            .details_selected_artist
                                            .as_ref()
                                            .map(|sel| {
                                                sel.id.is_some() && sel.id == art.id
                                                    || sel.name.eq_ignore_ascii_case(&art.name)
                                            })
                                            .unwrap_or(ix == 0);
                                        let a_click = art.clone();
                                        h_flex()
                                            .id(("details-artist-pill", ix))
                                            .px_3p5()
                                            .py_1p5()
                                            .gap_1p5()
                                            .items_center()
                                            .rounded_full()
                                            .bg(if is_selected {
                                                palette.cta_bg
                                            } else {
                                                palette.pill_bg
                                            })
                                            .border_1()
                                            .border_color(if is_selected {
                                                palette.cta_bg
                                            } else {
                                                palette.specular_border
                                            })
                                            .cursor_pointer()
                                            .hover(|s| {
                                                s.bg(if is_selected {
                                                    palette.cta_bg
                                                } else {
                                                    palette.card_hover_bg
                                                })
                                                .border_color(palette.active_ring)
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.select_details_artist(a_click.clone(), cx);
                                            }))
                                            .child(Icon::new(AppIcon::User).xsmall().text_color(
                                                if is_selected {
                                                    palette.cta_fg
                                                } else {
                                                    palette.accent
                                                },
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(if is_selected {
                                                        palette.cta_fg
                                                    } else {
                                                        palette.text_primary
                                                    })
                                                    .child(art.name),
                                            )
                                    })),
                            ),
                    )
                })
                .when(
                    app.details_artist_loading
                        || app.details_artist_info.is_some()
                        || app.details_selected_artist.is_some(),
                    |this| {
                        this.child(if app.details_artist_loading {
                            h_flex()
                                .p_4()
                                .gap_2p5()
                                .items_center()
                                .rounded(px(16.))
                                .bg(palette.card_bg)
                                .child(Spinner::new().xsmall().color(palette.accent))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(palette.text_muted)
                                        .child("Loading artist details..."),
                                )
                                .into_any_element()
                        } else if let Some(info) = &app.details_artist_info {
                            let desc = info
                                .description
                                .as_deref()
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(|s| truncate_words(s, 360))
                                .unwrap_or_else(|| "Biography unavailable.".to_string());
                            let profile_ref = ArtistRef {
                                name: info.name.clone(),
                                id: Some(info.channel_id.clone()),
                            };
                            v_flex()
                                .w_full()
                                .p_4()
                                .gap_2()
                                .rounded(px(16.))
                                .bg(palette.card_bg)
                                .border_1()
                                .border_color(palette.subtle_border)
                                .child(
                                    h_flex()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(palette.text_primary)
                                                .child(format!("About {}", info.name)),
                                        )
                                        .child(
                                            h_flex()
                                                .id("details-open-artist-profile")
                                                .px_3()
                                                .py_1()
                                                .gap_1p5()
                                                .items_center()
                                                .rounded_full()
                                                .bg(palette.cta_bg)
                                                .cursor_pointer()
                                                .hover(|s| s.opacity(0.9))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.details_modal_open = false;
                                                    this.open_artist_ref(
                                                        profile_ref.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                }))
                                                .child(
                                                    div()
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(palette.cta_fg)
                                                        .child("Profile"),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .line_height(px(18.))
                                        .text_color(palette.text_muted)
                                        .child(desc),
                                )
                                .into_any_element()
                        } else if let Some(sel) = app.details_selected_artist.clone() {
                            v_flex()
                                .w_full()
                                .p_4()
                                .gap_2()
                                .rounded(px(16.))
                                .bg(palette.card_bg)
                                .border_1()
                                .border_color(palette.subtle_border)
                                .child(
                                    h_flex()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(palette.text_primary)
                                                .child(sel.name.clone()),
                                        )
                                        .child(
                                            h_flex()
                                                .id("details-open-fallback-profile")
                                                .px_3()
                                                .py_1()
                                                .items_center()
                                                .rounded_full()
                                                .bg(palette.cta_bg)
                                                .cursor_pointer()
                                                .hover(|s| s.opacity(0.9))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.details_modal_open = false;
                                                    this.open_artist_ref(sel.clone(), window, cx);
                                                }))
                                                .child(
                                                    div()
                                                        .text_size(px(12.))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(palette.cta_fg)
                                                        .child("Profile"),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(palette.text_muted)
                                        .child("Biography unavailable."),
                                )
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        })
                    },
                ),
        )
        .into_any_element()
}

fn render_update_modal(
    app: &mut PulseMusicApp,
    vw: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let version = match &app.update_state {
        crate::services::updater::DesktopUpdateState::ReadyToInstall { info, .. } => {
            info.version.clone()
        }
        _ => String::new(),
    };
    let is_playing = app.audio_snapshot.is_playing;
    let body_text = if is_playing {
        format!("Resona v{version} is ready. Install and restart now? Playback will pause.")
    } else {
        format!("Resona v{version} is downloaded and ready to install.")
    };

    v_flex()
        .id("resona-update-modal")
        .w(px((vw - 48.0).clamp(320.0, 440.0)))
        .p_6()
        .gap_4()
        .rounded(px(22.))
        .bg(palette.window_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .text_size(px(19.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child(format!("Update Ready: v{version}")),
        )
        .child(
            div()
                .text_size(px(13.5))
                .line_height(px(20.))
                .text_color(palette.text_muted)
                .child(body_text),
        )
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .gap_2p5()
                .child(
                    h_flex()
                        .id("upd-modal-later")
                        .px_4()
                        .py_2()
                        .rounded_full()
                        .bg(palette.pill_bg)
                        .border_1()
                        .border_color(palette.subtle_border)
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dismiss_update_prompt(cx);
                        }))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Later"),
                        ),
                )
                .child(
                    h_flex()
                        .id("upd-modal-install")
                        .px_4()
                        .py_2()
                        .rounded_full()
                        .bg(palette.cta_bg)
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.install_ready_update(window, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.cta_fg)
                                .child("Install & Restart"),
                        ),
                ),
        )
        .into_any_element()
}
