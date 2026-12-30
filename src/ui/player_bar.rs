use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    base::{Spring, spring},
    component::{
        ActiveTheme as _, Icon, Sizable, h_flex,
        spinner::Spinner,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use crate::{
    app_state::{PulseMusicApp, RightDrawerTab, Route},
    ui::{components::cover_art, theme::GlassPalette},
};

#[derive(IntoElement)]
struct AnimatedProgressFill {
    width_px: f32,
    fill: Hsla,
}

impl RenderOnce for AnimatedProgressFill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let w = spring(
            "mini-progress-fill-w",
            self.width_px,
            Spring::new(Duration::from_millis(160))
                .with_damping(0.92)
                .with_epsilon(0.15),
            window,
            cx,
        );
        div()
            .h_full()
            .w(px(w.clamp(0.0, 132.0)))
            .rounded_full()
            .bg(self.fill)
    }
}

#[derive(IntoElement)]
struct AnimatedExpandOrb {
    expanded: bool,
    is_playing: bool,
    palette: GlassPalette,
}

impl RenderOnce for AnimatedExpandOrb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered_state = window.use_keyed_state("player-expand-hover", cx, |_, _| false);
        let hovered = *hovered_state.read(cx);
        let active_or_hovered = self.expanded || hovered;

        let orb_size = spring(
            "player-expand-orb-size",
            if active_or_hovered { 34.0f32 } else { 30.0f32 },
            Spring::new(Duration::from_millis(220))
                .with_damping(0.82)
                .with_epsilon(0.1),
            window,
            cx,
        );
        let ring_t = spring(
            "player-expand-orb-ring",
            if self.expanded {
                1.0f32
            } else if hovered {
                0.75f32
            } else {
                0.0f32
            },
            cx.theme().motion_tokens().spring_control,
            window,
            cx,
        );

        let icon = if self.expanded {
            AppIcon::Minimize2
        } else {
            AppIcon::Maximize2
        };
        let icon_tint = if self.expanded || hovered {
            self.palette.accent
        } else {
            self.palette.text_muted
        };
        let pill_bg = if self.expanded {
            self.palette.accent.opacity(0.20 * ring_t.clamp(0.0, 1.0))
        } else {
            self.palette.pill_bg.opacity((0.85 * ring_t).clamp(0.0, 1.0))
        };
        let border_col = self.palette.accent.opacity((0.68 * ring_t).clamp(0.0, 0.85));

        let orb = div()
            .id("player-expand-orb-inner")
            .relative()
            .size(px(orb_size.clamp(28.0, 36.0)))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(pill_bg)
            .border_1()
            .border_color(border_col)
            .when(self.is_playing && !self.expanded && !hovered, |this| {
                let ring_col = self.palette.accent;
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .border_1()
                        .border_color(ring_col)
                        .with_animation(
                            "expand-orb-breath",
                            Animation::new(Duration::from_millis(2400))
                                .repeat()
                                .with_easing(pulsating_between(0.12, 0.42)),
                            |el, alpha| el.opacity(alpha),
                        ),
                )
            })
            .child(Icon::new(icon).xsmall().text_color(icon_tint));

        div()
            .id("player-expand-hover-target")
            .size(px(34.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_hover(move |is_hov, _, cx| {
                hovered_state.update(cx, |v, cx| {
                    if *v != *is_hov {
                        *v = *is_hov;
                        cx.notify();
                    }
                });
            })
            .child(orb)
    }
}

fn mini_ctrl_btn(
    id: &'static str,
    icon: AppIcon,
    tint: Hsla,
    palette: GlassPalette,
) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(30.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(palette.pill_bg))
        .child(Icon::new(icon).xsmall().text_color(tint))
}

