use gpui_kit::{
    assets::IconName as AppIcon,
    component::{
        Sizable,
        h_flex,
        scroll::ScrollableElement,
        spinner::Spinner,
        switch::Switch,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use crate::{
    app_state::{PulseMusicApp, RightDrawerTab},
    ui::{
        components::{cover_art, floating_icon_orb, segmented_glass_tabs},
        theme::GlassPalette,
    },
};

pub fn render(
    app: &mut PulseMusicApp,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let selected_ix = match app.right_drawer_tab {
        RightDrawerTab::Queue => 0,
        RightDrawerTab::Lyrics => 1,
        RightDrawerTab::Related => 2,
    };

    let tabs = segmented_glass_tabs(
        "right-drawer-tabs",
        &["Up Next", "Lyrics", "Related"],
        selected_ix,
        palette,
        cx,
        |this, ix, _, cx| {
            this.right_drawer_tab = match ix {
                1 => RightDrawerTab::Lyrics,
                2 => RightDrawerTab::Related,
                _ => RightDrawerTab::Queue,
            };
            cx.notify();
        },
    );

    let body: AnyElement = match app.right_drawer_tab {
        RightDrawerTab::Queue => render_queue_tab(app, palette, cx).into_any_element(),
        RightDrawerTab::Lyrics => render_lyrics_tab(app, palette, cx).into_any_element(),
        RightDrawerTab::Related => render_related_tab(app, palette, cx).into_any_element(),
    };

    v_flex()
        .size_full()
        .min_w_0()
        .overflow_hidden()
        .p_4()
        .gap_3p5()
        .rounded(px(22.))
        .bg(palette.modal_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_2xl()
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .items_center()
                .justify_between()
                .gap_2()
                .child(div().flex_1().min_w_0().child(tabs))
                .child(
                    floating_icon_orb("close-right-drawer", AppIcon::X, 32.0, false, false, palette)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.right_drawer_open = false;
                            cx.notify();
                        })),
                ),
        )
        .child(body)
}

fn render_queue_tab(
    app: &PulseMusicApp,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let cur_ix = app.queue_index;
    v_flex()
        .flex_1()
        .min_h_0()
        .gap_3()
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_2()
                .rounded(px(12.))
                .bg(palette.pill_bg)
                .border_1()
                .border_color(palette.subtle_border)
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.text_primary)
                        .child("Autoplay Radio"),
                )
                .child(
                    Switch::new("drawer-autoplay-switch")
                        .checked(app.config.autoplay_radio)
                        .on_click(cx.listener(|this, next: &bool, _, cx| {
                            this.config.autoplay_radio = *next;
                            this.config.save();
                            cx.notify();
                        })),
                ),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(
                    v_flex()
                        .id("drawer-queue-scroll")
                        .size_full()
                        .min_h_0()
                        .gap_1()
                        .track_scroll(&app.drawer_queue_scroll)
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .when(app.queue.is_empty(), |this| {
                            this.child(
                                div()
                                    .py_12()
                                    .text_center()
                                    .text_size(px(13.))
                                    .text_color(palette.text_muted)
                                    .child("Queue is empty — play any track to populate Up Next"),
                            )
                        })
                        .children(app.queue.iter().enumerate().map(|(ix, t)| {
                            let is_cur = cur_ix == Some(ix);
                            h_flex()
                                .id(("drawer-q-row", ix))
                                .w_full()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .px_3()
                                .py_2()
                                .rounded(px(12.))
                                .cursor_pointer()
                                .bg(if is_cur {
                                    palette.pill_bg
                                } else {
                                    hsla(0., 0., 0., 0.)
                                })
                                .border_1()
                                .border_color(if is_cur {
                                    palette.active_ring
                                } else {
                                    hsla(0., 0., 0., 0.)
                                })
                                .hover(|s| s.bg(palette.card_hover_bg))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.queue_index = Some(ix);
                                    this.start_active_track(false, cx);
                                }))
                                .child(
                                    h_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .items_center()
                                        .gap_2p5()
                                        .child(cover_art(t.thumbnail_url.as_deref(), 42.0, 9.0, palette))
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(13.5))
                                                        .font_weight(if is_cur {
                                                            FontWeight::BOLD
                                                        } else {
                                                            FontWeight::SEMIBOLD
                                                        })
                                                        .text_color(palette.text_primary)
                                                        .child(t.title.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(12.))
                                                        .text_color(palette.text_muted)
                                                        .child(t.artist_line()),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(("drawer-q-rm", ix))
                                        .px_2()
                                        .py_1()
                                        .rounded_full()
                                        .text_size(px(12.))
                                        .text_color(palette.text_muted)
                                        .hover(|s| s.bg(palette.pill_bg).text_color(palette.text_primary))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            if ix < this.queue.len() {
                                                this.queue.remove(ix);
                                                if let Some(cur) = this.queue_index {
                                                    if ix < cur && cur > 0 {
                                                        this.queue_index = Some(cur - 1);
                                                    } else if ix == cur {
                                                        this.queue_index = None;
                                                    }
                                                }
                                                cx.notify();
                                            }
                                        }))
                                        .child("×"),
                                )
                        }))
                        .when(!app.queue.is_empty(), |this| {
                            let fetching = app.recommend_in_flight;
                            this.child(if fetching {
                                h_flex()
                                    .w_full()
                                    .py_2p5()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .child(Spinner::new().xsmall().color(palette.accent))
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(palette.text_muted)
                                            .child("Loading 15 similar tracks..."),
                                    )
                                    .into_any_element()
                            } else {
                                h_flex()
                                    .id("drawer-q-load-more")
                                    .w_full()
                                    .py_2p5()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.85))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.load_more_queue_recommendations(cx);
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(palette.text_muted)
                                            .child("Scroll for 15 more tracks"),
                                    )
                                    .into_any_element()
                            })
                        }),
                )
                .vertical_scrollbar(&app.drawer_queue_scroll),
        )
}

