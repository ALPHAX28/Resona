use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, h_flex, input::Input, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use super::{frosted_pill_button, page_back_pill};
use crate::{
    app_state::{DiscoverTab, PulseMusicApp, Route},
    models::{MoodItem, TrackItem},
    ui::{
        components::{
            glass_card, horizontal_shelf, mood_pill_icon, mood_tile_card, mood_tile_width,
            mood_visual_meta, pill_badge, responsive_card_grid, segmented_glass_tabs,
            skeleton_shelf, track_row,
        },
        theme::GlassPalette,
    },
};

#[derive(IntoElement)]
struct ExploreMoodGroupSection {
    app_entity: Entity<PulseMusicApp>,
    g_ix: usize,
    group_title: String,
    items: Vec<(usize, MoodItem)>,
    is_mood: bool,
    tab: DiscoverTab,
    is_filtering: bool,
    content_width: f32,
    palette: GlassPalette,
}

impl RenderOnce for ExploreMoodGroupSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let large_tiles = self.is_mood;
        let tile_w = mood_tile_width(self.content_width, large_tiles);
        let group_icon = if large_tiles {
            AppIcon::Sparkles
        } else {
            AppIcon::Disc3
        };
        let total = self.items.len();

        let genres_expanded =
            window.use_keyed_state("discover-genres-expanded", cx, |_, _| false);
        let expanded = *genres_expanded.read(cx);

        let show_see_all = self.tab == DiscoverTab::All && !self.is_filtering;
        let preview_cap = if self.is_mood {
            if self.content_width >= 1120.0 { 10 } else { 8 }
        } else if self.content_width >= 1120.0 {
            12
        } else {
            10
        };

        let show_genres_toggle =
            self.tab == DiscoverTab::Genres && !self.is_filtering && !self.is_mood && total > 18;

        let visible_count = if show_see_all {
            total.min(preview_cap)
        } else if show_genres_toggle && !expanded {
            total.min(18)
        } else {
            total
        };

        let target_tab = if self.is_mood {
            DiscoverTab::Moods
        } else {
            DiscoverTab::Genres
        };
        let app_see_all = self.app_entity.clone();
        let group_title = self.group_title.clone();
        let g_ix = self.g_ix;

        v_flex()
            .w_full()
            .min_w_0()
            .gap_3p5()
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
                                Icon::new(group_icon)
                                    .small()
                                    .text_color(palette.accent),
                            )
                            .child(
                                div()
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text_primary)
                                    .child(self.group_title),
                            ),
                    )
                    .when(show_see_all && total > preview_cap, |this| {
                        let btn_id = if self.is_mood {
                            "exp-see-all-moods"
                        } else {
                            "exp-see-all-genres"
                        };
                        this.child(
                            mood_pill_icon(
                                (btn_id, g_ix),
                                format!("See all ({total})"),
                                None,
                                Some(AppIcon::ChevronRight),
                                false,
                                palette,
                            )
                            .on_click(move |_, _, cx| {
                                app_see_all.update(cx, |app, cx| {
                                    app.discover_tab = target_tab;
                                    cx.notify();
                                });
                            }),
                        )
                    }),
            )
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .gap(px(16.))
                    .flex_wrap()
                    .children(self.items.into_iter().take(visible_count).map(|(m_ix, mood)| {
                        let meta = mood_visual_meta(
                            &mood.title,
                            Some(&group_title),
                            g_ix * 50 + m_ix,
                        );
                        let title = mood.title.clone();
                        let params = mood.params.clone();
                        let app_nav = self.app_entity.clone();
                        mood_tile_card(
                            ("mood-tile", g_ix * 100 + m_ix),
                            mood.title,
                            meta,
                            tile_w,
                            large_tiles,
                            palette,
                        )
                        .on_click(move |_, window, cx| {
                            app_nav.update(cx, |this, cx| {
                                this.navigate(
                                    Route::MoodPlaylists {
                                        title: title.clone(),
                                        params: params.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            });
                        })
                    })),
            )
            .when(show_genres_toggle, |this| {
                let toggle_state = genres_expanded.clone();
                let label = if expanded {
                    "Show fewer".to_string()
                } else {
                    format!("Show all {total} genres")
                };
                this.child(
                    h_flex().w_full().justify_center().pt_1().child(
                        frosted_pill_button(
                            ("exp-genres-toggle", g_ix),
                            if expanded {
                                AppIcon::ArrowLeft
                            } else {
                                AppIcon::ChevronRight
                            },
                            label,
                            palette,
                        )
                        .on_click(move |_, _, cx| {
                            toggle_state.update(cx, |v, _| *v = !*v);
                        }),
                    ),
                )
            })
    }
}