pub fn render(
    app: &mut PulseMusicApp,
    viewport_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let compact_dock = viewport_width < 920.0;
    let track = app.current_track().cloned();
    let snap = &app.audio_snapshot;
    let progress = if snap.duration_secs > 0.0 {
        (snap.position_secs / snap.duration_secs).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let now_playing_capsule = h_flex()
        .id("floating-now-playing-capsule")
        .w(px(if compact_dock { 340. } else { 380. }))
        .h(px(62.))
        .px_3()
        .gap_3()
        .items_center()
        .justify_between()
        .rounded(px(22.))
        .bg(palette.dock_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .occlude()
        .child(
            h_flex()
                .id("player-capsule-open-stage")
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2p5()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    if this.route == Route::NowPlaying {
                        this.collapse_now_playing(window, cx);
                    } else {
                        this.expand_now_playing(window, cx);
                    }
                }))
                .child(cover_art(
                    track.as_ref().and_then(|t| t.thumbnail_url.as_deref()),
                    42.0,
                    11.0,
                    palette,
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child(
                                    track
                                        .as_ref()
                                        .map(|t| t.title.clone())
                                        .unwrap_or_else(|| "Ready to play".into()),
                                ),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.5))
                                .text_color(palette.text_muted)
                                .child(
                                    track
                                        .as_ref()
                                        .map(|t| t.artist_line())
                                        .unwrap_or_else(|| "Select any song".into()),
                                ),
                        )
                        .child(
                            div()
                                .w(px(132.))
                                .h(px(2.5))
                                .rounded_full()
                                .bg(palette.subtle_border)
                                .overflow_hidden()
                                .child(AnimatedProgressFill {
                                    width_px: 132.0 * progress,
                                    fill: palette.cta_bg,
                                }),
                        ),
                ),
        )
        .child(
            h_flex()
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .child(
                    mini_ctrl_btn("player-prev", AppIcon::SkipBack, palette.text_muted, palette)
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.play_previous(cx);
                        })),
                )
                .child(if snap.is_loading {
                    div()
                        .size(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(palette.cta_bg)
                        .child(Spinner::new().small().color(palette.cta_fg))
                        .into_any_element()
                } else {
                    let play_btn = div()
                        .id("player-play-pause")
                        .size(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(palette.cta_bg)
                        .border_1()
                        .border_color(if snap.is_playing {
                            palette.accent.opacity(0.55)
                        } else {
                            hsla(0., 0., 0., 0.)
                        })
                        .shadow_md()
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.90))
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_play_pause(cx);
                        }))
                        .child(
                            Icon::new(if snap.is_playing {
                                AppIcon::Pause
                            } else {
                                AppIcon::Play
                            })
                            .small()
                            .text_color(palette.cta_fg),
                        );

                    if snap.is_playing {
                        play_btn
                            .with_animation(
                                "mini-play-pulse",
                                Animation::new(Duration::from_millis(1800))
                                    .repeat()
                                    .with_easing(pulsating_between(0.86, 1.0)),
                                |el, alpha| el.opacity(alpha),
                            )
                            .into_any_element()
                    } else {
                        play_btn.into_any_element()
                    }
                })
                .child(
                    mini_ctrl_btn("player-next", AppIcon::SkipForward, palette.text_muted, palette)
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.play_next(cx);
                        })),
                )
                .child(
                    mini_ctrl_btn(
                        "player-eq-btn",
                        AppIcon::SlidersVertical,
                        if app.config.eq_enabled {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.close_volume_popover(cx);
                        this.eq_modal_open = true;
                        this.sleep_timer_modal_open = false;
                        this.details_modal_open = false;
                        cx.notify();
                    })),
                )
                .child(
                    mini_ctrl_btn(
                        "player-timer-btn",
                        AppIcon::Timer,
                        if app.sleep_timer_end.is_some() {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.close_volume_popover(cx);
                        this.sleep_timer_modal_open = true;
                        this.eq_modal_open = false;
                        this.details_modal_open = false;
                        cx.notify();
                    })),
                )
                .child(
                    mini_ctrl_btn(
                        "player-queue-btn",
                        AppIcon::ListMusic,
                        if app.right_drawer_open {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.close_volume_popover(cx);
                        this.right_drawer_open = !this.right_drawer_open;
                        if this.right_drawer_open {
                            this.right_drawer_tab = RightDrawerTab::Queue;
                        }
                        cx.notify();
                    })),
                )
                .child(
                    div()
                        .id("player-expand-btn")
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            if this.route == Route::NowPlaying {
                                this.collapse_now_playing(window, cx);
                            } else {
                                this.expand_now_playing(window, cx);
                            }
                        }))
                        .child(AnimatedExpandOrb {
                            expanded: app.route == Route::NowPlaying,
                            is_playing: snap.is_playing && track.is_some(),
                            palette,
                        }),
                )
                .child({
                    let vol_pct = if app.muted {
                        0
                    } else {
                        (app.config.volume * 100.0).round() as u32
                    };
                    let vol_ratio = if app.muted {
                        0.0
                    } else {
                        app.config.volume.clamp(0.0, 1.0)
                    };
                    let show_vol_popover = app.volume_popover_open
                        && !app.title_search_open
                        && !app.right_drawer_open;
                    let vol_icon = if app.muted || vol_pct == 0 {
                        AppIcon::VolumeX
                    } else if vol_pct < 45 {
                        AppIcon::Volume1
                    } else {
                        AppIcon::Volume2
                    };
                    let track_bounds_cell = app.volume_track_bounds.clone();
                    let popover_bg = if palette.is_dark {
                        hsla(226. / 360., 0.28, 0.085, 0.96)
                    } else {
                        hsla(220. / 360., 0.22, 0.98, 0.97)
                    };
                    const TRACK_H: f32 = 136.0;
                    const THUMB_SZ: f32 = 16.0;
                    let thumb_render_sz = if app.volume_dragging { 18.0 } else { THUMB_SZ };

                    div()
                        .id("player-vol-dock")
                        .relative()
                        .on_hover(cx.listener(|this, is_hov: &bool, _, cx| {
                            this.set_volume_hover(0, *is_hov, cx);
                        }))
                        .on_scroll(cx.listener(|this, ev: &ScrollEvent, window, cx| {
                            cx.stop_propagation();
                            let dy = ev.delta.pixel_delta(px(20.)).y.as_f32();
                            if dy.abs() > 0.1 {
                                let step = if dy > 0.0 { 0.05 } else { -0.05 };
                                this.adjust_volume_delta(step, window, cx);
                            }
                        }))
                        .child(
                            mini_ctrl_btn(
                                "player-vol-btn",
                                vol_icon,
                                if show_vol_popover || app.muted {
                                    palette.accent
                                } else {
                                    palette.text_muted
                                },
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.toggle_mute(window, cx);
                            })),
                        )
                        // Non-occluding hover bridge between player-vol-btn and the floating card
                        .when(show_vol_popover, |this| {
                            this.child(
                                div()
                                    .id("volume-hover-bridge")
                                    .absolute()
                                    .bottom(px(28.))
                                    .right(px(-9.))
                                    .w(px(48.))
                                    .h(px(22.))
                                    .on_hover(cx.listener(|this, is_hov: &bool, _, cx| {
                                        this.set_volume_hover(1, *is_hov, cx);
                                    })),
                            )
                            .child(
                                // Occluding floating card has on_hover directly on itself (never
                                // shadowed by an inner occluding child) so hover stays locked over
                                // the entire vertical bar.
                                v_flex()
                                    .id("volume-popover-card")
                                    .absolute()
                                    .bottom(px(44.))
                                    .right(px(-9.))
                                    .w(px(48.))
                                    .py_3()
                                    .gap_2p5()
                                    .items_center()
                                    .rounded(px(24.))
                                    .bg(popover_bg)
                                    .border_1()
                                    .border_color(palette.specular_border)
                                    .shadow_2xl()
                                    .occlude()
                                    .on_hover(cx.listener(|this, is_hov: &bool, _, cx| {
                                        this.set_volume_hover(2, *is_hov, cx);
                                    }))
                                    .on_scroll(cx.listener(|this, ev: &ScrollEvent, window, cx| {
                                        cx.stop_propagation();
                                        let dy = ev.delta.pixel_delta(px(20.)).y.as_f32();
                                        if dy.abs() > 0.1 {
                                            let step = if dy > 0.0 { 0.05 } else { -0.05 };
                                            this.adjust_volume_delta(step, window, cx);
                                        }
                                    }))
                                    .on_click(|_, _, cx| cx.stop_propagation())
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(if app.muted {
                                                palette.accent
                                            } else {
                                                palette.text_primary
                                            })
                                            .child(if app.muted {
                                                "0%".to_string()
                                            } else {
                                                format!("{vol_pct}%")
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id("volume-track-hit")
                                            .relative()
                                            .w(px(32.))
                                            .h(px(TRACK_H))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                                                    cx.stop_propagation();
                                                    this.set_volume_dragging(true, cx);
                                                    this.set_volume_from_cursor_y(
                                                        ev.position.y,
                                                        false,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )
                                            .on_mouse_up(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.set_volume_dragging(false, cx);
                                                }),
                                            )
                                            .child(
                                                canvas(
                                                    move |bounds, _, _| {
                                                        track_bounds_cell.set(Some(bounds));
                                                    },
                                                    |_, _, _, _| {},
                                                )
                                                .absolute()
                                                .inset_0(),
                                            )
                                            // Centered vertical track groove
                                            .child(
                                                div()
                                                    .relative()
                                                    .w(px(6.))
                                                    .h(px(TRACK_H))
                                                    .rounded_full()
                                                    .bg(palette.pill_bg)
                                                    .overflow_hidden()
                                                    .child(
                                                        div()
                                                            .absolute()
                                                            .bottom_0()
                                                            .left_0()
                                                            .right_0()
                                                            .h(px(if vol_ratio <= 0.001 {
                                                                0.0
                                                            } else {
                                                                THUMB_SZ * 0.5
                                                                    + (TRACK_H - THUMB_SZ) * vol_ratio
                                                            }))
                                                            .rounded_full()
                                                            .bg(palette.accent),
                                                    ),
                                            )
                                            // Crisp centered grab knob
                                            .child(
                                                div()
                                                    .absolute()
                                                    .left(px((32.0 - thumb_render_sz) * 0.5))
                                                    .bottom(px(
                                                        (TRACK_H - THUMB_SZ) * vol_ratio
                                                            - (thumb_render_sz - THUMB_SZ) * 0.5,
                                                    ))
                                                    .size(px(thumb_render_sz))
                                                    .rounded_full()
                                                    .bg(hsla(0., 0., 1., 1.0))
                                                    .border_2()
                                                    .border_color(palette.accent)
                                                    .shadow_md(),
                                            ),
                                    )
                                    .with_animation(
                                        "vol-popover-in",
                                        Animation::new(Duration::from_millis(140))
                                            .with_easing(ease_out_quint()),
                                        |el, d| el.opacity(0.2 + 0.8 * d),
                                    ),
                            )
                        })
                }),
        );

    let show_capsule = (track.is_some() || snap.is_loading) && app.route != Route::NowPlaying;

    if !show_capsule {
        div().into_any_element()
    } else {
        h_flex()
            .w_full()
            .items_center()
            .justify_center()
            .px_6()
            .pb_4()
            .child(now_playing_capsule)
            .into_any_element()
    }
}
