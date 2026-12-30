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
            cover_art, detail_hero_shell, glass_cta_pill, horizontal_shelf, pill_badge,
            primary_cta_pill, skeleton_shelf, track_row, truncate_words,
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

    if app.album_loading && app.album_detail.is_none() {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_5()
            .child(h_flex().child(page_back_pill("alb-back-loading", palette, cx)))
            .child(skeleton_shelf(5, palette));
    }

    let Some(album) = app.album_detail.clone() else {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_4()
            .child(h_flex().child(page_back_pill("alb-back-empty", palette, cx)))
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(palette.text_muted)
                    .child("Album not loaded"),
            );
    };

    let cover_sz = if vw < 820.0 { 132.0 } else { 164.0 };
    let card_w = ((content_width - 72.0) / 5.0).clamp(168.0, 198.0);
    let show_album_col = false;
    let tracks_all = album.tracks.clone();
    let tracks_shuffle = album.tracks.clone();
    let is_saved = app.is_album_saved(&album.browse_id);
    let album_for_save = album.clone();

    let hero = detail_hero_shell(
        album.thumbnail_url.as_deref(),
        palette,
        v_flex()
            .w_full()
            .min_w_0()
            .pt_2()
            .gap_5()
            .child(h_flex().w_full().items_center().child(page_back_pill("alb-back", palette, cx)))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_6()
                    .flex_wrap()
            .child(
                div().shadow_xl().rounded(px(18.)).child(cover_art(
                    album.thumbnail_url.as_deref(),
                    cover_sz,
                    18.0,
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
                            .child(pill_badge(
                                album.album_type.clone().unwrap_or_else(|| "Album".into()),
                                palette,
                            ))
                            .when_some(album.year.clone(), |this, yr| {
                                this.child(pill_badge(yr, palette))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(if vw < 820.0 { 26. } else { 34. }))
                            .line_height(px(if vw < 820.0 { 30. } else { 38. }))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(palette.text_primary)
                            .child(album.title.clone()),
                    )
                    .child(h_flex().gap_2p5().flex_wrap().items_center().children(
                        album.artists.iter().enumerate().map(|(ix, a)| {
                            let aid = a.id.clone();
                            div()
                                .id(("alb-artist", ix))
                                .text_size(px(15.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .when(aid.is_some(), |this| {
                                    this.cursor_pointer()
                                        .hover(|s| s.text_color(palette.accent))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if let Some(id) = &aid {
                                                this.navigate(Route::Artist(id.clone()), window, cx);
                                            }
                                        }))
                                })
                                .child(a.name.clone())
                        }),
                    ))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .text_color(palette.text_muted)
                            .child(format!(
                                "{} songs{}",
                                album.track_count.unwrap_or(album.tracks.len() as u32),
                                album
                                    .duration
                                    .as_deref()
                                    .filter(|d| !d.is_empty())
                                    .map(|d| format!(" · {d}"))
                                    .unwrap_or_default()
                            )),
                    )
                    .when_some(album.description.clone(), |this, desc| {
                        this.child(
                            div()
                                .max_w(px(620.))
                                .text_size(px(13.))
                                .text_color(palette.text_muted)
                                .child(truncate_words(&desc, 160)),
                        )
                    })
                    .child(
                        h_flex()
                            .pt_1()
                            .gap_2p5()
                            .flex_wrap()
                            .items_center()
                            .child(
                                primary_cta_pill("alb-play-all", AppIcon::Play, "Play", palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = tracks_all.first().cloned() {
                                            this.shuffle = false;
                                            this.play_track(first, Some(tracks_all.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill("alb-shuffle", AppIcon::Shuffle, "Shuffle", false, palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = tracks_shuffle.last().cloned() {
                                            this.shuffle = true;
                                            this.play_track(first, Some(tracks_shuffle.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill(
                                    "alb-save",
                                    AppIcon::Heart,
                                    if is_saved { "Saved" } else { "Save" },
                                    is_saved,
                                    palette,
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.toggle_save_album(&album_for_save, window, cx);
                                })),
                            )
                            .when(!album.tracks.is_empty(), |this| {
                                let dl_title = album.title.clone();
                                let dl_tracks = album.tracks.clone();
                                this.child(
                                    glass_cta_pill(
                                        "alb-download",
                                        AppIcon::ArrowDown,
                                        "Download Album",
                                        false,
                                        palette,
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.download_album(dl_title.clone(), dl_tracks.clone(), window, cx);
                                    })),
                                )
                            }),
                    ),
            ),
        ),
    );

    let ctx = album.tracks.clone();
    let tracklist = v_flex()
        .w_full()
        .min_w_0()
        .gap_1()
        .children(album.tracks.iter().enumerate().map(|(ix, tr)| {
            track_row("alb-t", ix, tr.clone(), ctx.clone(), true, show_album_col, palette, app, cx)
        }));

    let mut body = v_flex().w_full().min_w_0().px_8().gap_6().child(tracklist);

    if !album.other_versions.is_empty() {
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
                        .child("Other Versions"),
                )
                .child(horizontal_shelf(
                    "alb-other",
                    &album.other_versions,
                    card_w,
                    palette,
                    cx,
                )),
        );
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
                        ("alb-body-in", app.route_epoch),
                        Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                        |el, d| el.opacity(0.35 + 0.65 * d).mt(px((1.0 - d) * 6.0)),
                    )
                    .child(body),
            ),
    )
}