fn render_chart_panel(
    ns: &'static str,
    title: &'static str,
    icon: AppIcon,
    tracks: &[TrackItem],
    card_w: Option<f32>,
    show_album: bool,
    palette: GlassPalette,
    app: &mut PulseMusicApp,
    cx: &mut Context<PulseMusicApp>,
) -> Div {
    let ctx_list = tracks.to_vec();
    let play_all_list = ctx_list.clone();

    let mut panel = glass_card(palette)
        .p_4()
        .gap_3()
        .min_w_0()
        .when_some(card_w, |this, w| this.w(px(w)))
        .when(card_w.is_none(), |this| this.w_full())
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
                                .size(px(30.))
                                .rounded_lg()
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(palette.accent.opacity(0.16))
                                .border_1()
                                .border_color(palette.accent.opacity(0.32))
                                .child(Icon::new(icon).small().text_color(palette.accent)),
                        )
                        .child(
                            div()
                                .text_size(px(17.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child(title),
                        ),
                )
                .child(
                    h_flex()
                        .id((ns, 999usize))
                        .h(px(30.))
                        .px_3()
                        .gap_1p5()
                        .items_center()
                        .rounded_full()
                        .bg(palette.pill_bg)
                        .border_1()
                        .border_color(palette.subtle_border)
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.specular_border))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(first) = play_all_list.first().cloned() {
                                this.play_track(first, Some(play_all_list.clone()), false, cx);
                            }
                        }))
                        .child(Icon::new(AppIcon::Play).xsmall().text_color(palette.text_primary))
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Play All"),
                        ),
                ),
        );

    let rows = v_flex().w_full().min_w_0().gap_1().children(
        tracks.iter().enumerate().map(|(ix, tr)| {
            track_row(
                ns,
                ix,
                tr.clone(),
                ctx_list.clone(),
                true,
                show_album,
                palette,
                app,
                cx,
            )
        }),
    );

    panel = panel.child(rows);
    panel
}

fn is_moods_group(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    lower.contains("mood") || lower.contains("moment") || lower.contains("for you")
}

