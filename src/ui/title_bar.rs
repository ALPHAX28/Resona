use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    base::{Spring, spring},
    component::{Icon, Sizable, h_flex, input::Input},
    prelude::FluentBuilder as _,
    *,
};

use crate::{
    app_state::{LibraryTab, PulseMusicApp, Route},
    models::ThemeModePref,
    ui::{
        components::{AnimatedPillTrack, floating_icon_orb},
        theme::GlassPalette,
    },
};

pub fn expanded_search_width(vw: f32) -> f32 {
    (vw - 480.0).clamp(320.0, 620.0)
}

fn window_ctrl_btn(
    id: &'static str,
    icon: AppIcon,
    area: WindowControlArea,
    is_close: bool,
    palette: GlassPalette,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .window_control_area(area)
        .hover(move |s| {
            if is_close {
                s.bg(hsla(4. / 360., 0.76, 0.48, 0.88))
            } else {
                s.bg(palette.pill_bg)
            }
        })
        .child(Icon::new(icon).small().text_color(palette.text_primary))
}

pub fn render(
    app: &mut PulseMusicApp,
    window: &mut Window,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let is_max = window.is_maximized();
    let vw = window.viewport_size().width.as_f32();
    let compact_nav = vw < 980.0;

    let left_cluster = h_flex()
        .flex_shrink_0()
        .items_center()
        .child(
            h_flex()
                .id("brand-home-jump")
                .items_center()
                .gap_2p5()
                .cursor_pointer()
                .hover(|s| s.opacity(0.86))
                .on_click(cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.navigate(Route::Home, window, cx);
                }))
                .child(
                    img("brand/logo.png")
                        .id("brand-logo-img")
                        .size(px(34.))
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(10.)),
                )
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child("Resona"),
                ),
        );

    let hub_hovered_state = window.use_keyed_state("title-hub-hover", cx, |_, _| false);
    let hub_hovered = *hub_hovered_state.read(cx);
    let collapsed_w = if compact_nav {
        (vw - 380.0).clamp(300.0, 392.0)
    } else {
        (vw - 360.0).clamp(430.0, 510.0)
    };
    let expanded_w = expanded_search_width(vw);
    let hub_w = spring(
        "title-hub-morph-w",
        if app.title_search_open {
            expanded_w
        } else {
            collapsed_w
        },
        Spring::new(Duration::from_millis(240))
            .with_damping(0.86)
            .with_epsilon(0.5),
        window,
        cx,
    );
    let glow_t = spring(
        "title-hub-glow-t",
        if app.title_search_open {
            1.0_f32
        } else if hub_hovered {
            0.55_f32
        } else {
            0.0_f32
        },
        Spring::new(Duration::from_millis(210))
            .with_damping(0.88)
            .with_epsilon(0.02),
        window,
        cx,
    )
    .clamp(0.0, 1.0);

    let nav_items_meta: [(&'static str, Route, Option<LibraryTab>, AppIcon, bool); 4] = [
        (
            "Home",
            Route::Home,
            None,
            AppIcon::House,
            app.route == Route::Home && !app.right_drawer_open,
        ),
        (
            "Discover",
            Route::Explore,
            None,
            AppIcon::Compass,
            matches!(app.route, Route::Explore | Route::MoodPlaylists { .. })
                && !app.right_drawer_open,
        ),
        (
            "Library",
            Route::Library,
            None,
            AppIcon::Library,
            app.route == Route::Library
                && app.library_tab != LibraryTab::Songs
                && !app.right_drawer_open,
        ),
        (
            "Liked",
            Route::Library,
            Some(LibraryTab::Songs),
            AppIcon::Heart,
            app.route == Route::Library
                && app.library_tab == LibraryTab::Songs
                && !app.right_drawer_open,
        ),
    ];

    let selected_ix = nav_items_meta.iter().position(|(_, _, _, _, active)| *active);
    let nav_items: Vec<AnyElement> = nav_items_meta
        .into_iter()
        .enumerate()
        .map(|(ix, (label, route, tab_opt, ic, active))| {
            h_flex()
                .id(("title-nav", ix))
                .h(px(34.))
                .px(px(if compact_nav { 10.0 } else { 13.0 }))
                .gap_1p5()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .hover(|s| if active { s } else { s.bg(palette.card_hover_bg) })
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.right_drawer_open = false;
                    this.close_volume_popover(cx);
                    if let Some(tab) = tab_opt {
                        this.library_tab = tab;
                    } else if route == Route::Library && this.library_tab == LibraryTab::Songs {
                        this.library_tab = LibraryTab::Playlists;
                    }
                    this.navigate(route.clone(), window, cx);
                    cx.notify();
                }))
                .child(
                    Icon::new(ic)
                        .xsmall()
                        .text_color(if active {
                            palette.accent
                        } else {
                            palette.text_muted
                        }),
                )
                .when(!compact_nav || active, |this| {
                    this.child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(if active {
                                FontWeight::BOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(if active {
                                palette.text_primary
                            } else {
                                palette.text_muted
                            })
                            .child(label),
                    )
                })
                .into_any_element()
        })
        .collect();

    let border_col = if glow_t > 0.05 {
        palette.accent.opacity(0.28 + 0.56 * glow_t)
    } else {
        palette.specular_border
    };

    let center_hub = h_flex()
        .id("title-floating-hub")
        .relative()
        .w(px(hub_w.max(280.0)))
        .h(px(46.))
        .items_center()
        .justify_between()
        .rounded_full()
        .bg(palette.dock_bg)
        .border_1()
        .border_color(border_col)
        .shadow_xl()
        .on_hover(move |hov, _, cx| {
            hub_hovered_state.update(cx, |v, cx| {
                if *v != *hov {
                    *v = *hov;
                    cx.notify();
                }
            });
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(if app.title_search_open {
            h_flex()
                .w_full()
                .h_full()
                .px_4()
                .gap_2p5()
                .items_center()
                .child(
                    Icon::new(AppIcon::Search)
                        .small()
                        .text_color(palette.accent),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .child(
                            Input::new(&app.search_input)
                                .appearance(false)
                                .bordered(false)
                                .focus_bordered(false)
                                .h_full()
                                .cleanable(true),
                        ),
                )
                .child(
                    h_flex()
                        .id("title-search-close-pill")
                        .px_2p5()
                        .py_1()
                        .gap_1()
                        .items_center()
                        .rounded_full()
                        .bg(palette.pill_active_bg)
                        .border_1()
                        .border_color(palette.active_ring)
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.close_search_overlays(window, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Esc"),
                        ),
                )
                .with_animation(
                    "title-hub-search-in",
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, d| el.opacity(0.25 + 0.75 * d),
                )
                .into_any_element()
        } else {
            h_flex()
                .w_full()
                .h_full()
                .px_1p5()
                .items_center()
                .justify_between()
                .gap_1()
                .child(
                    AnimatedPillTrack::new("title-nav-pill", selected_ix, nav_items, palette)
                        .with_padding(2.0, 2.0)
                        .with_gap(3.0)
                        .with_height(38.0)
                        .with_track_surface(hsla(0., 0., 0., 0.), hsla(0., 0., 0., 0.))
                        .with_dock_shadow(false)
                        .with_occlude(false)
                        .with_wrap(false),
                )
                .child(
                    div()
                        .w(px(1.))
                        .h(px(22.))
                        .flex_shrink_0()
                        .bg(palette.specular_border),
                )
                .child(
                    h_flex()
                        .id("title-search-trigger")
                        .h(px(34.))
                        .px_3()
                        .mr_0p5()
                        .gap_1p5()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(palette.pill_bg)
                        .border_1()
                        .border_color(palette.subtle_border)
                        .cursor_pointer()
                        .hover(|s| {
                            s.bg(palette.pill_active_bg)
                                .border_color(palette.accent.opacity(0.75))
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.open_unified_search(window, cx);
                        }))
                        .child(
                            Icon::new(AppIcon::Search)
                                .xsmall()
                                .text_color(palette.text_primary),
                        )
                        .when(!compact_nav, |el| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.text_primary)
                                    .child("Search"),
                            )
                        }),
                )
                .with_animation(
                    "title-hub-nav-in",
                    Animation::new(Duration::from_millis(190)).with_easing(ease_out_quint()),
                    |el, d| el.opacity(0.25 + 0.75 * d),
                )
                .into_any_element()
        });

    let right_cluster = h_flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .child(
            floating_icon_orb(
                "title-theme-btn",
                match app.config.theme_mode {
                    ThemeModePref::Dark => AppIcon::Moon,
                    ThemeModePref::Light => AppIcon::Sun,
                    ThemeModePref::System => AppIcon::SunMoon,
                },
                40.0,
                app.config.theme_mode == ThemeModePref::System,
                false,
                palette,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                let next = match this.config.theme_mode {
                    ThemeModePref::Dark => ThemeModePref::Light,
                    ThemeModePref::Light => ThemeModePref::System,
                    ThemeModePref::System => ThemeModePref::Dark,
                };
                this.set_theme_mode(next, window, cx);
            })),
        )
        .child(
            floating_icon_orb(
                "title-settings-btn",
                AppIcon::Settings,
                40.0,
                app.route == Route::Settings,
                false,
                palette,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.navigate(Route::Settings, window, cx);
            })),
        )
        .child(
            h_flex()
                .ml_2()
                .items_center()
                .gap_1()
                .child(window_ctrl_btn(
                    "win-min",
                    AppIcon::WindowMinimize,
                    WindowControlArea::Min,
                    false,
                    palette,
                ))
                .child(window_ctrl_btn(
                    "win-max",
                    if is_max {
                        AppIcon::WindowRestore
                    } else {
                        AppIcon::WindowMaximize
                    },
                    WindowControlArea::Max,
                    false,
                    palette,
                ))
                .child(window_ctrl_btn(
                    "win-close",
                    AppIcon::WindowClose,
                    WindowControlArea::Close,
                    true,
                    palette,
                )),
        );

    h_flex()
        .id("floating-top-header")
        .w_full()
        .h(px(72.))
        .px_6()
        .items_center()
        .gap_3()
        .occlude()
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .child(left_cluster)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(8.))
                        .h_full()
                        .window_control_area(WindowControlArea::Drag),
                ),
        )
        .child(center_hub.flex_shrink_0())
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .justify_end()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(8.))
                        .h_full()
                        .window_control_area(WindowControlArea::Drag),
                )
                .child(right_cluster),
        )
}
