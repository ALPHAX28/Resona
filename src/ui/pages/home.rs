use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    base::{Spring, spring},
    component::{ActiveTheme as _, Icon, Sizable, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use super::canvas_page_shell;
use crate::{
    app_state::{LibraryTab, PulseMusicApp, Route},
    models::{ArtistRef, MediaCardItem, TrackItem},
    ui::{
        components::{
            cover_art, glass_card, glass_cta_pill, horizontal_shelf, horizontal_track_shelf,
            media_backdrop_fallback, mood_pill_icon, mood_visual_meta, pill_badge,
            primary_cta_pill, skeleton_shelf,
        },
        theme::GlassPalette,
    },
};

pub fn hero_hd_url(url: &str) -> String {
    if (url.contains("googleusercontent.com") || url.contains("yt3.ggpht.com"))
        && let Some(eq_idx) = url.rfind('=')
    {
        return format!("{}=w1080-h1080-l95-rj", &url[..eq_idx]);
    }
    url.to_string()
}

#[derive(IntoElement)]
struct AnimatedHeroDot {
    ix: usize,
    selected: bool,
    palette: GlassPalette,
}

impl RenderOnce for AnimatedHeroDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let width_policy = Spring::new(Duration::from_millis(240))
            .with_damping(0.84)
            .with_epsilon(0.1);
        let width = spring(
            ElementId::from(("hero-dot-w", self.ix)),
            if self.selected { 28.0f32 } else { 7.0f32 },
            width_policy,
            window,
            cx,
        );
        let alpha = spring(
            ElementId::from(("hero-dot-a", self.ix)),
            if self.selected { 1.0f32 } else { 0.42f32 },
            cx.theme().motion_tokens().spring_control,
            window,
            cx,
        );
        let fill = if self.selected {
            self.palette.cta_bg.opacity(alpha.clamp(0.45, 1.0))
        } else {
            self.palette.text_muted.opacity(alpha.clamp(0.28, 0.95))
        };

        div()
            .h(px(7.))
            .w(px(width.max(7.0)))
            .rounded_full()
            .bg(fill)
            .hover(|s| s.bg(self.palette.text_primary.opacity(0.85)))
    }
}