pub fn render_explore(
    app: &mut PulseMusicApp,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let card_w = ((content_width - 72.0) / 5.0).clamp(168.0, 198.0);
    let filter_q = app
        .discover_filter_input
        .read(cx)
        .value()
        .trim()
        .to_ascii_lowercase();
    let is_filtering = !filter_q.is_empty();

    let countries: [(&'static str, &'static str); 6] = [
        ("ZZ", "Global"),
        ("US", "US"),
        ("IN", "India"),
        ("GB", "UK"),
        ("JP", "JP"),
        ("KR", "KR"),
    ];
    let country_labels: Vec<&'static str> = countries.iter().map(|(_, name)| *name).collect();
    let active_country_ix = countries
        .iter()
        .position(|(code, _)| *code == app.config.country_code)
        .unwrap_or(0);

    let header = v_flex()
        .w_full()
        .min_w_0()
        .pt_2()
        .gap_4()
        .child(h_flex().w_full().items_center().child(page_back_pill("exp-back", palette, cx)))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_end()
                .justify_between()
                .flex_wrap()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1p5()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .text_size(px(28.))
                                        .line_height(px(32.))
                                        .font_weight(FontWeight::EXTRA_BOLD)
                                        .text_color(palette.text_primary)
                                        .child("Discover"),
                                )
                                .when(app.explore_loading && app.explore_data.is_some(), |this| {
                                    this.child(pill_badge("Updating...", palette))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(palette.text_muted)
                                .child("Regional charts, trending drops, and icon-curated moods & genres"),
                        ),
                )
                .child(
                    segmented_glass_tabs(
                        "discover-country-tabs",
                        &country_labels,
                        active_country_ix,
                        palette,
                        cx,
                        move |this, ix, _, cx| {
                            if let Some((code, _)) = countries.get(ix) {
                                this.config.country_code = (*code).to_string();
                                this.config.save();
                                this.load_explore(cx);
                                cx.notify();
                            }
                        },
                    )
                    .with_wrap(true)
                    .with_padding(4.0, 4.0)
                    .with_gap(3.0),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    segmented_glass_tabs(
                        "discover-view-tabs",
                        &DiscoverTab::LABELS,
                        app.discover_tab.index(),
                        palette,
                        cx,
                        |this, ix, _, cx| {
                            this.discover_tab = DiscoverTab::from_index(ix);
                            cx.notify();
                        },
                    )
                    .with_wrap(true)
                    .with_padding(4.0, 4.0)
                    .with_gap(4.0),
                )
                .when(app.discover_tab != DiscoverTab::Charts, |this| {
                    this.child(
                        h_flex()
                            .w(px(250.))
                            .max_w_full()
                            .h(px(36.))
                            .items_center()
                            .gap_2()
                            .px_3p5()
                            .rounded_full()
                            .bg(palette.pill_bg)
                            .border_1()
                            .border_color(palette.subtle_border)
                            .child(
                                Icon::new(AppIcon::Search)
                                    .xsmall()
                                    .text_color(palette.text_muted),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .child(
                                        Input::new(&app.discover_filter_input)
                                            .appearance(false)
                                            .bordered(false)
                                            .focus_bordered(false)
                                            .h_full()
                                            .cleanable(true),
                                    ),
                            ),
                    )
                }),
        );

    let mut page = v_flex().w_full().min_w_0().gap_6().pb_6().child(header);

    if app.explore_loading && app.explore_data.is_none() {
        return page.child(skeleton_shelf(5, palette));
    }

    let Some(data) = app.explore_data.clone() else {
        return page.child(
            glass_card(palette)
                .p_6()
                .items_center()
                .gap_3()
                .child(Icon::new(AppIcon::Compass).large().text_color(palette.accent))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child("Could not load Discover"),
                )
                .child(
                    mood_pill_icon(
                        "discover-retry",
                        "Retry",
                        Some(palette.accent),
                        Some(AppIcon::RefreshCw),
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.load_explore(cx);
                    })),
                ),
        );
    };

    let tab = app.discover_tab;
    let show_charts = (tab == DiscoverTab::All && !is_filtering) || tab == DiscoverTab::Charts;
    let show_moods = tab == DiscoverTab::All || tab == DiscoverTab::Moods;
    let show_genres = tab == DiscoverTab::All || tab == DiscoverTab::Genres;

    if show_charts && (!data.chart_songs.is_empty() || !data.trending.is_empty()) {
        if tab == DiscoverTab::All {
            let song_slice: Vec<TrackItem> = data.chart_songs.iter().take(5).cloned().collect();
            let trend_slice: Vec<TrackItem> = data.trending.iter().take(5).cloned().collect();
            let two_col = content_width >= 960.0 && !song_slice.is_empty() && !trend_slice.is_empty();
            let panel_w = two_col.then(|| ((content_width - 16.0) / 2.0 - 0.5).max(320.0));

            let mut children = Vec::new();
            if !song_slice.is_empty() {
                children.push(render_chart_panel(
                    "exp-song",
                    "Top Songs",
                    AppIcon::Flame,
                    &song_slice,
                    panel_w,
                    false,
                    palette,
                    app,
                    cx,
                ));
            }
            if !trend_slice.is_empty() {
                children.push(render_chart_panel(
                    "exp-trend",
                    "Trending Now",
                    AppIcon::TrendingUp,
                    &trend_slice,
                    panel_w,
                    false,
                    palette,
                    app,
                    cx,
                ));
            }

            let charts_row = if two_col {
                let mut row = h_flex().w_full().min_w_0().gap_4().items_start();
                for panel in children {
                    row = row.child(panel);
                }
                row.into_any_element()
            } else {
                let mut col = v_flex().w_full().min_w_0().gap_4();
                for panel in children {
                    col = col.child(panel);
                }
                col.into_any_element()
            };

            page = page.child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_3()
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text_primary)
                                    .child("Charts & Momentum"),
                            )
                            .child(
                                mood_pill_icon(
                                    "exp-see-full-charts",
                                    "Full charts",
                                    None,
                                    Some(AppIcon::ChevronRight),
                                    false,
                                    palette,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.discover_tab = DiscoverTab::Charts;
                                    cx.notify();
                                })),
                            ),
                    )
                    .child(charts_row),
            );
        } else {
            let show_alb = content_width >= 920.0;
            if !data.chart_songs.is_empty() {
                let list: Vec<TrackItem> = data.chart_songs.iter().take(12).cloned().collect();
                page = page.child(render_chart_panel(
                    "exp-song",
                    "Top Songs",
                    AppIcon::Flame,
                    &list,
                    None,
                    show_alb,
                    palette,
                    app,
                    cx,
                ));
            }
            if !data.trending.is_empty() {
                let list: Vec<TrackItem> = data.trending.iter().take(10).cloned().collect();
                page = page.child(render_chart_panel(
                    "exp-trend",
                    "Trending Now",
                    AppIcon::TrendingUp,
                    &list,
                    None,
                    false,
                    palette,
                    app,
                    cx,
                ));
            }
        }
    }

    if (show_moods || show_genres) && !data.mood_groups.is_empty() {
        let mut rendered_any_group = false;

        for (g_ix, group) in data.mood_groups.into_iter().enumerate() {
            let is_mood = is_moods_group(&group.title);
            if is_mood && !show_moods {
                continue;
            }
            if !is_mood && !show_genres {
                continue;
            }

            let filtered: Vec<(usize, MoodItem)> = group
                .items
                .into_iter()
                .enumerate()
                .filter(|(m_ix, mood)| {
                    if filter_q.is_empty() {
                        return true;
                    }
                    let meta = mood_visual_meta(&mood.title, Some(&group.title), g_ix * 50 + *m_ix);
                    mood.title.to_ascii_lowercase().contains(&filter_q)
                        || meta.subtitle.to_ascii_lowercase().contains(&filter_q)
                })
                .collect();

            if filtered.is_empty() {
                continue;
            }

            rendered_any_group = true;
            page = page.child(ExploreMoodGroupSection {
                app_entity: cx.entity().clone(),
                g_ix,
                group_title: group.title,
                items: filtered,
                is_mood,
                tab,
                is_filtering,
                content_width,
                palette,
            });
        }

        if is_filtering && !rendered_any_group {
            page = page.child(
                glass_card(palette)
                    .p_6()
                    .items_center()
                    .gap_2p5()
                    .child(Icon::new(AppIcon::Search).large().text_color(palette.text_muted))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_primary)
                            .child("No matching moods or genres"),
                    )
                    .child(
                        mood_pill_icon(
                            "clear-discover-filter",
                            "Clear filter",
                            None,
                            Some(AppIcon::X),
                            false,
                            palette,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.discover_filter_input
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            cx.notify();
                        })),
                    ),
            );
        }
    }

    if show_charts && !data.chart_artists.is_empty() {
        page = page.child(
            v_flex()
                .w_full()
                .min_w_0()
                .gap_4()
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .child(Icon::new(AppIcon::Users).small().text_color(palette.accent))
                        .child(
                            div()
                                .text_size(px(19.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Top Artists"),
                        ),
                )
                .child(horizontal_shelf(
                    "exp-artists",
                    &data.chart_artists[..data.chart_artists.len().min(14)],
                    card_w,
                    palette,
                    cx,
                )),
        );
    }

    page
}