pub fn render_lyrics_tab(
    app: &PulseMusicApp,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let pos_ms = (app.audio_snapshot.position_secs * 1000.0) as u64;
    let lyrics = &app.lyrics;
    let active_ix = lyrics.active_line_index(pos_ms);

    if app.lyrics_loading {
        return v_flex()
            .flex_1()
            .min_h_0()
            .py_12()
            .child(
                div()
                    .text_center()
                    .text_size(px(13.))
                    .text_color(palette.text_muted)
                    .child("Loading synced lyrics..."),
            )
            .into_any_element();
    }

    if lyrics.lines.is_empty() {
        return v_flex()
            .flex_1()
            .min_h_0()
            .py_12()
            .gap_3()
            .items_center()
            .child(
                div()
                    .text_center()
                    .text_size(px(13.))
                    .text_color(palette.text_muted)
                    .child("No lyrics available for this track."),
            )
            .child(
                h_flex()
                    .id("drawer-lyrics-retry")
                    .px_3p5()
                    .py_1p5()
                    .gap_1p5()
                    .items_center()
                    .rounded_full()
                    .bg(palette.pill_bg)
                    .border_1()
                    .border_color(palette.specular_border)
                    .cursor_pointer()
                    .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.active_ring))
                    .on_click(cx.listener(|this, _, _, cx| this.retry_lyrics(cx)))
                    .child(gpui_kit::component::Icon::new(AppIcon::RefreshCw).xsmall().text_color(palette.text_primary))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.text_primary)
                            .child("Try Again"),
                    ),
            )
            .into_any_element();
    }

    div()
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(
            v_flex()
                .id("drawer-lyrics-scroll")
                .size_full()
                .track_scroll(&app.drawer_lyrics_scroll)
                .overflow_y_scroll()
                .gap_2()
                .p_2()
                .children(lyrics.lines.iter().enumerate().map(|(ix, line)| {
                    let active = active_ix == Some(ix);
                    let seek_ms = line.start_ms;
                    div()
                        .id(("lyric-line", ix))
                        .px_3()
                        .py_2()
                        .rounded(px(10.))
                        .when(seek_ms.is_some(), |this| {
                            this.cursor_pointer().hover(|s| s.bg(palette.card_hover_bg))
                        })
                        .when(active, |this| this.bg(palette.pill_bg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(ms) = seek_ms {
                                let target = ms as f32 / 1000.0;
                                this.audio.seek(target);
                                this.audio_snapshot.position_secs = target;
                                this.cinema_synced_key = None;
                                this.drawer_synced_key = None;
                                cx.notify();
                            }
                        }))
                        .text_size(px(if active { 16. } else { 14. }))
                        .font_weight(if active {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if active {
                            palette.text_primary
                        } else if lyrics.has_timestamps {
                            palette.text_muted.opacity(0.65)
                        } else {
                            palette.text_primary
                        })
                        .child(if line.text.is_empty() {
                            "♪".to_string()
                        } else {
                            line.text.clone()
                        })
                }))
                .when_some(lyrics.source.clone(), |this, src| {
                    this.child(
                        div()
                            .pt_4()
                            .text_xs()
                            .text_color(palette.text_muted)
                            .child(src),
                    )
                }),
        )
        .vertical_scrollbar(&app.drawer_lyrics_scroll)
        .into_any_element()
}

fn render_related_tab(
    app: &PulseMusicApp,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let items = app.home_shelves.first().map(|s| s.items.clone()).unwrap_or_default();
    v_flex()
        .id("drawer-related-scroll")
        .flex_1()
        .min_h_0()
        .gap_1p5()
        .overflow_y_scrollbar()
        .when(items.is_empty(), |this| {
            this.child(
                div()
                    .py_12()
                    .text_center()
                    .text_size(px(13.))
                    .text_color(palette.text_muted)
                    .child("Related picks appear once your feed loads."),
            )
        })
        .children(items.into_iter().take(12).enumerate().map(|(ix, item)| {
            let open_item = item.clone();
            h_flex()
                .id(("rel-card", ix))
                .w_full()
                .items_center()
                .gap_3()
                .p_2()
                .rounded(px(12.))
                .cursor_pointer()
                .hover(|s| s.bg(palette.card_hover_bg))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_card(&open_item, window, cx);
                }))
                .child(cover_art(item.thumbnail_url.as_deref(), 44.0, 9.0, palette))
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
                                .child(item.title),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .text_color(palette.text_muted)
                                .child(item.subtitle),
                        ),
                )
        }))
}