pub fn render(
    app: &mut PulseMusicApp,
    viewport_width: f32,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let moods = ["Energize", "Focus", "Relax", "Workout", "Chill", "+ More"];
    let hero_h = if viewport_width < 920.0 { 520.0 } else { 620.0 };
    let card_w = ((content_width - 80.0) / 5.0).clamp(212.0, 246.0);

    let mut hero_candidates: Vec<MediaCardItem> = Vec::new();
    for shelf in &app.home_shelves {
        for item in &shelf.items {
            if item.thumbnail_url.is_some() && !hero_candidates.iter().any(|c| c.id == item.id) {
                hero_candidates.push(item.clone());
                if hero_candidates.len() >= 6 {
                    break;
                }
            }
        }
        if hero_candidates.len() >= 6 {
            break;
        }
    }
    if hero_candidates.len() < 6
        && let Some(exp) = &app.explore_data
    {
        for item in &exp.chart_videos {
            if item.thumbnail_url.is_some() && !hero_candidates.iter().any(|c| c.id == item.id) {
                hero_candidates.push(item.clone());
                if hero_candidates.len() >= 6 {
                    break;
                }
            }
        }
    }

    let total_heroes = hero_candidates.len().max(1);
    let day_seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as usize)
        .unwrap_or(0);
    let active_ix = (app.hero_index + day_seed) % total_heroes;
    let featured = hero_candidates.get(active_ix).cloned();
    let preview_cards: Vec<(usize, MediaCardItem)> = (1..=2)
        .filter_map(|offset| {
            let idx = (active_ix + offset) % total_heroes;
            hero_candidates
                .get(idx)
                .filter(|_| hero_candidates.len() > offset)
                .cloned()
                .map(|c| (idx, c))
        })
        .collect();

    let hero_title = featured
        .as_ref()
        .map(|f| f.title.to_uppercase())
        .unwrap_or_else(|| "MIDNIGHT HORIZONS".to_string());
    let hero_subtitle = featured
        .as_ref()
        .map(|f| {
            if f.subtitle.is_empty() {
                "Atmospheric mixes, featured albums, artists, and synced lossless soundscapes."
                    .to_string()
            } else {
                f.subtitle.clone()
            }
        })
        .unwrap_or_else(|| {
            "Curated soundscapes, featured releases, live radio mixes, and synced lyrics in frosted obsidian."
                .to_string()
        });
    let hero_badge = featured
        .as_ref()
        .map(|f| format!("{} · FEATURED SPOTLIGHT", f.kind.to_uppercase()))
        .unwrap_or_else(|| "FEATURED MIX · HI-RES".to_string());
    let hero_art = featured
        .as_ref()
        .and_then(|f| f.thumbnail_url.as_deref())
        .map(hero_hd_url);
    let hero_showcase_click = featured.clone();
    let featured_play = featured.clone();
    let featured_secondary = featured.clone();
    let secondary_label = if featured.as_ref().and_then(|f| f.video_id.as_ref()).is_some() {
        "Add to Queue"
    } else {
        "Explore Pick"
    };
    let secondary_icon = if featured.as_ref().and_then(|f| f.video_id.as_ref()).is_some() {
        AppIcon::ListPlus
    } else {
        AppIcon::Compass
    };

    // Seamless atmospheric hero canvas blending cleanly into canvas_obsidian on all four edges
    let hero_bg_opacity = if palette.is_dark { 0.46 } else { 0.30 };
    let hero_art_bg = hero_art.clone();
    let hero = div()
        .relative()
        .w_full()
        .min_h(px(hero_h))
        .overflow_hidden()
        .bg(palette.canvas_obsidian)
        .when_some(hero_art_bg, |this, art_url| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .child({
                        let hero_img_id = SharedString::from(format!("hero-bg:{art_url}"));
                        img(art_url)
                            .id(hero_img_id)
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .with_loading(move || media_backdrop_fallback(palette))
                            .with_fallback(move || media_backdrop_fallback(palette))
                    })
                    .with_animation(
                        ("hero-bg-fade", active_ix),
                        Animation::new(Duration::from_millis(520)).with_easing(ease_out_quint()),
                        move |el, d| el.opacity(hero_bg_opacity * (0.15 + 0.85 * d)),
                    ),
            )
        })
        // Left-to-right readability veil (smooth transition from copy side into ambient art)
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                90.,
                linear_color_stop(palette.canvas_obsidian, 0.0),
                linear_color_stop(
                    palette
                        .canvas_obsidian
                        .opacity(if palette.is_dark { 0.12 } else { 0.28 }),
                    0.74,
                ),
            )),
        )
        // Right-edge fade so the artwork dissolves smoothly before the window border
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                270.,
                linear_color_stop(
                    palette
                        .canvas_obsidian
                        .opacity(if palette.is_dark { 0.90 } else { 0.92 }),
                    0.0,
                ),
                linear_color_stop(palette.canvas_obsidian.opacity(0.0), 0.42),
            )),
        )
        // Top header integration vignette
        .child(
            div().absolute().top_0().left_0().right_0().h(px(200.)).bg(linear_gradient(
                180.,
                linear_color_stop(
                    palette
                        .canvas_obsidian
                        .opacity(if palette.is_dark { 0.88 } else { 0.94 }),
                    0.0,
                ),
                linear_color_stop(palette.canvas_obsidian.opacity(0.0), 1.0),
            )),
        )
        // Extra-tall gradual bottom horizon dissolve reaching 100% canvas_obsidian before hero ends
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(hero_h * 0.72))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(palette.canvas_obsidian.opacity(0.0), 0.0),
                    linear_color_stop(palette.canvas_obsidian, 0.88),
                )),
        )
        .child(
            h_flex()
                .relative()
                .w_full()
                .min_h(px(hero_h))
                .pt(px(112.))
                .pb_10()
                .px_8()
                .items_end()
                .justify_between()
                .gap_8()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(300.))
                        .max_w(px(690.))
                        .gap_4()
                        .child(
                            v_flex()
                                .gap_4()
                                .child(h_flex().items_center().child(pill_badge(hero_badge, palette)))
                                .child(
                                    div()
                                        .text_size(px(if viewport_width < 920.0 { 40. } else { 54. }))
                                        .line_height(px(if viewport_width < 920.0 { 44. } else { 58. }))
                                        .font_weight(FontWeight::BLACK)
                                        .text_color(palette.text_primary)
                                        .child(hero_title),
                                )
                                .child(
                                    div()
                                        .max_w(px(560.))
                                        .text_size(px(15.5))
                                        .line_height(px(22.))
                                        .text_color(palette.text_muted)
                                        .child(hero_subtitle),
                                )
                                .with_animation(
                                    ("hero-copy-in", active_ix),
                                    Animation::new(Duration::from_millis(320))
                                        .with_easing(ease_out_quint()),
                                    |el, d| el.opacity(0.2 + 0.8 * d).mt(px((1.0 - d) * 10.0)),
                                ),
                        )
                        .child(
                            h_flex()
                                .pt_1()
                                .gap_3p5()
                                .flex_wrap()
                                .items_center()
                                .child(
                                    primary_cta_pill("hero-play-now", AppIcon::Play, "Play Now", palette)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Some(card) = &featured_play {
                                                this.open_card(card, window, cx);
                                            } else if let Some(first) = this
                                                .home_shelves
                                                .first()
                                                .and_then(|s| s.tracks.first())
                                                .cloned()
                                            {
                                                this.play_track(first, None, true, cx);
                                            }
                                        })),
                                )
                                .child(
                                    glass_cta_pill(
                                        "hero-more-info",
                                        secondary_icon,
                                        secondary_label,
                                        false,
                                        palette,
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if let Some(card) = &featured_secondary {
                                            if let Some(vid) = &card.video_id {
                                                let tr = TrackItem {
                                                    video_id: vid.clone(),
                                                    title: card.title.clone(),
                                                    artists: vec![ArtistRef {
                                                        name: card.subtitle.clone(),
                                                        id: None,
                                                    }],
                                                    thumbnail_url: card.thumbnail_url.clone(),
                                                    is_explicit: card.is_explicit,
                                                    ..Default::default()
                                                };
                                                this.enqueue_end(tr, window, cx);
                                            } else {
                                                this.open_card(card, window, cx);
                                            }
                                        } else {
                                            this.navigate(Route::Explore, window, cx);
                                        }
                                    })),
                                ),
                        )
                        .child(
                            h_flex()
                                .pt_1()
                                .gap_2p5()
                                .flex_wrap()
                                .children(moods.into_iter().enumerate().map(|(ix, m)| {
                                    let is_more = m == "+ More";
                                    let (ic, tint) = if is_more {
                                        (AppIcon::Compass, palette.accent)
                                    } else {
                                        let meta = mood_visual_meta(m, Some("moods"), ix);
                                        (meta.icon, meta.tint)
                                    };
                                    mood_pill_icon(
                                        ("home-mood-chip", ix),
                                        m,
                                        Some(tint),
                                        Some(ic),
                                        false,
                                        palette,
                                    )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if is_more {
                                                this.navigate(Route::Explore, window, cx);
                                            } else {
                                                let q = m.to_string();
                                                this.search_input.update(cx, |s, cx| {
                                                    s.set_value(q.clone(), window, cx)
                                                });
                                                this.open_unified_search(window, cx);
                                                this.fetch_live_search(q, cx);
                                            }
                                        }))
                                })),
                        )
                        .when(total_heroes > 1, |this| {
                            this.child(
                                h_flex()
                                    .pt_1()
                                    .items_center()
                                    .gap_1p5()
                                    .children((0..total_heroes).map(|dot_ix| {
                                        let selected = dot_ix == active_ix;
                                        div()
                                            .id(("hero-dot", dot_ix))
                                            .py_1()
                                            .px_0p5()
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.hero_index = dot_ix;
                                                this.last_hero_advance = std::time::Instant::now();
                                                cx.notify();
                                            }))
                                            .child(AnimatedHeroDot {
                                                ix: dot_ix,
                                                selected,
                                                palette,
                                            })
                                    })),
                            )
                        }),
                )
                // Right-edge crisp HD un-zoomed spotlight artwork + 2 frosted switcher pills
                .when(viewport_width >= 960.0, |this| {
                    let hd_cover_px = if viewport_width >= 1180.0 { 224.0 } else { 196.0 };
                    this.child(
                        h_flex()
                            .flex_shrink_0()
                            .items_end()
                            .gap_4()
                            .when_some(hero_art.as_deref(), |row, cover_url| {
                                let open_item = hero_showcase_click.clone();
                                row.child(
                                    div()
                                        .id("hero-spotlight-cover")
                                        .p_1p5()
                                        .rounded(px(26.))
                                        .bg(palette.dock_bg)
                                        .border_1()
                                        .border_color(palette.specular_border)
                                        .shadow_2xl()
                                        .occlude()
                                        .cursor_pointer()
                                        .hover(|s| s.border_color(palette.active_ring))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.stop_propagation();
                                            if let Some(card) = &open_item {
                                                this.open_card(card, window, cx);
                                            }
                                        }))
                                        .child(cover_art(
                                            Some(cover_url),
                                            hd_cover_px,
                                            20.0,
                                            palette,
                                        ))
                                        .with_animation(
                                            ("hero-cover-in", active_ix),
                                            Animation::new(Duration::from_millis(320))
                                                .with_easing(ease_out_quint()),
                                            |el, d| el.opacity(0.35 + 0.65 * d),
                                        ),
                                )
                            })
                            .when(viewport_width >= 1120.0 && !preview_cards.is_empty(), |row| {
                                row.child(
                                    v_flex()
                                        .flex_shrink_0()
                                        .gap_2p5()
                                        .children(preview_cards.into_iter().enumerate().map(|(stack_slot, (target_ix, card))| {
                                            h_flex()
                                                .id(("hero-stack", target_ix))
                                                .w(px(232.))
                                                .h(px(74.))
                                                .p_2()
                                                .gap_3()
                                                .items_center()
                                                .rounded(px(18.))
                                                .bg(palette.dock_bg)
                                                .border_1()
                                                .border_color(palette.specular_border)
                                                .shadow_xl()
                                                .occlude()
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(palette.active_ring).bg(palette.card_hover_bg))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.hero_index = target_ix;
                                                    this.last_hero_advance = std::time::Instant::now();
                                                    cx.notify();
                                                }))
                                                .child(cover_art(
                                                    card.thumbnail_url.as_deref(),
                                                    54.0,
                                                    12.0,
                                                    palette,
                                                ))
                                                .child(
                                                    v_flex()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .gap_0p5()
                                                        .child(
                                                            div()
                                                                .truncate()
                                                                .text_size(px(13.))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(palette.text_primary)
                                                                .child(card.title),
                                                        )
                                                        .child(
                                                            div()
                                                                .truncate()
                                                                .text_size(px(11.5))
                                                                .text_color(palette.text_muted)
                                                                .child(if card.subtitle.is_empty() {
                                                                    card.kind.to_uppercase()
                                                                } else {
                                                                    card.subtitle
                                                                }),
                                                        ),
                                                )
                                                .with_animation(
                                                    ("hero-stack-in", active_ix * 10 + stack_slot),
                                                    Animation::new(Duration::from_millis(260 + stack_slot as u64 * 60))
                                                        .with_easing(ease_out_quint()),
                                                    |el, d| el.opacity(0.35 + 0.65 * d),
                                                )
                                        })),
                                )
                            }),
                    )
                }),
        );

    let mut body = v_flex().w_full().min_w_0().px_8().gap_9();

    if app.home_loading && app.home_shelves.is_empty() {
        body = body
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(palette.text_primary)
                    .child("Curating Your Spotlight..."),
            )
            .child(skeleton_shelf(5, palette))
            .child(skeleton_shelf(5, palette));
        return canvas_page_shell(
            palette,
            v_flex()
                .w_full()
                .child(hero)
                .child(body.mt(px(-24.))),
        );
    }

    if let Some(err) = &app.home_error {
        body = body.child(
            glass_card(palette)
                .p_5()
                .gap_3()
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child("Could not refresh home feed"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(palette.text_muted)
                        .child(err.clone()),
                )
                .child(
                    h_flex().child(
                        primary_cta_pill("home-retry", AppIcon::RefreshCw, "Retry Feed", palette)
                            .on_click(cx.listener(|this, _, _, cx| this.load_home(cx))),
                    ),
                ),
        );
    }

    if !app.config.recently_played.is_empty() {
        let recent_header = h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap_4()
            .child(
                div()
                    .text_size(px(26.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(palette.text_primary)
                    .child("Recently Played"),
            )
            .child(
                h_flex()
                    .id("home-recent-view-all")
                    .items_center()
                    .gap_1p5()
                    .cursor_pointer()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.text_muted)
                    .hover(|s| s.text_color(palette.text_primary))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.library_tab = LibraryTab::Recent;
                        this.navigate(Route::Library, window, cx);
                    }))
                    .child("View all")
                    .child(Icon::new(AppIcon::ChevronRight).small()),
            );

        body = body.child(
            v_flex()
                .w_full()
                .gap_4()
                .child(recent_header)
                .child(horizontal_track_shelf(
                    "home-recent-played",
                    &app.config.recently_played,
                    card_w,
                    palette,
                    cx,
                )),
        );
    }

    let top_header = h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap_4()
        .child(
            div()
                .text_size(px(26.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child("Top Picks"),
        )
        .child(
            h_flex()
                .id("home-view-more")
                .items_center()
                .gap_1p5()
                .cursor_pointer()
                .text_size(px(13.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.text_muted)
                .hover(|s| s.text_color(palette.text_primary))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.navigate(Route::Explore, window, cx);
                }))
                .child("View more")
                .child(Icon::new(AppIcon::ChevronRight).small()),
        );

    let mut top_songs: Vec<TrackItem> = app
        .home_shelves
        .iter()
        .flat_map(|s| s.tracks.iter().cloned())
        .take(12)
        .collect();
    if top_songs.is_empty()
        && let Some(exp) = &app.explore_data
    {
        top_songs = exp.chart_songs.iter().take(12).cloned().collect();
    }

    let top_albums: Vec<MediaCardItem> = app
        .home_shelves
        .iter()
        .flat_map(|s| s.items.iter().cloned())
        .filter(|c| c.kind != "artist")
        .take(14)
        .collect();

    let top_body: AnyElement = if !top_songs.is_empty() {
        horizontal_track_shelf("top-pick-song", &top_songs, card_w, palette, cx).into_any_element()
    } else {
        horizontal_shelf("top-pick-alb", &top_albums, card_w, palette, cx).into_any_element()
    };

    body = body.child(
        v_flex()
            .w_full()
            .gap_4()
            .child(top_header)
            .child(top_body),
    );

    let shelves = app.home_shelves.clone();
    let trending_pos = shelves
        .iter()
        .position(|s| s.title.to_ascii_lowercase().contains("trending") && !s.tracks.is_empty());
    let new_releases_pos = shelves.iter().position(|s| {
        let low = s.title.to_ascii_lowercase();
        (low.contains("new") && (low.contains("album") || low.contains("single") || low.contains("release")))
            && !s.items.is_empty()
    });

    // Build ordered shelf indices: Trending first (right under Top Picks), then New albums & singles, then remaining shelves
    let mut ordered: Vec<(usize, crate::models::CatalogShelf)> = Vec::new();
    let mut used = std::collections::HashSet::new();
    if let Some(ix) = trending_pos {
        used.insert(ix);
        ordered.push((ix, shelves[ix].clone()));
    }
    if let Some(ix) = new_releases_pos
        && used.insert(ix)
    {
        ordered.push((ix, shelves[ix].clone()));
    }
    for (s_ix, shelf) in shelves.into_iter().enumerate() {
        if used.contains(&s_ix) {
            continue;
        }
        if s_ix == 0 && !top_songs.is_empty() && !shelf.tracks.is_empty() {
            continue;
        }
        ordered.push((s_ix, shelf));
    }

    for (order_ix, (s_ix, shelf)) in ordered.into_iter().enumerate() {
        let is_trending = shelf.title.to_ascii_lowercase().contains("trending") && !shelf.tracks.is_empty();
        let mut section = v_flex().w_full().gap_4().child(
            h_flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(24.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child(shelf.title.clone()),
                )
                .when(!shelf.tracks.is_empty(), |this| {
                    let tracks = shelf.tracks.clone();
                    this.child(
                        h_flex()
                            .id(("shelf-play-all", s_ix))
                            .items_center()
                            .gap_1p5()
                            .px_3p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(palette.pill_bg)
                            .border_1()
                            .border_color(palette.subtle_border)
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.specular_border))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(first) = tracks.first().cloned() {
                                    this.play_track(first, Some(tracks.clone()), false, cx);
                                }
                            }))
                            .child(Icon::new(AppIcon::Play).xsmall().text_color(palette.text_primary))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.text_primary)
                                    .child("Play All"),
                            ),
                    )
                }),
        );

        let shelf_body: AnyElement = if is_trending {
            let trend_tracks: Vec<TrackItem> = shelf.tracks.iter().take(8).cloned().collect();
            let queue_ctx = shelf.tracks.clone();
            let left_col: Vec<(usize, TrackItem)> = trend_tracks
                .iter()
                .cloned()
                .enumerate()
                .filter(|(i, _)| i % 2 == 0)
                .collect();
            let right_col: Vec<(usize, TrackItem)> = trend_tracks
                .iter()
                .cloned()
                .enumerate()
                .filter(|(i, _)| i % 2 == 1)
                .collect();
            let render_col = |items: Vec<(usize, TrackItem)>,
                              col_id: &'static str,
                              queue_ctx: Vec<TrackItem>,
                              palette: GlassPalette,
                              cx: &mut Context<PulseMusicApp>| {
                v_flex().flex_1().min_w_0().gap_2().children(items.into_iter().map(
                    |(rank_ix, tr)| {
                        let play_tr = tr.clone();
                        let q_click = queue_ctx.clone();
                        h_flex()
                            .id((col_id, rank_ix))
                            .w_full()
                            .p_2p5()
                            .gap_3()
                            .items_center()
                            .rounded(px(14.))
                            .bg(palette.card_bg)
                            .border_1()
                            .border_color(palette.subtle_border)
                            .cursor_pointer()
                            .hover(|s| {
                                s.bg(palette.card_hover_bg)
                                    .border_color(palette.specular_border)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.play_track(play_tr.clone(), Some(q_click.clone()), false, cx);
                            }))
                            .child(
                                div()
                                    .w(px(24.))
                                    .text_center()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::EXTRA_BOLD)
                                    .text_color(if rank_ix < 3 {
                                        palette.accent
                                    } else {
                                        palette.text_muted
                                    })
                                    .child(format!("{}", rank_ix + 1)),
                            )
                            .child(cover_art(tr.thumbnail_url.as_deref(), 46., 10., palette))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(13.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(palette.text_primary)
                                            .child(tr.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(12.))
                                            .text_color(palette.text_muted)
                                            .child(tr.artist_line()),
                                    ),
                            )
                    },
                ))
            };
            h_flex()
                .w_full()
                .gap_3()
                .items_start()
                .child(render_col(left_col, "trend-l", queue_ctx.clone(), palette, cx))
                .child(render_col(right_col, "trend-r", queue_ctx, palette, cx))
                .into_any_element()
        } else if !shelf.tracks.is_empty() && shelf.items.is_empty() {
            horizontal_track_shelf(
                match order_ix {
                    0 => "home-ts0",
                    1 => "home-ts1",
                    2 => "home-ts2",
                    3 => "home-ts3",
                    4 => "home-ts4",
                    5 => "home-ts5",
                    6 => "home-ts6",
                    7 => "home-ts7",
                    _ => "home-tsx",
                },
                &shelf.tracks,
                card_w,
                palette,
                cx,
            )
            .into_any_element()
        } else if order_ix % 4 == 2 && shelf.items.len() >= 5 {
            // Editorial Mosaic Bento Grid (featured hero card left + 2x2 compact grid right)
            let hero_card = shelf.items[0].clone();
            let side_cards: Vec<MediaCardItem> = shelf.items.iter().skip(1).take(4).cloned().collect();
            let hero_click = hero_card.clone();
            let hero_art = hero_card.thumbnail_url.clone().unwrap_or_default();
            h_flex()
                .w_full()
                .gap_3()
                .items_stretch()
                .child(
                    div()
                        .id(("home-bento-hero", order_ix))
                        .relative()
                        .flex_1()
                        .min_h(px(210.))
                        .rounded(px(18.))
                        .overflow_hidden()
                        .border_1()
                        .border_color(palette.specular_border)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_card(&hero_click, window, cx);
                        }))
                        .child(
                            img(hero_art)
                                .size_full()
                                .object_fit(ObjectFit::Cover),
                        )
                        .child(
                            div().absolute().inset_0().bg(linear_gradient(
                                180.,
                                linear_color_stop(hsla(0., 0., 0., 0.05), 0.2),
                                linear_color_stop(hsla(0., 0., 0., 0.85), 1.0),
                            )),
                        )
                        .child(
                            v_flex()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .p_4()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(18.))
                                        .font_weight(FontWeight::EXTRA_BOLD)
                                        .text_color(gpui_kit::white())
                                        .truncate()
                                        .child(hero_card.title),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(gpui_kit::white().opacity(0.8))
                                        .truncate()
                                        .child(hero_card.subtitle),
                                ),
                        ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .gap_3()
                        .children(side_cards.chunks(2).enumerate().map(|(r_ix, pair)| {
                            h_flex()
                                .flex_1()
                                .gap_3()
                                .children(pair.iter().cloned().enumerate().map(|(c_ix, card)| {
                                    let click_card = card.clone();
                                    let thumb = card.thumbnail_url.clone();
                                    h_flex()
                                        .id(("home-bento-tile", order_ix * 10 + r_ix * 2 + c_ix))
                                        .flex_1()
                                        .min_w_0()
                                        .p_2p5()
                                        .gap_2p5()
                                        .items_center()
                                        .rounded(px(14.))
                                        .bg(palette.card_bg)
                                        .border_1()
                                        .border_color(palette.subtle_border)
                                        .cursor_pointer()
                                        .hover(|s| {
                                            s.bg(palette.card_hover_bg)
                                                .border_color(palette.specular_border)
                                        })
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_card(&click_card, window, cx);
                                        }))
                                        .child(cover_art(thumb.as_deref(), 54., 10., palette))
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(13.))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(palette.text_primary)
                                                        .child(card.title),
                                                )
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(11.5))
                                                        .text_color(palette.text_muted)
                                                        .child(card.subtitle),
                                                ),
                                        )
                                }))
                        })),
                )
                .into_any_element()
        } else if order_ix % 4 == 3 && shelf.items.len() >= 3 {
            // Wide Landscape Showcase Row
            h_flex()
                .w_full()
                .gap_3()
                .children(shelf.items.iter().take(3).cloned().enumerate().map(|(w_ix, card)| {
                    let click_card = card.clone();
                    let thumb = card.thumbnail_url.clone().unwrap_or_default();
                    div()
                        .id(("home-wide-card", order_ix * 10 + w_ix))
                        .relative()
                        .flex_1()
                        .h(px(152.))
                        .rounded(px(16.))
                        .overflow_hidden()
                        .border_1()
                        .border_color(palette.subtle_border)
                        .cursor_pointer()
                        .hover(|s| s.border_color(palette.specular_border))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_card(&click_card, window, cx);
                        }))
                        .child(img(thumb).size_full().object_fit(ObjectFit::Cover))
                        .child(
                            div().absolute().inset_0().bg(linear_gradient(
                                180.,
                                linear_color_stop(hsla(0., 0., 0., 0.08), 0.15),
                                linear_color_stop(hsla(0., 0., 0., 0.86), 1.0),
                            )),
                        )
                        .child(
                            v_flex()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .p_3p5()
                                .gap_0p5()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(14.5))
                                        .font_weight(FontWeight::EXTRA_BOLD)
                                        .text_color(gpui_kit::white())
                                        .child(card.title),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(11.5))
                                        .text_color(gpui_kit::white().opacity(0.8))
                                        .child(card.subtitle),
                                ),
                        )
                }))
                .into_any_element()
        } else {
            horizontal_shelf(
                match order_ix {
                    0 => "home-c0",
                    1 => "home-c1",
                    2 => "home-c2",
                    3 => "home-c3",
                    4 => "home-c4",
                    5 => "home-c5",
                    6 => "home-c6",
                    7 => "home-c7",
                    8 => "home-c8",
                    9 => "home-c9",
                    10 => "home-c10",
                    _ => "home-cx",
                },
                &shelf.items,
                card_w,
                palette,
                cx,
            )
            .into_any_element()
        };

        section = section.child(shelf_body);
        body = body.child(section);
    }

    // Vibrant Explore by Vibe Bento Grid on Desktop Home
    let bento_vibes: [(&str, &str, gpui_kit::Hsla, gpui_kit::Hsla); 6] = [
        ("Romance", "Warm & soulful", hsla(0.96, 0.78, 0.50, 0.52), hsla(0.96, 0.76, 0.28, 0.72)),
        ("Party", "High energy", hsla(0.09, 0.90, 0.50, 0.50), hsla(0.06, 0.85, 0.30, 0.72)),
        ("Chill", "Easy listening", hsla(0.55, 0.85, 0.48, 0.50), hsla(0.57, 0.82, 0.28, 0.72)),
        ("Late Night", "After hours", hsla(0.76, 0.78, 0.56, 0.50), hsla(0.76, 0.75, 0.28, 0.72)),
        ("Commute", "Road trip", hsla(0.43, 0.76, 0.42, 0.50), hsla(0.44, 0.74, 0.24, 0.72)),
        ("Feel Good", "Bright vibes", hsla(0.90, 0.78, 0.56, 0.50), hsla(0.90, 0.74, 0.30, 0.72)),
    ];
    body = body.child(
        v_flex()
            .w_full()
            .gap_3p5()
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(palette.text_primary)
                    .child("Explore by Vibe"),
            )
            .children(bento_vibes.chunks(3).enumerate().map(|(r_ix, row)| {
                h_flex()
                    .w_full()
                    .gap_3()
                    .children(row.iter().enumerate().map(|(c_ix, &(label, sub, c1, c2))| {
                        let mood_label = label.to_string();
                        v_flex()
                            .id(("home-vibe-bento", r_ix * 3 + c_ix))
                            .flex_1()
                            .h(px(86.))
                            .p_4()
                            .justify_center()
                            .gap_0p5()
                            .rounded(px(16.))
                            .bg(linear_gradient(135., linear_color_stop(c1, 0.0), linear_color_stop(c2, 1.0)))
                            .border_1()
                            .border_color(gpui_kit::white().opacity(0.16))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.92))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let matched = this.explore_data.as_ref().and_then(|exp| {
                                    exp.mood_groups
                                        .iter()
                                        .flat_map(|g| g.items.iter())
                                        .find(|m| {
                                            m.title
                                                .to_ascii_lowercase()
                                                .contains(&mood_label.to_ascii_lowercase())
                                        })
                                        .map(|m| (m.title.clone(), m.params.clone()))
                                });
                                if let Some((title, params)) = matched {
                                    this.navigate(Route::MoodPlaylists { title, params }, window, cx);
                                } else {
                                    this.navigate(Route::Explore, window, cx);
                                }
                            }))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::EXTRA_BOLD)
                                    .text_color(gpui_kit::white())
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(gpui_kit::white().opacity(0.84))
                                    .child(sub),
                            )
                    }))
            })),
    );

    canvas_page_shell(
        palette,
        v_flex()
            .w_full()
            .child(hero)
            .child(body.mt(px(-24.))),
    )
}
