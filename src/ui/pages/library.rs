use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{
        Icon, Sizable, WindowExt,
        button::{Button, ButtonVariants},
        dialog::{DialogClose, DialogFooter},
        h_flex,
        input::{Input, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use super::recently_played_empty_card;
use crate::{
    app_state::{LibraryTab, PulseMusicApp, Route, rotate_for_shuffle},
    models::{MediaCardItem, TrackItem},
    ui::{
        components::{
            glass_card, glass_cta_pill, pill_badge, primary_cta_pill, responsive_card_grid,
            segmented_glass_tabs, track_row,
        },
        theme::GlassPalette,
    },
};

fn library_empty_card(
    icon: AppIcon,
    title: &'static str,
    subtitle: &'static str,
    action_id: &'static str,
    action_icon: AppIcon,
    action_label: &'static str,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
    on_action: impl Fn(&mut PulseMusicApp, &mut Window, &mut Context<PulseMusicApp>) + 'static,
) -> Div {
    glass_card(palette)
        .p_7()
        .rounded(px(18.))
        .items_center()
        .gap_2p5()
        .child(
            div()
                .size(px(46.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(palette.accent.opacity(if palette.is_dark { 0.18 } else { 0.12 }))
                .border_1()
                .border_color(palette.accent.opacity(0.35))
                .child(Icon::new(icon).small().text_color(palette.accent)),
        )
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child(title),
        )
        .child(
            div()
                .max_w(px(460.))
                .text_center()
                .text_size(px(13.))
                .text_color(palette.text_muted)
                .child(subtitle),
        )
        .child(
            h_flex().pt_1().child(
                primary_cta_pill(action_id, action_icon, action_label, palette)
                    .on_click(cx.listener(move |this, _, window, cx| on_action(this, window, cx))),
            ),
        )
}

fn render_songs_section(
    app: &mut PulseMusicApp,
    tracks: Vec<TrackItem>,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let filter_q = app.liked_filter_input.read(cx).value().trim().to_lowercase();
    let filtered: Vec<TrackItem> = tracks
        .iter()
        .filter(|t| {
            filter_q.is_empty()
                || t.title.to_lowercase().contains(&filter_q)
                || t.artist_line().to_lowercase().contains(&filter_q)
        })
        .cloned()
        .collect();
    let show_alb = content_width >= 920.0;

    let banner = glass_card(palette)
        .p_5()
        .rounded(px(20.))
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.accent.opacity(if palette.is_dark { 0.24 } else { 0.14 }), 0.0),
            linear_color_stop(palette.card_bg.opacity(0.80), 1.0),
        ))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_4()
                .child(
                    h_flex()
                        .items_center()
                        .gap_4()
                        .min_w_0()
                        .child(
                            div()
                                .size(px(68.))
                                .flex_shrink_0()
                                .rounded(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(linear_gradient(
                                    135.,
                                    linear_color_stop(palette.accent, 0.0),
                                    linear_color_stop(palette.accent.opacity(0.55), 1.0),
                                ))
                                .shadow_lg()
                                .child(Icon::new(AppIcon::Heart).large().text_color(palette.cta_fg)),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .min_w_0()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(26.))
                                                .line_height(px(30.))
                                                .font_weight(FontWeight::EXTRA_BOLD)
                                                .text_color(palette.text_primary)
                                                .child("Your Songs"),
                                        )
                                        .child(pill_badge("Auto-Synced", palette)),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(format!(
                                            "{} synced song{} · Liked & listened tracks",
                                            tracks.len(),
                                            if tracks.len() == 1 { "" } else { "s" }
                                        )),
                                ),
                        ),
                )
                .when(!tracks.is_empty(), |this| {
                    let play_list = tracks.clone();
                    let shuf_list = tracks.clone();
                    this.child(
                        h_flex()
                            .items_center()
                            .gap_2p5()
                            .flex_wrap()
                            .child(
                                primary_cta_pill("liked-play-all", AppIcon::Play, "Play All", palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = play_list.first().cloned() {
                                            this.shuffle = false;
                                            this.play_track(first, Some(play_list.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill("liked-shuffle-all", AppIcon::Shuffle, "Shuffle", false, palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let mut list = shuf_list.clone();
                                        rotate_for_shuffle(&mut list);
                                        if let Some(first) = list.first().cloned() {
                                            this.shuffle = true;
                                            this.play_track(first, Some(list), false, cx);
                                        }
                                    })),
                            ),
                    )
                }),
        );

    let filter_bar = h_flex()
        .w(px(320.))
        .max_w_full()
        .h(px(38.))
        .items_center()
        .gap_2()
        .px_3p5()
        .rounded_full()
        .bg(palette.pill_bg)
        .border_1()
        .border_color(palette.subtle_border)
        .child(Icon::new(AppIcon::Search).xsmall().text_color(palette.text_muted))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .child(
                    Input::new(&app.liked_filter_input)
                        .appearance(false)
                        .bordered(false)
                        .focus_bordered(false)
                        .h_full()
                        .cleanable(true),
                ),
        );

    let mut box_v = v_flex().w_full().min_w_0().gap_4().child(banner);
    if tracks.is_empty() {
        box_v = box_v.child(library_empty_card(
            AppIcon::Heart,
            "No synced songs yet",
            "Listen to a few songs from Home or Discover to automatically sync your library, or tap Heart on any track.",
            "lib-songs-discover",
            AppIcon::Compass,
            "Discover Music",
            palette,
            cx,
            |this, window, cx| this.navigate(Route::Explore, window, cx),
        ));
    } else {
        let ctx = filtered.clone();
        box_v = box_v.child(filter_bar);
        if filtered.is_empty() {
            box_v = box_v.child(
                div()
                    .py_4()
                    .text_size(px(13.5))
                    .text_color(palette.text_muted)
                    .child(format!("No songs match \"{filter_q}\".")),
            );
        } else {
            box_v = box_v.child(v_flex().w_full().min_w_0().gap_1().children(
                filtered.iter().enumerate().map(|(ix, tr)| {
                    track_row("liked-row", ix, tr.clone(), ctx.clone(), true, show_alb, palette, app, cx)
                }),
            ));
        }
    }

    box_v.into_any_element()
}

