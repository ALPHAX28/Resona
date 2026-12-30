use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, h_flex},
    *,
};

use crate::{
    app_state::{PulseMusicApp, Route},
    ui::{
        components::{glass_card, primary_cta_pill},
        theme::GlassPalette,
    },
};

pub mod album;
pub mod artist;
pub mod explore;
pub mod home;
pub mod library;
pub mod now_playing;
pub mod playlist;
pub mod podcast;
pub mod search;
pub mod settings;

pub(super) fn frosted_pill_button(
    id: impl Into<ElementId>,
    icon: AppIcon,
    label: impl Into<SharedString>,
    palette: GlassPalette,
) -> Stateful<Div> {
    h_flex()
        .id(id.into())
        .h(px(34.))
        .items_center()
        .gap_1p5()
        .px_3p5()
        .rounded_full()
        .bg(palette.pill_bg)
        .border_1()
        .border_color(palette.specular_border)
        .shadow_sm()
        .cursor_pointer()
        .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.active_ring))
        .child(Icon::new(icon).xsmall().text_color(palette.text_primary))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.text_primary)
                .child(label.into()),
        )
}

pub(super) fn page_back_pill(
    id: impl Into<ElementId>,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> Stateful<Div> {
    frosted_pill_button(id, AppIcon::ArrowLeft, "Back", palette).on_click(cx.listener(
        |this, _, window, cx| {
            if this.can_go_back() {
                this.go_back(window, cx);
            } else {
                this.navigate(Route::Home, window, cx);
            }
        },
    ))
}

pub(super) fn canvas_page_shell(palette: GlassPalette, content: Div) -> Div {
    content.bg(palette.canvas_obsidian)
}

pub(super) fn recently_played_empty_card(
    explore_id: impl Into<ElementId>,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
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
                .child(Icon::new(AppIcon::Clock).small().text_color(palette.accent)),
        )
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child("No recently played tracks yet"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(palette.text_muted)
                .child("Listen to any song for at least 5 seconds to track it here."),
        )
        .child(
            h_flex().pt_1().child(
                primary_cta_pill(explore_id, AppIcon::Compass, "Explore Music", palette).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.navigate(Route::Explore, window, cx);
                    }),
                ),
            ),
        )
}
