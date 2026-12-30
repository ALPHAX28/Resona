use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use super::{frosted_pill_button, page_back_pill};
use crate::{
    app_state::{PulseMusicApp, Route, SearchFilter},
    ui::{
        components::{
            cover_art, floating_icon_orb, glass_card, horizontal_shelf, mood_pill, mood_pill_icon,
            pill_badge, primary_cta_pill, responsive_card_grid, segmented_glass_tabs,
            skeleton_shelf, track_row,
        },
        theme::GlassPalette,
    },
};

pub fn render(
    app: &mut PulseMusicApp,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let card_w = ((content_width - 72.0) / 5.0).clamp(168.0, 198.0);
    let active_q = app.search_input.read(cx).value().trim().to_string();

    let filter_labels: Vec<&'static str> = SearchFilter::ALL.iter().map(|f| f.label()).collect();
    let filter_tabs = segmented_glass_tabs(
        "search-filter-tabs",
        &filter_labels,
        app.search_filter.index(),
        palette,
        cx,
        |this, ix, _, cx| {
            this.search_filter = SearchFilter::from_index(ix);
            let q = this.search_input.read(cx).value().to_string();
            if !q.trim().is_empty() {
                this.run_search(q, cx);
            }
            cx.notify();
        },
    )
    .with_wrap(true)
    .with_padding(4.0, 4.0)
    .with_gap(4.0);

    let scope_ix = usize::from(app.search_scope.as_deref() == Some("library"));
    let scope_pills = segmented_glass_tabs(
        "search-scope-tabs",
        &["Catalog", "Your Library"],
        scope_ix,
        palette,
        cx,
        |this, ix, _, cx| {
            this.search_scope = if ix == 1 {
                Some("library".to_string())
            } else {
                None
            };
            let q = this.search_input.read(cx).value().to_string();
            if !q.trim().is_empty() {
                this.run_search(q, cx);
            }
            cx.notify();
        },
    )
    .with_wrap(true)
    .with_padding(4.0, 4.0)
    .with_gap(4.0);

    let header = v_flex()
        .w_full()
        .min_w_0()
        .pt_2()
        .gap_4()
        .child(h_flex().w_full().items_center().child(page_back_pill("search-back", palette, cx)))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(28.))
                                .line_height(px(32.))
                                .font_weight(FontWeight::EXTRA_BOLD)
                                .text_color(palette.text_primary)
                                .child("Search"),
                        )
                        .when(!active_q.is_empty(), |this| {
                            this.child(pill_badge(format!("\"{active_q}\""), palette))
                        }),
                )
                .child(scope_pills),
        )
        .child(h_flex().w_full().min_w_0().child(filter_tabs));

    let mut page = v_flex().w_full().min_w_0().gap_6().child(header);

    if !app.config.recent_searches.is_empty()
        && (app.search_results.is_none() || active_q.is_empty())
        && !app.search_loading
    {
        let recents = app.config.recent_searches.clone();
        page = page.child(
            glass_card(palette)
                .p_4()
                .rounded(px(18.))
                .gap_3()
                .child(
                    h_flex()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(Icon::new(AppIcon::Clock).xsmall().text_color(palette.accent))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(palette.text_primary)
                                        .child("Recent Searches"),
                                ),
                        )
                        .child(
                            frosted_pill_button("search-clear-recents", AppIcon::Trash, "Clear", palette)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_recent_searches(cx);
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .flex_wrap()
                        .children(recents.into_iter().enumerate().map(|(ix, q)| {
                            let q_click = q.clone();
                            mood_pill_icon(
                                ("recent-q", ix),
                                q,
                                None,
                                Some(AppIcon::Search),
                                false,
                                palette,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.search_input
                                    .update(cx, |s, cx| s.set_value(q_click.clone(), window, cx));
                                this.run_search(q_click.clone(), cx);
                            }))
                        })),
                ),
        );
    }

    if app.search_loading {
        return page.child(skeleton_shelf(5, palette));
    }

    if let Some(err) = &app.search_error {
        return page.child(
            glass_card(palette)
                .p_6()
                .rounded(px(18.))
                .items_start()
                .gap_3()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(Icon::new(AppIcon::Search).small().text_color(palette.accent))
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Search unavailable for this scope"),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(palette.text_muted)
                        .child(err.clone()),
                )
                .child(
                    h_flex()
                        .gap_2p5()
                        .child(
                            primary_cta_pill("srch-open-settings", AppIcon::Settings, "Open Settings", palette)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.navigate(Route::Settings, window, cx);
                                })),
                        )
                        .child(
                            mood_pill("srch-back-catalog", "Switch to Catalog", None, false, palette)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.search_scope = None;
                                    let q = this.search_input.read(cx).value().to_string();
                                    this.run_search(q, cx);
                                })),
                        ),
                ),
        );
    }

    let Some(res) = app.search_results.clone() else {
        return page.child(
            glass_card(palette)
                .p_8()
                .rounded(px(20.))
                .items_center()
                .gap_2p5()
                .child(Icon::new(AppIcon::Search).large().text_color(palette.accent))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child("Search songs, artists, albums & playlists"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(palette.text_muted)
                        .child("Type in the search bar above or press Ctrl+K for instant matches."),
                )
                .child(
                    h_flex().pt_2().child(
                        primary_cta_pill("srch-focus-top", AppIcon::Search, "Open Search Bar", palette)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_unified_search(window, cx);
                            })),
                    ),
                ),
        );
    };

    let any_results = res.top_result.is_some()
        || !res.tracks.is_empty()
        || !res.albums.is_empty()
        || !res.artists.is_empty()
        || !res.playlists.is_empty()
        || !res.podcasts.is_empty();

    if !any_results {
        return page.child(
            glass_card(palette)
                .p_7()
                .rounded(px(18.))
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child(format!("No results found for \"{}\"", res.query)),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(palette.text_muted)
                        .child("Try another keyword, switch to Catalog scope, or clear the active filter."),
                ),
        );
    }

    let is_all_filter = app.search_filter == SearchFilter::All;

    // Compact 2-column Bento layout when both Top Result and Tracks exist under All filter
    if is_all_filter && let Some(top) = res.top_result.clone() {
        let top_click = top.clone();
        let top_queue = top.clone();
        let has_video_id = top.video_id.is_some();
        let top_card = glass_card(palette)
            .p_5()
            .rounded(px(18.))
            .bg(linear_gradient(
                135.,
                linear_color_stop(palette.accent.opacity(0.22), 0.0),
                linear_color_stop(palette.card_bg.opacity(0.78), 1.0),
            ))
            .gap_3p5()
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(pill_badge("TOP RESULT", palette))
                    .child(pill_badge(top.kind.to_uppercase(), palette)),
            )
            .child(cover_art(
                top.thumbnail_url.as_deref(),
                84.0,
                if top.kind == "artist" { 42.0 } else { 14.0 },
                palette,
            ))
            .child(
                v_flex()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(22.))
                            .line_height(px(26.))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(palette.text_primary)
                            .child(top.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(13.))
                            .text_color(palette.text_muted)
                            .child(top.subtitle.clone()),
                    ),
            )
            .child(
                h_flex()
                    .pt_1()
                    .gap_2p5()
                    .flex_wrap()
                    .items_center()
                    .child(
                        primary_cta_pill(
                            "search-top-open",
                            AppIcon::Play,
                            if has_video_id { "Play Now" } else { "Open" },
                            palette,
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_card(&top_click, window, cx);
                        })),
                    )
                    .when(has_video_id, |this| {
                        this.child(
                            floating_icon_orb(
                                "search-top-queue",
                                AppIcon::ListPlus,
                                38.0,
                                false,
                                false,
                                palette,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.enqueue_card_end(&top_queue, window, cx);
                            })),
                        )
                    }),
            );

        if res.tracks.is_empty() {
            page = page.child(div().w(px(360.)).max_w_full().child(top_card));
        } else {
            let split_row = content_width >= 860.0;
            let ctx = res.tracks.clone();
            let top_tracks_count = if split_row { 4 } else { 6 };
            let songs_panel = v_flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Songs & Videos"),
                        )
                        .when(res.tracks.len() > top_tracks_count, |this| {
                            this.child(
                                mood_pill("srch-more-songs", "See all songs", None, false, palette)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.search_filter = SearchFilter::Songs;
                                        let q = this.search_input.read(cx).value().to_string();
                                        this.run_search(q, cx);
                                    })),
                            )
                        }),
                )
                .child(
                    v_flex().gap_1().children(
                        res.tracks
                            .iter()
                            .take(top_tracks_count)
                            .enumerate()
                            .map(|(ix, tr)| {
                                track_row("srch-t", ix, tr.clone(), ctx.clone(), false, false, palette, app, cx)
                            }),
                    ),
                );

            if split_row {
                page = page.child(
                    h_flex()
                        .w_full()
                        .min_w_0()
                        .items_start()
                        .gap_5()
                        .child(div().w(px(320.)).flex_shrink_0().child(top_card))
                        .child(songs_panel),
                );
            } else {
                page = page.child(top_card).child(songs_panel);
            }

            if res.tracks.len() > top_tracks_count {
                let extra_count = (res.tracks.len() - top_tracks_count).min(6);
                let show_alb = content_width >= 920.0;
                page = page.child(
                    v_flex()
                        .w_full()
                        .min_w_0()
                        .gap_1()
                        .children(
                            res.tracks
                                .iter()
                                .skip(top_tracks_count)
                                .take(extra_count)
                                .enumerate()
                                .map(|(ix, tr)| {
                                    track_row(
                                        "srch-tx",
                                        top_tracks_count + ix,
                                        tr.clone(),
                                        ctx.clone(),
                                        false,
                                        show_alb,
                                        palette,
                                        app,
                                        cx,
                                    )
                                }),
                        ),
                );
            }
        }
    } else if !res.tracks.is_empty() {
        let ctx = res.tracks.clone();
        let show_alb = content_width >= 920.0;
        page = page.child(
            v_flex()
                .w_full()
                .min_w_0()
                .gap_2p5()
                .child(
                    div()
                        .text_size(px(19.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child(if app.search_filter == SearchFilter::Videos {
                            "Videos"
                        } else {
                            "Songs & Videos"
                        }),
                )
                .child(v_flex().gap_1().children(res.tracks.iter().enumerate().map(|(ix, tr)| {
                    track_row("srch-t", ix, tr.clone(), ctx.clone(), false, show_alb, palette, app, cx)
                }))),
        );
    }

    for (sec_ix, (title, items)) in [
        ("Albums", &res.albums),
        ("Artists", &res.artists),
        ("Playlists", &res.playlists),
        ("Podcasts", &res.podcasts),
    ]
    .into_iter()
    .enumerate()
    {
        if !items.is_empty() {
            let ns = match sec_ix {
                0 => "srch-alb",
                1 => "srch-art",
                2 => "srch-pl",
                _ => "srch-pod",
            };
            let body = if !is_all_filter {
                responsive_card_grid(ns, items, content_width, palette, cx).into_any_element()
            } else {
                horizontal_shelf(ns, items, card_w, palette, cx).into_any_element()
            };
            page = page.child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_primary)
                            .child(title),
                    )
                    .child(body),
            );
        }
    }

    page
}