fn render_recent_section(
    app: &mut PulseMusicApp,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let tracks = app.config.recently_played.clone();
    let show_alb = content_width >= 920.0;

    let banner = glass_card(palette)
        .p_5()
        .rounded(px(20.))
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.accent.opacity(if palette.is_dark { 0.22 } else { 0.13 }), 0.0),
            linear_color_stop(palette.card_bg.opacity(0.80), 1.0),
        ))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_4()
                .child(
                    h_flex()
                        .items_center()
                        .gap_4()
                        .min_w_0()
                        .child(
                            div()
                                .size(px(68.))
                                .flex_shrink_0()
                                .rounded(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(linear_gradient(
                                    135.,
                                    linear_color_stop(palette.accent, 0.0),
                                    linear_color_stop(palette.accent.opacity(0.55), 1.0),
                                ))
                                .shadow_lg()
                                .child(Icon::new(AppIcon::Clock).large().text_color(palette.cta_fg)),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .min_w_0()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(26.))
                                                .line_height(px(30.))
                                                .font_weight(FontWeight::EXTRA_BOLD)
                                                .text_color(palette.text_primary)
                                                .child("Recently Played"),
                                        )
                                        .child(pill_badge("On Device", palette)),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(format!(
                                            "{} song{}",
                                            tracks.len(),
                                            if tracks.len() == 1 { "" } else { "s" }
                                        )),
                                ),
                        ),
                )
                .when(!tracks.is_empty(), |this| {
                    let play_list = tracks.clone();
                    let shuf_list = tracks.clone();
                    this.child(
                        h_flex()
                            .items_center()
                            .gap_2p5()
                            .flex_wrap()
                            .child(
                                primary_cta_pill("recent-play-all", AppIcon::Play, "Play All", palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = play_list.first().cloned() {
                                            this.shuffle = false;
                                            this.play_track(first, Some(play_list.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill(
                                    "recent-shuffle-all",
                                    AppIcon::Shuffle,
                                    "Shuffle",
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let mut list = shuf_list.clone();
                                    rotate_for_shuffle(&mut list);
                                    if let Some(first) = list.first().cloned() {
                                        this.shuffle = true;
                                        this.play_track(first, Some(list), false, cx);
                                    }
                                })),
                            )
                            .child(
                                glass_cta_pill(
                                    "recent-clear-history",
                                    AppIcon::Trash,
                                    "Clear History",
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_recently_played(cx);
                                })),
                            ),
                    )
                }),
        );

    let mut box_v = v_flex().w_full().min_w_0().gap_4().child(banner);
    if tracks.is_empty() {
        box_v = box_v.child(recently_played_empty_card("lib-recent-explore", palette, cx));
    } else {
        let ctx = tracks.clone();
        box_v = box_v.child(v_flex().w_full().min_w_0().gap_1().children(
            tracks.iter().enumerate().map(|(ix, tr)| {
                track_row(
                    "lib-recent-row",
                    ix,
                    tr.clone(),
                    ctx.clone(),
                    true,
                    show_alb,
                    palette,
                    app,
                    cx,
                )
            }),
        ));
    }

    box_v.into_any_element()
}

