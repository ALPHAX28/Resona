use std::{cell::Cell, rc::Rc, time::Duration};

use gpui_kit::{
    assets::IconName as AppIcon,
    component::{
        Icon, Sizable, WindowExt,
        button::{Button, ButtonVariant, ButtonVariants},
        dialog::{DialogClose, DialogFooter},
        h_flex,
        input::{Input, InputState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use super::{canvas_page_shell, page_back_pill};
use crate::{
    app_state::{LibraryTab, PulseMusicApp, Route},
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

    if app.playlist_loading && app.playlist_detail.is_none() {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_5()
            .child(h_flex().child(page_back_pill("pl-back-loading", palette, cx)))
            .child(skeleton_shelf(5, palette));
    }

    let Some(pl) = app.playlist_detail.clone() else {
        return v_flex()
            .w_full()
            .pt(px(84.))
            .px_8()
            .gap_4()
            .child(h_flex().child(page_back_pill("pl-back-empty", palette, cx)))
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(palette.text_muted)
                    .child("Playlist not loaded"),
            );
    };

    let cover_sz = if vw < 820.0 { 132.0 } else { 164.0 };
    let card_w = ((content_width - 72.0) / 5.0).clamp(168.0, 198.0);
    let filter_q = app.playlist_filter_input.read(cx).value().to_lowercase();
    let filtered_tracks: Vec<_> = pl
        .tracks
        .iter()
        .filter(|t| {
            filter_q.is_empty()
                || t.title.to_lowercase().contains(&filter_q)
                || t.artist_line().to_lowercase().contains(&filter_q)
        })
        .cloned()
        .collect();

    let tracks_all = pl.tracks.clone();
    let tracks_shuffle = pl.tracks.clone();
    let pl_id = pl.id.clone();
    let pl_title = pl.title.clone();
    let pl_desc = pl.description.clone().unwrap_or_default();
    let app_weak = cx.entity().downgrade();

    let hero = detail_hero_shell(
        pl.thumbnail_url.as_deref(),
        palette,
        v_flex()
            .w_full()
            .min_w_0()
            .pt_2()
            .gap_5()
            .child(h_flex().w_full().items_center().child(page_back_pill("pl-back", palette, cx)))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .gap_6()
                    .flex_wrap()
            .child(
                div().shadow_xl().rounded(px(18.)).child(cover_art(
                    pl.thumbnail_url.as_deref(),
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
                            .child(pill_badge("Playlist", palette))
                            .when_some(pl.privacy.clone(), |this, priv_str| {
                                this.child(pill_badge(priv_str, palette))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(if vw < 820.0 { 26. } else { 34. }))
                            .line_height(px(if vw < 820.0 { 30. } else { 38. }))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(palette.text_primary)
                            .child(pl.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(palette.text_muted)
                            .child(format!(
                                "{}{} tracks{}",
                                pl.author.clone().map(|a| format!("{a} · ")).unwrap_or_default(),
                                pl.track_count.unwrap_or(pl.tracks.len() as u32),
                                pl.duration.clone().map(|d| format!(" · {d}")).unwrap_or_default()
                            )),
                    )
                    .when_some(pl.description.clone(), |this, desc| {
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
                                primary_cta_pill("pl-play-all", AppIcon::Play, "Play All", palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = tracks_all.first().cloned() {
                                            this.shuffle = false;
                                            this.play_track(first, Some(tracks_all.clone()), false, cx);
                                        }
                                    })),
                            )
                            .child(
                                glass_cta_pill("pl-shuffle", AppIcon::Shuffle, "Shuffle", false, palette)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(first) = tracks_shuffle.last().cloned() {
                                            this.shuffle = true;
                                            this.play_track(first, Some(tracks_shuffle.clone()), false, cx);
                                        }
                                    })),
                            )
                            .when(pl.owned, |this| {
                                let pid_edit = pl_id.clone();
                                let pid_del = pl_id.clone();
                                let title_edit = pl_title.clone();
                                let title_del = pl_title.clone();
                                let desc_edit = pl_desc.clone();
                                let app_weak_edit = app_weak.clone();
                                let app_weak_del = app_weak.clone();
                                this.child(
                                    glass_cta_pill("pl-edit-btn", AppIcon::SquarePen, "Edit", false, palette)
                                        .on_click(move |_, window, cx| {
                                            let title_in = cx.new(|cx| {
                                                InputState::new(window, cx)
                                                    .placeholder("Playlist title")
                                                    .default_value(title_edit.clone())
                                            });
                                            let desc_in = cx.new(|cx| {
                                                InputState::new(window, cx)
                                                    .placeholder("Description")
                                                    .default_value(desc_edit.clone())
                                            });
                                            let first_focus = Rc::new(Cell::new(true));
                                            let pid_save = pid_edit.clone();
                                            let app_w = app_weak_edit.clone();

                                            window.open_dialog(cx, move |dialog, window, cx| {
                                                if first_focus.replace(false) {
                                                    title_in.focus_handle(cx).focus(window, cx);
                                                }
                                                let t_ok = title_in.clone();
                                                let d_ok = desc_in.clone();
                                                let pid_ok = pid_save.clone();
                                                let aw = app_w.clone();
                                                dialog
                                                    .w(px(420.))
                                                    .title("Edit Playlist")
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
                                                                Button::new("pl-save-edit")
                                                                    .primary()
                                                                    .label("Save Changes")
                                                                    .on_click(move |_, window, cx| {
                                                                        let new_t = t_ok.read(cx).value().to_string();
                                                                        let new_d = d_ok.read(cx).value().to_string();
                                                                        let _ = aw.update(cx, |app, cx| {
                                                                            app.edit_local_playlist(&pid_ok, new_t, new_d, window, cx);
                                                                        });
                                                                        window.close_dialog(cx);
                                                                    }),
                                                            ),
                                                    )
                                            });
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .id("pl-delete-btn")
                                        .h(px(38.))
                                        .items_center()
                                        .gap_2()
                                        .px_4()
                                        .rounded_full()
                                        .bg(hsla(4. / 360., 0.76, 0.48, 0.24))
                                        .border_1()
                                        .border_color(hsla(4. / 360., 0.76, 0.54, 0.55))
                                        .cursor_pointer()
                                        .hover(|s| s.bg(hsla(4. / 360., 0.76, 0.48, 0.36)))
                                        .on_click(move |_, window, cx| {
                                            let pid_ok = pid_del.clone();
                                            let aw = app_weak_del.clone();
                                            let t = title_del.clone();
                                            window.open_alert_dialog(cx, move |alert, _, _| {
                                                let pid_ok = pid_ok.clone();
                                                let aw = aw.clone();
                                                alert
                                                    .confirm()
                                                    .title(format!("Delete \"{t}\"?"))
                                                    .description("This permanently deletes the playlist from your local library.")
                                                    .ok_text("Delete Playlist")
                                                    .ok_variant(ButtonVariant::Danger)
                                                    .on_ok(move |_, window, cx| {
                                                        let _ = aw.update(cx, |app, cx| {
                                                            app.delete_local_playlist(&pid_ok, window, cx);
                                                            app.library_tab = LibraryTab::Playlists;
                                                            app.navigate(Route::Library, window, cx);
                                                        });
                                                        true
                                                    })
                                            });
                                        })
                                        .child(Icon::new(AppIcon::Trash).small().text_color(palette.text_primary))
                                        .child(
                                            div()
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.text_primary)
                                                .child("Delete"),
                                        ),
                                )
                            })
                            .when(!pl.owned, |this| {
                                let is_saved = app.is_playlist_saved(&pl.id);
                                let pl_save = pl.clone();
                                this.child(
                                    glass_cta_pill(
                                        "pl-save-local",
                                        AppIcon::Heart,
                                        if is_saved { "Saved" } else { "Save Playlist" },
                                        is_saved,
                                        palette,
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.save_catalog_playlist_locally(&pl_save, window, cx);
                                    })),
                                )
                            }),
                    ),
            ),
        ),
    );

    let filter_bar = h_flex().w_full().justify_between().items_center().child(
        h_flex()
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
                        Input::new(&app.playlist_filter_input)
                            .appearance(false)
                            .bordered(false)
                            .focus_bordered(false)
                            .h_full()
                            .cleanable(true),
                    ),
            ),
    );

    let ctx = filtered_tracks.clone();
    let show_alb = content_width >= 920.0;
    let tracklist = v_flex()
        .w_full()
        .min_w_0()
        .gap_1()
        .children(filtered_tracks.iter().enumerate().map(|(ix, tr)| {
            track_row("pl-t", ix, tr.clone(), ctx.clone(), true, show_alb, palette, app, cx)
        }));

    let mut body = v_flex()
        .w_full()
        .min_w_0()
        .px_8()
        .gap_5()
        .child(filter_bar)
        .child(tracklist);

    if !pl.related.is_empty() {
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
                        .child("Related Playlists"),
                )
                .child(horizontal_shelf("pl-rel", &pl.related, card_w, palette, cx)),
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
                        ("pl-body-in", app.route_epoch),
                        Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                        |el, d| el.opacity(0.35 + 0.65 * d).mt(px((1.0 - d) * 6.0)),
                    )
                    .child(body),
            ),
    )
}
