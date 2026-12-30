use gpui_kit::{
    component::{ActiveTheme, Colorize, Theme, ThemeMode, hsl},
    *,
};

use crate::models::BackdropStyle;

/// Frosted glass surface tokens calculated dynamically from theme mode, backdrop style, and active album accent.
#[derive(Clone, Copy)]
pub struct GlassPalette {
    pub is_dark: bool,
    pub accent: Hsla,
    pub canvas_obsidian: Hsla,
    pub window_bg: Hsla,
    pub card_bg: Hsla,
    pub card_hover_bg: Hsla,
    pub pill_bg: Hsla,
    pub pill_active_bg: Hsla,
    pub cta_bg: Hsla,
    pub cta_fg: Hsla,
    pub dock_bg: Hsla,
    pub modal_bg: Hsla,
    pub specular_border: Hsla,
    pub subtle_border: Hsla,
    pub active_ring: Hsla,
    pub text_primary: Hsla,
    pub text_muted: Hsla,
    pub ambient_opacity: f32,
}

impl GlassPalette {
    pub fn from_app(accent: Hsla, backdrop: BackdropStyle, cx: &App) -> Self {
        let is_dark = cx.theme().is_dark();
        let translucent = backdrop != BackdropStyle::Obsidian;

        if is_dark {
            Self {
                is_dark: true,
                accent,
                canvas_obsidian: hsla(228. / 360., 0.28, 0.032, 1.0),
                window_bg: if translucent {
                    hsla(228. / 360., 0.28, 0.035, 0.78)
                } else {
                    hsla(228. / 360., 0.26, 0.035, 1.0)
                },
                card_bg: hsla(224. / 360., 0.20, 0.11, if translucent { 0.44 } else { 0.86 }),
                card_hover_bg: hsla(0., 0., 1., 0.08),
                pill_bg: hsla(0., 0., 1., 0.10),
                pill_active_bg: hsla(0., 0., 1., 0.17),
                cta_bg: hsla(0., 0., 0.98, 1.0),
                cta_fg: hsla(228. / 360., 0.30, 0.05, 1.0),
                dock_bg: hsla(226. / 360., 0.26, 0.075, if translucent { 0.84 } else { 0.97 }),
                modal_bg: hsla(226. / 360., 0.26, 0.07, 0.95),
                specular_border: hsla(0., 0., 1., 0.16),
                subtle_border: hsla(0., 0., 1., 0.08),
                active_ring: hsla(0., 0., 1., 0.72),
                text_primary: hsl(0., 0., 98.),
                text_muted: hsla(220. / 360., 0.12, 0.70, 1.0),
                ambient_opacity: 0.28,
            }
        } else {
            Self {
                is_dark: false,
                accent,
                canvas_obsidian: hsla(220. / 360., 0.26, 0.97, 1.0),
                window_bg: hsla(220. / 360., 0.24, 0.97, if translucent { 0.95 } else { 1.0 }),
                card_bg: hsla(0., 0., 1., if translucent { 0.86 } else { 0.98 }),
                card_hover_bg: hsla(220. / 360., 0.24, 0.90, 0.82),
                pill_bg: hsla(220. / 360., 0.22, 0.20, 0.08),
                pill_active_bg: hsla(0., 0., 1., 0.96),
                cta_bg: hsla(226. / 360., 0.30, 0.12, 1.0),
                cta_fg: hsla(0., 0., 0.99, 1.0),
                dock_bg: hsla(0., 0., 1., if translucent { 0.93 } else { 0.99 }),
                modal_bg: hsla(0., 0., 1., 0.98),
                specular_border: hsla(220. / 360., 0.22, 0.18, 0.16),
                subtle_border: hsla(220. / 360., 0.20, 0.18, 0.08),
                active_ring: accent.opacity(0.78),
                text_primary: hsl(224., 26., 11.),
                text_muted: hsl(220., 12., 40.),
                ambient_opacity: 0.09,
            }
        }
    }
}

/// Returns whether the host OS currently prefers dark appearance.
pub fn system_is_dark(cx: &App) -> bool {
    matches!(
        cx.window_appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// Applies GPUI Kit theme tokens so remaining form inputs, sliders, switches, and dialogs
/// harmonize with PulseMusic's light/dark frosted system while keeping native headers clear.
pub fn sync_gpui_theme(dark_mode: bool, accent: Hsla, backdrop: BackdropStyle, window: Option<&mut Window>, cx: &mut App) {
    let mode = if dark_mode { ThemeMode::Dark } else { ThemeMode::Light };
    Theme::change(mode, None, cx);

    if let Some(win) = window {
        let appearance = if !dark_mode {
            WindowBackgroundAppearance::Opaque
        } else {
            match backdrop {
                BackdropStyle::AcrylicBlur => WindowBackgroundAppearance::Blurred,
                BackdropStyle::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
                BackdropStyle::Obsidian => WindowBackgroundAppearance::Opaque,
            }
        };
        win.set_background_appearance(appearance);
    }

    let white_fg = hsl(0., 0., 99.);
    let danger = hsl(4., 76., 48.);
    let danger_hover = hsl(4., 82., if dark_mode { 54. } else { 43. });
    let danger_active = hsl(4., 76., 38.);
    let success = hsl(152., 68., 38.);
    let info = hsl(199., 84., 42.);
    let warning = hsl(38., 92., 50.);

    let primary = accent;
    let primary_hover = accent.lighten(0.08);
    let primary_active = accent.darken(0.08);

    Theme::update(cx, |theme| {
        theme.colors.primary = primary;
        theme.colors.primary_hover = primary_hover;
        theme.colors.primary_active = primary_active;
        theme.colors.primary_foreground = white_fg;
        theme.colors.button_primary = primary;
        theme.colors.button_primary_hover = primary_hover;
        theme.colors.button_primary_active = primary_active;
        theme.colors.button_primary_foreground = white_fg;
        theme.colors.progress_bar = primary;
        theme.colors.slider_bar = primary;
        theme.colors.ring = primary.opacity(0.60);
        theme.colors.drag_border = primary;
        theme.colors.sidebar_primary = primary;
        theme.colors.sidebar_primary_foreground = white_fg;

        if !dark_mode {
            theme.colors.background = hsla(220. / 360., 0.24, 0.97, 1.0);
            theme.colors.foreground = hsl(224., 26., 11.);
            theme.colors.muted_foreground = hsl(220., 12., 40.);
            theme.colors.input = hsla(220. / 360., 0.18, 0.88, 1.0);
            theme.colors.switch = hsla(220. / 360., 0.16, 0.80, 1.0);
        }

        theme.colors.danger = danger;
        theme.colors.danger_hover = danger_hover;
        theme.colors.danger_active = danger_active;
        theme.colors.danger_foreground = white_fg;
        theme.colors.button_danger = danger;
        theme.colors.button_danger_hover = danger_hover;
        theme.colors.button_danger_active = danger_active;
        theme.colors.button_danger_foreground = white_fg;

        theme.colors.success = success;
        theme.colors.success_foreground = white_fg;
        theme.colors.info = info;
        theme.colors.info_foreground = white_fg;
        theme.colors.warning = warning;
        theme.colors.warning_foreground = hsl(240., 10., 8.);

        theme.colors.title_bar = hsla(0., 0., 0., 0.);
        theme.colors.title_bar_border = hsla(0., 0., 0., 0.);
        theme.colors.status_bar = theme.colors.title_bar;
        theme.colors.status_bar_border = theme.colors.title_bar_border;
    });
}