pub fn render_mood_playlists(
    app: &mut PulseMusicApp,
    title: String,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let meta = mood_visual_meta(&title, None, 0);
    let icon_color = hsla(
        meta.tint.h,
        meta.tint.s,
        if palette.is_dark {
            meta.tint.l.max(0.68)
        } else {
            meta.tint.l.min(0.42)
        },
        1.0,
    );

    let header = glass_card(palette)
        .relative()
        .w_full()
        .min_w_0()
        .p_5()
        .overflow_hidden()
        .child(div().absolute().inset_0().bg(linear_gradient(
            125.,
            linear_color_stop(
                meta.tint
                    .opacity(if palette.is_dark { 0.16 } else { 0.11 }),
                0.0,
            ),
            linear_color_stop(meta.tint.opacity(0.0), 0.72),
        )))
        .child(
            h_flex()
                .relative()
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
                        .child(
                            div()
                                .size(px(52.))
                                .flex_shrink_0()
                                .rounded(px(15.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(meta
                                    .tint
                                    .opacity(if palette.is_dark { 0.22 } else { 0.16 }))
                                .border_1()
                                .border_color(meta.tint.opacity(0.44))
                                .child(Icon::new(meta.icon).large().text_color(icon_color)),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap_2()
                                        .child(pill_badge("Moods & Genres", palette))
                                        .when(!app.mood_loading && !app.mood_playlists.is_empty(), |this| {
                                            this.child(pill_badge(
                                                format!("{} playlists", app.mood_playlists.len()),
                                                palette,
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(28.))
                                        .line_height(px(32.))
                                        .font_weight(FontWeight::EXTRA_BOLD)
                                        .text_color(palette.text_primary)
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(palette.text_muted)
                                        .child(meta.subtitle),
                                ),
                        ),
                )
                .child(
                    mood_pill_icon(
                        "mood-back-discover",
                        "All Moods & Genres",
                        Some(meta.tint),
                        Some(AppIcon::ArrowLeft),
                        false,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.navigate(Route::Explore, window, cx);
                    })),
                ),
        );

    let mut page = v_flex()
        .w_full()
        .min_w_0()
        .pt_2()
        .gap_6()
        .child(h_flex().w_full().items_center().child(page_back_pill("mood-back", palette, cx)))
        .child(header);

    if app.mood_loading {
        page = page.child(skeleton_shelf(5, palette));
    } else {
        let items = app.mood_playlists.clone();
        page = page.child(responsive_card_grid("mood-pl", &items, content_width, palette, cx));
    }
    page
}
