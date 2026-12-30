use std::time::Duration;

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};

use super::{canvas_page_shell, page_back_pill};
use crate::{
    app_state::PulseMusicApp,
    models::TrackItem,
    ui::{
        components::{
            cover_art, detail_hero_shell, glass_cta_pill, pill_badge, skeleton_shelf,
            truncate_words,
        },
        theme::GlassPalette,
    },
};

pub fn render(
    app: &mut PulseMusicApp,
    vw: f32,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);

    if app.podcast_loading && app.podcast_detail.is_none() {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_5()
            .child(h_flex().child(page_back_pill("pod-back-loading", palette, cx)))
            .child(skeleton_shelf(4, palette));
    }

    let Some(pod) = app.podcast_detail.clone() else {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_4()
            .child(h_flex().child(page_back_pill("pod-back-empty", palette, cx)))
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(palette.text_muted)
                    .child("Podcast not loaded"),
            );
    };

    let cover_sz = if vw < 820.0 { 132.0 } else { 164.0 };
    let is_saved = app.is_podcast_saved(&pod.id);
    let pod_for_save = pod.clone();
    let hero = detail_hero_shell(
        pod.thumbnail_url.as_deref(),
        palette,
        v_flex()
            .w_full()
            .min_w_0()
            .pt_2()
            .gap_5()
            .child(h_flex().w_full().items_center().child(page_back_pill("pod-back", palette, cx)))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_6()
                    .flex_wrap()
            .child(
                div().shadow_xl().rounded(px(18.)).child(cover_art(
                    pod.thumbnail_url.as_deref(),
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
                    .child(pill_badge("Podcast", palette))
                    .child(
                        div()
                            .text_size(px(if vw < 820.0 { 26. } else { 34. }))
                            .line_height(px(if vw < 820.0 { 30. } else { 38. }))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(palette.text_primary)
                            .child(pod.title.clone()),
                    )
                    .when_some(pod.author.clone(), |this, auth| {
                        this.child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(auth),
                        )
                    })
                    .when_some(pod.description.clone(), |this, desc| {
                        this.child(
                            div()
                                .max_w(px(620.))
                                .text_size(px(13.))
                                .text_color(palette.text_muted)
                                .child(truncate_words(&desc, 160)),
                        )
                    })
                    .child(
                        h_flex().pt_1().child(
                            glass_cta_pill(
                                "pod-save",
                                AppIcon::Heart,
                                if is_saved { "Saved" } else { "Save" },
                                is_saved,
                                palette,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.toggle_save_podcast(&pod_for_save, window, cx);
                            })),
                        ),
                    ),
            ),
        ),
    );

    let episodes_list = v_flex()
        .w_full()
        .gap_1p5()
        .children(pod.episodes.iter().enumerate().map(|(ix, ep)| {
            let ep_track = TrackItem {
                video_id: ep.video_id.clone(),
                title: ep.title.clone(),
                artists: pod
                    .author
                    .as_ref()
                    .map(|a| {
                        vec![crate::models::ArtistRef {
                            name: a.clone(),
                            id: None,
                        }]
                    })
                    .unwrap_or_default(),
                duration: ep.duration.clone(),
                thumbnail_url: ep.thumbnail_url.clone().or_else(|| pod.thumbnail_url.clone()),
                result_type: "episode".to_string(),
                ..Default::default()
            };

            let pod_for_ep = pod.clone();
            div()
                .id(("pod-ep", ix))
                .w_full()
                .min_h(px(74.))
                .px_4()
                .py_3()
                .rounded(px(16.))
                .cursor_pointer()
                .hover(|s| s.bg(palette.card_hover_bg))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sync_podcast_card(&pod_for_ep, cx);
                    this.play_track(ep_track.clone(), None, false, cx);
                }))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .items_center()
                                .gap_4()
                                .child(cover_art(
                                    ep.thumbnail_url.as_deref().or(pod.thumbnail_url.as_deref()),
                                    62.0,
                                    12.0,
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
                                                .text_size(px(15.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.text_primary)
                                                .child(ep.title.clone()),
                                        )
                                        .when_some(ep.description.clone(), |this, d| {
                                            this.child(
                                                div()
                                                    .truncate()
                                                    .text_size(px(13.))
                                                    .text_color(palette.text_muted)
                                                    .child(d),
                                            )
                                        })
                                        .child(
                                            h_flex()
                                                .gap_2p5()
                                                .text_size(px(12.5))
                                                .text_color(palette.text_muted)
                                                .when_some(ep.date.clone(), |this, d| this.child(d))
                                                .when_some(ep.duration.clone(), |this, dur| this.child(dur)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .size(px(40.))
                                .rounded_full()
                                .bg(palette.pill_bg)
                                .border_1()
                                .border_color(palette.specular_border)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(AppIcon::Play).small().text_color(palette.text_primary)),
                        ),
                )
        }));

    let body = v_flex()
        .w_full()
        .min_w_0()
        .px_8()
        .gap_3p5()
        .child(
            div()
                .text_size(px(19.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child("Episodes"),
        )
        .child(episodes_list);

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
                        ("pod-body-in", app.route_epoch),
                        Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                        |el, d| el.opacity(0.35 + 0.65 * d).mt(px((1.0 - d) * 6.0)),
                    )
                    .child(body),
            ),
    )
}