fn render_downloads_section(
    app: &mut PulseMusicApp,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let tracks = app.downloads.tracks();
    let show_alb = content_width >= 920.0;
    let total_mb = app.downloads_mb();

    let banner = glass_card(palette)
        .p_5()
        .rounded(px(20.))
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.accent.opacity(if palette.is_dark { 0.22 } else { 0.13 }), 0.0),
            linear_color_stop(palette.card_bg.opacity(0.80), 1.0),
        ))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_4()
                .child(
                    h_flex()
                        .items_center()
                        .gap_4()
                        .min_w_0()
                        .child(
                            div()
                                .size(px(68.))
                                .flex_shrink_0()
                                .rounded(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(linear_gradient(
                                    135.,
                                    linear_color_stop(palette.accent, 0.0),
                                    linear_color_stop(palette.accent.opacity(0.55), 1.0),
                                ))
                                .shadow_lg()
                                .child(Icon::new(AppIcon::ArrowDown).large().text_color(palette.cta_fg)),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .min_w_0()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(26.))
                                                .line_height(px(30.))
                                                .font_weight(FontWeight::EXTRA_BOLD)
                                                .text_color(palette.text_primary)
                                                .child("Downloads"),
                                        )
                                        .child(pill_badge("Offline", palette)),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(format!(
                                            "{} song{} · {total_mb:.1} MB",
                                            tracks.len(),
                                            if tracks.len() == 1 { "" } else { "s" }
                                        )),
                                ),
                        ),
                )
                .when(!tracks.is_empty(), |this| {
                    let play_list = tracks.clone();
                    let shuf_list = tracks.clone();
                    this.child(
                        h_flex()
                            .items_center()
                            .gap_2p5()
                            .flex_wrap()
                            .child(
                                primary_cta_pill("dl-play-all", AppIcon::Play, "Play All", palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = play_list.first().cloned() {
                                            this.play_track(first, Some(play_list.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill(
                                    "dl-shuffle-all",
                                    AppIcon::Shuffle,
                                    "Shuffle",
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let mut list = shuf_list.clone();
                                    rotate_for_shuffle(&mut list);
                                    if let Some(first) = list.first().cloned() {
                                        this.shuffle = true;
                                        this.play_track(first, Some(list), false, cx);
                                    }
                                })),
                            )
                            .child(
                                glass_cta_pill(
                                    "dl-clear-all",
                                    AppIcon::Trash,
                                    "Clear",
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_downloads(window, cx);
                                })),
                            ),
                    )
                }),
        );

    let mut box_v = v_flex().w_full().min_w_0().gap_4().child(banner);
    if tracks.is_empty() {
        box_v = box_v.child(library_empty_card(
            AppIcon::ArrowDown,
            "No downloads yet",
            "Save tracks with the download icon to listen offline.",
            "lib-dl-explore",
            AppIcon::Compass,
            "Discover Music",
            palette,
            cx,
            |this, window, cx| this.navigate(Route::Explore, window, cx),
        ));
    } else {
        let queue_src = tracks.clone();
        box_v = box_v.child(v_flex().w_full().min_w_0().gap_1().children(
            tracks.into_iter().enumerate().map(|(ix, tr)| {
                track_row(
                    "lib-dl-row",
                    ix,
                    tr,
                    queue_src.clone(),
                    true,
                    show_alb,
                    palette,
                    app,
                    cx,
                )
            }),
        ));
    }
    box_v.into_any_element()
}

