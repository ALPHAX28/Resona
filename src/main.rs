#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{borrow::Cow, time::Duration};

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{
        Icon, Sizable, TitleBar, h_flex,
        scroll::ScrollableElement,
        v_flex, window_corner_radii,
    },
    prelude::FluentBuilder as _,
    *,
};

mod app_state;
mod models;
mod services;
mod ui;

use app_state::{PulseMusicApp, Route, RouteTransition};
use services::http_client_impl::ReqwestHttpClient;
use ui::theme::GlassPalette;

actions!(
    resona,
    [ToggleCommandPalette, TogglePlayPause, NavBack, NavForward]
);

struct ResonaAssets;

impl AssetSource for ResonaAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "brand/logo.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/logo.png"))));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

impl Render for PulseMusicApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = GlassPalette::from_app(self.active_accent, self.config.backdrop, cx);
        let radii = window_corner_radii(window, cx);
        let vw = window.viewport_size().width.as_f32();
        let compact_viewport = vw < 860.0;
        let content_width = (vw - 72.0).max(360.0);

        let page_el: AnyElement = match &self.route {
            Route::Home => ui::pages::home::render(self, vw, content_width, cx).into_any_element(),
            Route::Explore => ui::pages::explore::render_explore(self, content_width, cx).into_any_element(),
            Route::MoodPlaylists { title, .. } => {
                let t = title.clone();
                ui::pages::explore::render_mood_playlists(self, t, content_width, cx).into_any_element()
            }
            Route::Search => ui::pages::search::render(self, content_width, cx).into_any_element(),
            Route::Album(_) => ui::pages::album::render(self, vw, content_width, cx).into_any_element(),
            Route::Artist(_) => ui::pages::artist::render(self, vw, content_width, cx).into_any_element(),
            Route::Playlist(_) => ui::pages::playlist::render(self, vw, content_width, cx).into_any_element(),
            Route::Podcast(_) => ui::pages::podcast::render(self, vw, cx).into_any_element(),
            Route::Library => ui::pages::library::render(self, content_width, cx).into_any_element(),
            Route::NowPlaying => ui::pages::now_playing::render(self, compact_viewport, cx).into_any_element(),
            Route::Settings => ui::pages::settings::render(self, cx).into_any_element(),
        };

        let uses_canvas_bg = matches!(
            self.route,
            Route::Home | Route::Album(_) | Route::Artist(_) | Route::Playlist(_) | Route::Podcast(_)
        );
        let needs_top_clearance = !uses_canvas_bg && self.route != Route::NowPlaying;
        let show_mini_capsule =
            (self.current_track().is_some() || self.audio_snapshot.is_loading) && self.route != Route::NowPlaying;
        let bottom_clearance = if show_mini_capsule { 96. } else { 36. };

        let center_scroll = v_flex()
            .id("main-route-scroll")
            .size_full()
            .min_w_0()
            .when(uses_canvas_bg, |this| this.bg(palette.canvas_obsidian))
            .track_scroll(&self.page_scroll)
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .when(needs_top_clearance, |this| this.pt(px(86.)).px_8())
            .pb(px(bottom_clearance))
            .when_some(self.playback_error.clone(), |this, err| {
                this.child(
                    div()
                        .w_full()
                        .px_8()
                        .when(!needs_top_clearance, |d| d.pt(px(76.)))
                        .child(
                            h_flex()
                                .w_full()
                                .min_w_0()
                                .mb_3()
                                .px_4()
                                .py_3()
                                .gap_3()
                                .items_center()
                                .justify_between()
                                .rounded(px(14.))
                                .bg(hsla(4. / 360., 0.76, 0.48, 0.24))
                                .border_1()
                                .border_color(hsla(4. / 360., 0.76, 0.52, 0.55))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(13.))
                                        .text_color(palette.text_primary)
                                        .child(format!("Playback issue: {err}")),
                                )
                                .child(
                                    div()
                                        .id("dismiss-pb-err")
                                        .size(px(28.))
                                        .rounded_full()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(palette.pill_bg))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.playback_error = None;
                                            cx.notify();
                                        }))
                                        .child(Icon::new(AppIcon::X).xsmall()),
                                ),
                        ),
                )
            })
            .child({
                let route_tx = self.route_transition;
                let anim_ms = match route_tx {
                    RouteTransition::ExpandPlayer => 280u64,
                    RouteTransition::CollapsePlayer => 240u64,
                    RouteTransition::Back => 220u64,
                    RouteTransition::Fade => 210u64,
                };
                div()
                    .w_full()
                    .min_w_0()
                    .with_animation(
                        ("route-enter", self.route_epoch),
                        Animation::new(Duration::from_millis(anim_ms)).with_easing(ease_out_quint()),
                        move |el, d| match route_tx {
                            RouteTransition::ExpandPlayer => el
                                .opacity(0.18 + 0.82 * d)
                                .mt(px((1.0 - d) * 44.0))
                                .ml(px((1.0 - d) * 32.0)),
                            RouteTransition::CollapsePlayer => el
                                .opacity(0.28 + 0.72 * d)
                                .mt(px((1.0 - d) * -26.0))
                                .ml(px((1.0 - d) * -18.0)),
                            RouteTransition::Back => {
                                el.opacity(0.30 + 0.70 * d).ml(px((1.0 - d) * -28.0))
                            }
                            RouteTransition::Fade => {
                                el.opacity(0.35 + 0.65 * d).mt(px((1.0 - d) * 10.0))
                            }
                        },
                    )
                    .child(page_el)
            });

        let app_entity = cx.entity().clone();
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus_handle)
            .when(self.volume_dragging, |this| {
                let entity_move = app_entity.clone();
                let entity_up = app_entity.clone();
                this.child(
                    div().absolute().size_0().child(canvas(
                        |_, _, _| {},
                        move |_, _, window, _| {
                            let entity_move = entity_move.clone();
                            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                                if phase.capture() {
                                    let _ = entity_move.update(cx, |app, cx| {
                                        if app.volume_dragging {
                                            app.set_volume_from_cursor_y(
                                                ev.position.y,
                                                false,
                                                window,
                                                cx,
                                            );
                                        }
                                    });
                                }
                            });
                            let entity_up = entity_up.clone();
                            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                                if phase.capture() && ev.button == MouseButton::Left {
                                    let _ = entity_up.update(cx, |app, cx| {
                                        if app.volume_dragging {
                                            app.set_volume_dragging(false, cx);
                                        }
                                    });
                                }
                            });
                        },
                    )),
                )
            })
            .rounded_tl(radii.top_left)
            .rounded_tr(radii.top_right)
            .rounded_bl(radii.bottom_left)
            .rounded_br(radii.bottom_right)
            .bg(palette.window_bg)
            .text_color(palette.text_primary)
            .on_action(cx.listener(|this, _: &ToggleCommandPalette, window, cx| {
                this.toggle_command_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &TogglePlayPause, _, cx| {
                this.toggle_play_pause(cx);
            }))
            .on_action(cx.listener(|this, _: &NavBack, window, cx| {
                this.go_back(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NavForward, window, cx| {
                this.go_forward(window, cx);
            }))
            // Layer 1: Full-bleed Gaussian-blurred active album ambient glow
            .when_some(self.blurred_cover.clone(), |this, blurred| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(palette.ambient_opacity)
                        .child(
                            img(ImageSource::Render(blurred))
                                .size_full()
                                .object_fit(ObjectFit::Cover),
                        ),
                )
            })
            // Layer 2: Ambient surface wash (deep obsidian in dark mode, clean alabaster in light mode)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(linear_gradient(
                        170.,
                        linear_color_stop(
                            palette.accent.opacity(if palette.is_dark { 0.08 } else { 0.04 }),
                            0.0,
                        ),
                        linear_color_stop(
                            if palette.is_dark {
                                palette.window_bg.opacity(0.88)
                            } else {
                                palette.window_bg
                            },
                            0.72,
                        ),
                    )),
            )
            // Layer 3: Full-bleed edge-to-edge scrollable stage
            .child(
                div()
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .child(center_scroll)
                    .vertical_scrollbar(&self.page_scroll),
            )
            // Search Scrim: sits between page content and floating bars so the full viewport dims with no y=72 seam
            .when(self.title_search_open, |this| {
                this.child(
                    div()
                        .id("title-search-scrim")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .bg(hsla(0., 0., 0., if palette.is_dark { 0.44 } else { 0.18 }))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_search_overlays(window, cx);
                        }))
                        .with_animation(
                            "title-search-scrim-fade",
                            Animation::new(Duration::from_millis(150))
                                .with_easing(ease_out_quint()),
                            |el, d| el.opacity(d),
                        ),
                )
            })
            // Layer 4a: Floating 72px header
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .child(ui::title_bar::render(self, window, cx)),
            )
            // Layer 4b: Floating bottom dual-capsule dock
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .child(ui::player_bar::render(self, vw, cx)),
            )
            // Layer 5a: On-demand slide-over frosted Queue / Lyrics / Related drawer
            .when(self.right_drawer_open && !self.title_search_open, |this| {
                this.child(
                    div()
                        .id("slide-drawer-scrim")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .bg(hsla(0., 0., 0., if palette.is_dark { 0.30 } else { 0.14 }))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.right_drawer_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .id("slide-drawer-panel")
                                .absolute()
                                .top(px(80.))
                                .bottom(px(96.))
                                .right(px(20.))
                                .w(px(380.))
                                .max_w(px((vw - 36.0).max(280.0)))
                                .occlude()
                                .on_click(|_, _, cx| cx.stop_propagation())
                                .child(ui::right_drawer::render(self, cx))
                                .with_animation(
                                    "drawer-panel-slide",
                                    Animation::new(Duration::from_millis(240))
                                        .with_easing(ease_out_quint()),
                                    |el, d| el.right(px(-36.0 + 56.0 * d)).opacity(0.2 + 0.8 * d),
                                ),
                        )
                        .with_animation(
                            "drawer-scrim-fade",
                            Animation::new(Duration::from_millis(180))
                                .with_easing(ease_out_quint()),
                            |el, d| el.opacity(d),
                        ),
                )
            })
            // Layer 5b: Unified TitleBar Spotlight popover (Recent Searches + Quick Jump when empty, live results when typing)
            .when(self.title_search_open, |this| {
                let query = self.search_input.read(cx).value().to_string();
                let show_live = !query.trim().is_empty();
                let recent: Vec<String> = self
                    .config
                    .recent_searches
                    .iter()
                    .take(6)
                    .cloned()
                    .collect();
                let recent_count = recent.len();
                let quick_dests = ui::components::quick_jump_destinations();
                let sel_nav = self.search_nav_index;
                let header_hint = if show_live {
                    "Instant Matches · ↑↓ to navigate · Enter to open"
                } else {
                    "Quick Jump & Recent Searches · ↑↓ to navigate · Enter to open"
                };

                this.child(
                    div()
                        .absolute()
                        .top(px(76.))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(
                            v_flex()
                                .id("title-search-popover")
                                .w(px(ui::title_bar::expanded_search_width(vw)))
                                .max_w(px((vw - 32.0).max(280.0)))
                                .p_4()
                                .gap_3()
                                .rounded(px(22.))
                                .bg(palette.modal_bg)
                                .border_1()
                                .border_color(palette.specular_border)
                                .shadow_2xl()
                                .occlude()
                                .on_click(|_, _, cx| cx.stop_propagation())
                                .child(
                                    h_flex()
                                        .items_center()
                                        .px_2()
                                        .child(
                                            div()
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.text_muted)
                                                .child(header_hint),
                                        ),
                                )
                                .child(
                                    v_flex()
                                        .id("title-search-scroll")
                                        .max_h(px(520.))
                                        .overflow_y_scrollbar()
                                        .gap_3p5()
                                        .map(|el| {
                                            if show_live {
                                                el.child(ui::components::render_live_search_results(
                                                    "tb-live",
                                                    query,
                                                    self,
                                                    palette,
                                                    cx,
                                                ))
                                            } else {
                                                el.when(!recent.is_empty(), |box_el| {
                                                    box_el.child(
                                                        v_flex()
                                                            .gap_2()
                                                            .child(
                                                                h_flex()
                                                                    .items_center()
                                                                    .justify_between()
                                                                    .px_2()
                                                                    .child(
                                                                        div()
                                                                            .text_size(px(11.))
                                                                            .font_weight(FontWeight::BOLD)
                                                                            .text_color(palette.text_muted)
                                                                            .child("RECENT SEARCHES"),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .id("title-recent-clear")
                                                                            .px_2p5()
                                                                            .py_0p5()
                                                                            .rounded_full()
                                                                            .cursor_pointer()
                                                                            .hover(|s| s.bg(palette.pill_bg))
                                                                            .text_size(px(11.5))
                                                                            .font_weight(FontWeight::SEMIBOLD)
                                                                            .text_color(palette.text_muted)
                                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                                cx.stop_propagation();
                                                                                this.clear_recent_searches(cx);
                                                                            }))
                                                                            .child("Clear All"),
                                                                    ),
                                                            )
                                                            .child(
                                                                h_flex().gap_2().flex_wrap().children(
                                                                    recent.into_iter().enumerate().map(|(ix, r)| {
                                                                        let r_click = r.clone();
                                                                        let r_rm = r.clone();
                                                                        let selected = sel_nav == Some(ix);
                                                                        h_flex()
                                                                            .id(("tb-recent", ix))
                                                                            .items_center()
                                                                            .gap_1p5()
                                                                            .pl_3()
                                                                            .pr_2()
                                                                            .py_1p5()
                                                                            .rounded_full()
                                                                            .bg(if selected {
                                                                                palette.pill_active_bg
                                                                            } else {
                                                                                palette.pill_bg
                                                                            })
                                                                            .border_1()
                                                                            .border_color(if selected {
                                                                                palette.active_ring
                                                                            } else {
                                                                                palette.subtle_border
                                                                            })
                                                                            .cursor_pointer()
                                                                            .hover(|s| {
                                                                                s.bg(palette.card_hover_bg)
                                                                                    .border_color(palette.specular_border)
                                                                            })
                                                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                                                this.search_input.update(cx, |s, cx| {
                                                                                    s.set_value(r_click.clone(), window, cx)
                                                                                });
                                                                                this.search_input.read(cx).focus_handle(cx).focus(window, cx);
                                                                                this.title_search_open = true;
                                                                                this.search_nav_index = None;
                                                                                this.fetch_live_search(r_click.clone(), cx);
                                                                            }))
                                                                            .child(
                                                                                Icon::new(AppIcon::Clock)
                                                                                    .xsmall()
                                                                                    .text_color(palette.text_muted),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .text_size(px(12.5))
                                                                                    .text_color(palette.text_primary)
                                                                                    .child(r),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .id(("tb-recent-rm", ix))
                                                                                    .size(px(18.))
                                                                                    .rounded_full()
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .justify_center()
                                                                                    .cursor_pointer()
                                                                                    .hover(|s| s.bg(palette.pill_active_bg))
                                                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                                                        cx.stop_propagation();
                                                                                        this.remove_recent_search(&r_rm, cx);
                                                                                    }))
                                                                                    .child(
                                                                                        Icon::new(AppIcon::X)
                                                                                            .xsmall()
                                                                                            .text_color(palette.text_muted),
                                                                                    ),
                                                                            )
                                                                    }),
                                                                ),
                                                            ),
                                                    )
                                                })
                                                .child(
                                                    v_flex()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .px_2()
                                                                .text_size(px(11.))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(palette.text_muted)
                                                                .child("QUICK JUMP"),
                                                        )
                                                        .children(quick_dests.into_iter().enumerate().map(|(ix, dest)| {
                                                            let selected = sel_nav == Some(recent_count + ix);
                                                            let rt = dest.route.clone();
                                                            let tab_opt = dest.library_tab;
                                                            h_flex()
                                                                .id(("tb-quick", ix))
                                                                .items_center()
                                                                .justify_between()
                                                                .gap_3()
                                                                .px_3p5()
                                                                .py_2()
                                                                .rounded(px(12.))
                                                                .bg(if selected {
                                                                    palette.pill_active_bg
                                                                } else {
                                                                    hsla(0., 0., 0., 0.)
                                                                })
                                                                .border_1()
                                                                .border_color(if selected {
                                                                    palette.active_ring
                                                                } else {
                                                                    hsla(0., 0., 0., 0.)
                                                                })
                                                                .cursor_pointer()
                                                                .hover(|s| s.bg(palette.card_hover_bg))
                                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                                    this.close_search_overlays(window, cx);
                                                                    if let Some(tab) = tab_opt {
                                                                        this.library_tab = tab;
                                                                    }
                                                                    if rt == Route::NowPlaying {
                                                                        this.expand_now_playing(window, cx);
                                                                    } else {
                                                                        this.navigate(rt.clone(), window, cx);
                                                                    }
                                                                }))
                                                                .child(
                                                                    h_flex()
                                                                        .items_center()
                                                                        .gap_3()
                                                                        .child(
                                                                            div()
                                                                                .size(px(30.))
                                                                                .rounded(px(9.))
                                                                                .bg(palette.pill_bg)
                                                                                .flex()
                                                                                .items_center()
                                                                                .justify_center()
                                                                                .child(
                                                                                    Icon::new(dest.icon)
                                                                                        .small()
                                                                                        .text_color(palette.accent),
                                                                                ),
                                                                        )
                                                                        .child(
                                                                            v_flex()
                                                                                .gap_0p5()
                                                                                .child(
                                                                                    div()
                                                                                        .text_size(px(13.5))
                                                                                        .font_weight(FontWeight::SEMIBOLD)
                                                                                        .text_color(palette.text_primary)
                                                                                        .child(dest.label),
                                                                                )
                                                                                .child(
                                                                                    div()
                                                                                        .text_size(px(11.5))
                                                                                        .text_color(palette.text_muted)
                                                                                        .child(dest.subtitle),
                                                                                ),
                                                                        ),
                                                                )
                                                                .child(
                                                                    Icon::new(AppIcon::ChevronRight)
                                                                        .xsmall()
                                                                        .text_color(palette.text_muted),
                                                                )
                                                        })),
                                                )
                                            }
                                        }),
                                )
                                .with_animation(
                                    "title-search-pop-in",
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    |el, d| el.opacity(0.25 + 0.75 * d).mt(px((1.0 - d) * -10.0)),
                                ),
                        ),
                )
            })
            // Layer 6: Frosted Equalizer, Sleep Timer & Song Details modals
            .when_some(ui::modals::render_modals(self, vw, cx), |this, modal| {
                this.child(modal)
            })
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(ResonaAssets)
        .with_http_client(ReqwestHttpClient::new())
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-k", ToggleCommandPalette, None),
                KeyBinding::new("alt-left", NavBack, None),
                KeyBinding::new("alt-right", NavForward, None),
            ]);

            let mut titlebar = TitleBar::title_bar_options();
            titlebar.title = Some("Resona".into());

            let options = WindowOptions {
                titlebar: Some(titlebar),
                window_background: WindowBackgroundAppearance::Blurred,
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1400.), px(900.)),
                    cx,
                ))),
                window_min_size: Some(size(px(760.), px(580.))),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| PulseMusicApp::new(window, cx))
            })
            .expect("failed to open Resona window");
        });
}
