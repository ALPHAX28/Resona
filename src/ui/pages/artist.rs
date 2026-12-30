use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use super::{canvas_page_shell, page_back_pill};
use crate::{
    app_state::{PulseMusicApp, Route},
    ui::{
        components::{
            cover_art, detail_hero_shell, glass_cta_pill, horizontal_shelf, mood_pill,
            pill_badge, primary_cta_pill, skeleton_shelf, track_row, truncate_words,
        },
        theme::GlassPalette,
    },
};

pub fn render(
    app: &mut PulseMusicApp,
    vw: f32,
    content_width: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);

    if app.artist_loading && app.artist_detail.is_none() {
        return v_flex()
            .w_full()
            .min_w_0()
            .pt(px(84.))
            .px_8()
            .gap_5()
            .child(h_flex().child(page_back_pill("art-back-loading", palette, cx)))
            .child(skeleton_shelf(5, palette));
    }

    let Some(artist) = app.artist_detail.clone() else {
        return v_flex()
            .w_full()
            .min_w_0()
            .pt(px(84.))
            .px_8()
            .gap_4()
            .child(h_flex().child(page_back_pill("art-back-empty", palette, cx)))
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(palette.text_muted)
                    .child("Artist not loaded"),
            );
    };

    let cover_sz = if vw < 820.0 { 120.0 } else { 144.0 };
    let card_w = ((content_width - 72.0) / 5.0).clamp(168.0, 198.0);
    let followed = app.is_artist_followed(&artist.channel_id);
    let artist_for_follow = artist.clone();
    let has_mix_source = artist.shuffle_id.is_some()
        || artist.radio_id.is_some()
        || !artist.top_songs.is_empty();
    let top_songs_all = artist.top_songs.clone();
    let songs_browse_id = artist.songs_browse_id.clone();

    let hero = detail_hero_shell(
        artist.thumbnail_url.as_deref(),
        palette,
        v_flex()
            .w_full()
            .min_w_0()
            .pt_2()
            .gap_5()
            .child(h_flex().w_full().items_center().child(page_back_pill("art-back", palette, cx)))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_6()
                    .flex_wrap()
            .child(
                div()
                    .rounded_full()
                    .shadow_xl()
                    .child(cover_art(
                        artist.thumbnail_url.as_deref(),
                        cover_sz,
                        cover_sz * 0.5,
                        palette,
                    )),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(260.))
                    .gap_2p5()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(pill_badge("Artist", palette)),
                    )
                    .child(
                        div()
                            .text_size(px(if vw < 820.0 { 28. } else { 36. }))
                            .line_height(px(if vw < 820.0 { 32. } else { 40. }))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(palette.text_primary)
                            .child(artist.name.clone()),
                    )
                    .when_some(artist.description.clone(), |this, desc| {
                        this.child(
                            div()
                                .max_w(px(640.))
                                .text_size(px(13.))
                                .line_height(px(18.))
                                .text_color(palette.text_muted)
                                .child(truncate_words(&desc, 165)),
                        )
                    })
                    .child(
                        h_flex()
                            .pt_1()
                            .gap_2p5()
                            .flex_wrap()
                            .items_center()
                            .when(!top_songs_all.is_empty(), |this| {
                                let tracks = top_songs_all.clone();
                                this.child(
                                    primary_cta_pill("art-play-top", AppIcon::Play, "Play Top", palette)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Some(first) = tracks.first().cloned() {
                                                this.shuffle = false;
                                                this.play_track(first, Some(tracks.clone()), true, cx);
                                            }
                                        })),
                                )
                            })
                            .when(has_mix_source, |this| {
                                this.child(
                                    glass_cta_pill("art-shuffle", AppIcon::Shuffle, "Shuffle", false, palette)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.start_artist_mix(true, false, window, cx);
                                        })),
                                )
                                .child(
                                    glass_cta_pill("art-radio", AppIcon::Radio, "Radio", false, palette)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.start_artist_mix(false, true, window, cx);
                                        })),
                                )
                            })
                            .child(
                                glass_cta_pill(
                                    "art-subscribe",
                                    AppIcon::User,
                                    if followed { "Following" } else { "Follow" },
                                    followed,
                                    palette,
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.toggle_follow_artist(&artist_for_follow, window, cx);
                                })),
                            ),
                    ),
            ),
        ),
    );

    let mut body = v_flex().w_full().min_w_0().px_8().gap_6();

    if !artist.top_songs.is_empty() {
        let limit = if app.artist_show_all_songs {
            artist.top_songs.len()
        } else {
            5.min(artist.top_songs.len())
        };
        let ctx = artist.top_songs.clone();
        let show_alb = content_width >= 920.0;
        let can_expand_inline = artist.top_songs.len() > 5;
        body = body.child(
            v_flex()
                .w_full()
                .min_w_0()
                .gap_2p5()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(19.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Top Songs"),
                        )
                        .when(can_expand_inline || songs_browse_id.is_some(), |this| {
                            let sbid = songs_browse_id.clone();
                            let label = if can_expand_inline {
                                if app.artist_show_all_songs { "Show Less" } else { "Show All" }
                            } else {
                                "View All Songs"
                            };
                            this.child(
                                mood_pill("art-show-all-songs", label, None, false, palette)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if can_expand_inline {
                                            this.artist_show_all_songs = !this.artist_show_all_songs;
                                            cx.notify();
                                        } else if let Some(pid) = &sbid {
                                            this.navigate(Route::Playlist(pid.clone()), window, cx);
                                        }
                                    })),
                            )
                        }),
                )
                .child(v_flex().gap_1().children(artist.top_songs[..limit].iter().enumerate().map(|(ix, tr)| {
                    track_row("art-t", ix, tr.clone(), ctx.clone(), true, show_alb, palette, app, cx)
                }))),
        );
    }

    for (sec_ix, (title, items)) in [
        ("Albums", &artist.albums),
        ("Singles & EPs", &artist.singles),
        ("Videos", &artist.videos),
        ("Fans Also Like", &artist.related),
    ]
    .into_iter()
    .enumerate()
    {
        if !items.is_empty() {
            let ns = match sec_ix {
                0 => "art-alb",
                1 => "art-sng",
                2 => "art-vid",
                _ => "art-rel",
            };
            body = body.child(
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
                    .child(horizontal_shelf(ns, items, card_w, palette, cx)),
            );
        }
    }

    canvas_page_shell(
        palette,
        v_flex()
            .w_full()
            .min_w_0()
            .gap_5()
            .child(hero)
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .with_animation(
                        ("art-body-in", app.route_epoch),
                        Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                        |el, d| el.opacity(0.35 + 0.65 * d).mt(px((1.0 - d) * 6.0)),
                    )
                    .child(body),
            ),
    )
}