pub fn render(
    app: &mut PulseMusicApp,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);

    let tab_labels: Vec<&'static str> = LibraryTab::ALL.iter().map(|t| t.label()).collect();
    let tabs = segmented_glass_tabs(
        "lib-tabs",
        &tab_labels,
        app.library_tab.index(),
        palette,
        cx,
        |this, ix, _, cx| {
            this.library_tab = LibraryTab::from_index(ix);
            cx.notify();
        },
    )
    .with_wrap(true)
    .with_padding(4.0, 4.0)
    .with_gap(4.0);

    let app_weak = cx.entity().downgrade();
    let header = v_flex()
        .w_full()
        .min_w_0()
        .pt_2()
        .gap_4()
        .child(h_flex().w_full().items_center().child(super::page_back_pill("lib-back", palette, cx)))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    div()
                        .text_size(px(28.))
                        .line_height(px(32.))
                        .font_weight(FontWeight::EXTRA_BOLD)
                        .text_color(palette.text_primary)
                        .child("Your Library"),
                )
                .child(
                    primary_cta_pill("lib-new-pl", AppIcon::Plus, "New Playlist", palette)
                        .on_click(move |_, window, cx| {
                            let title_in = cx.new(|cx| InputState::new(window, cx).placeholder("Playlist title"));
                            let desc_in = cx.new(|cx| InputState::new(window, cx).placeholder("Optional description"));
                            let first = Rc::new(Cell::new(true));
                            let aw = app_weak.clone();

                            window.open_dialog(cx, move |dialog, window, cx| {
                                if first.replace(false) {
                                    title_in.focus_handle(cx).focus(window, cx);
                                }
                                let t_ok = title_in.clone();
                                let d_ok = desc_in.clone();
                                let aw_ok = aw.clone();

                                dialog
                                    .w(px(420.))
                                    .title("Create Playlist")
                                    .child(
                                        v_flex()
                                            .gap_3()
                                            .child(Input::new(&title_in))
                                            .child(Input::new(&desc_in)),
                                    )
                                    .footer(
                                        DialogFooter::new()
                                            .child(DialogClose::new().trigger(|b| b.outline().label("Cancel")))
                                            .child(
                                                Button::new("lib-create-pl-ok")
                                                    .primary()
                                                    .label("Create")
                                                    .on_click(move |_, window, cx| {
                                                        let title = t_ok.read(cx).value().to_string();
                                                        let desc = d_ok.read(cx).value().to_string();
                                                        if !title.trim().is_empty() {
                                                            let _ = aw_ok.update(cx, |app, cx| {
                                                                app.create_local_playlist(
                                                                    title,
                                                                    desc,
                                                                    Vec::new(),
                                                                    window,
                                                                    cx,
                                                                );
                                                                app.library_tab = LibraryTab::Playlists;
                                                                cx.notify();
                                                            });
                                                            window.close_dialog(cx);
                                                        }
                                                    }),
                                            ),
                                    )
                            });
                        }),
                ),
        )
        .child(h_flex().w_full().min_w_0().child(tabs));

    let mut page = v_flex().w_full().min_w_0().gap_6().child(header);

    match app.library_tab {
        LibraryTab::Playlists => {
            let cards: Vec<MediaCardItem> =
                app.config.local_playlists.iter().map(|p| p.to_card()).collect();
            if cards.is_empty() {
                page = page.child(library_empty_card(
                    AppIcon::ListMusic,
                    "No playlists yet",
                    "Create a custom playlist with + New Playlist above, or save any catalog playlist while browsing.",
                    "lib-pl-discover",
                    AppIcon::Compass,
                    "Discover Music",
                    palette,
                    cx,
                    |this, window, cx| this.navigate(Route::Explore, window, cx),
                ));
            } else {
                page = page.child(responsive_card_grid("lib-pl", &cards, content_width, palette, cx));
            }
        }
        LibraryTab::Songs => {
            let synced = app.synced_songs();
            page = page.child(render_songs_section(app, synced, content_width, cx));
        }
        LibraryTab::Downloads => {
            page = page.child(render_downloads_section(app, content_width, cx));
        }
        LibraryTab::Albums => {
            if app.config.saved_albums.is_empty() {
                page = page.child(library_empty_card(
                    AppIcon::DiscAlbum,
                    "No saved albums yet",
                    "Listen to a few songs from Home or Discover to automatically sync albums, or tap Save on any album.",
                    "lib-alb-discover",
                    AppIcon::Compass,
                    "Discover Music",
                    palette,
                    cx,
                    |this, window, cx| this.navigate(Route::Explore, window, cx),
                ));
            } else {
                page = page.child(responsive_card_grid(
                    "lib-alb",
                    &app.config.saved_albums,
                    content_width,
                    palette,
                    cx,
                ));
            }
        }
        LibraryTab::Artists => {
            if app.config.followed_artists.is_empty() {
                page = page.child(library_empty_card(
                    AppIcon::Users,
                    "No followed artists yet",
                    "Listen to a few songs from Home or Discover to automatically sync artists, or tap Follow on any artist.",
                    "lib-art-discover",
                    AppIcon::Compass,
                    "Discover Music",
                    palette,
                    cx,
                    |this, window, cx| this.navigate(Route::Explore, window, cx),
                ));
            } else {
                page = page.child(responsive_card_grid(
                    "lib-art",
                    &app.config.followed_artists,
                    content_width,
                    palette,
                    cx,
                ));
            }
        }
        LibraryTab::Podcasts => {
            if app.config.saved_podcasts.is_empty() {
                page = page.child(library_empty_card(
                    AppIcon::Mic,
                    "No saved podcasts yet",
                    "Play an episode or tap Save on any podcast to keep your favorite shows here.",
                    "lib-pod-discover",
                    AppIcon::Compass,
                    "Discover Music",
                    palette,
                    cx,
                    |this, window, cx| this.navigate(Route::Explore, window, cx),
                ));
            } else {
                page = page.child(responsive_card_grid(
                    "lib-pod",
                    &app.config.saved_podcasts,
                    content_width,
                    palette,
                    cx,
                ));
            }
        }
        LibraryTab::Recent => {
            page = page.child(render_recent_section(app, content_width, cx));
        }
    }

    page
}
