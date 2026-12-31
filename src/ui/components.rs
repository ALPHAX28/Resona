use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui_kit::{
    assets::IconName as AppIcon,
    base::{ElementExt as _, Spring, spring},
    component::{
        ActiveTheme as _, Icon, Sizable, h_flex,
        scroll::{ScrollableMask, Scrollbar},
        skeleton::Skeleton,
        spinner::Spinner,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use crate::{
    app_state::{LibraryTab, PulseMusicApp, Route},
    models::{ArtistRef, MediaCardItem, SearchResponseData, TrackItem, strip_play_stats_text},
    ui::theme::GlassPalette,
};

pub fn glass_card(palette: GlassPalette) -> Div {
    v_flex()
        .bg(palette.card_bg)
        .border_1()
        .border_color(palette.specular_border)
        .rounded(px(18.))
        .shadow_lg()
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn responsive_columns(content_width_px: f32) -> usize {
    if content_width_px < 540.0 {
        2
    } else if content_width_px < 820.0 {
        3
    } else if content_width_px < 1120.0 {
        4
    } else if content_width_px < 1420.0 {
        5
    } else {
        6
    }
}

pub fn poster_columns(content_width_px: f32) -> usize {
    if content_width_px < 560.0 {
        2
    } else if content_width_px < 900.0 {
        3
    } else if content_width_px < 1260.0 {
        4
    } else if content_width_px < 1620.0 {
        5
    } else {
        6
    }
}

pub fn format_duration(secs: f32) -> String {
    let total = secs.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Truncates text cleanly on a word boundary so UI subtitles and artist bios never end mid-word.
pub fn truncate_words(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let slice: String = trimmed.chars().take(max_chars).collect();
    if let Some(pos) = slice.rfind(char::is_whitespace)
        && pos > max_chars / 2
    {
        return format!("{}...", slice[..pos].trim_end());
    }
    format!("{}...", slice.trim_end())
}

fn cover_fallback(palette: GlassPalette) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(palette.accent.opacity(0.20))
        .child(Icon::new(AppIcon::Music).text_color(palette.accent))
        .into_any_element()
}

fn cover_loading(palette: GlassPalette, size_px: f32) -> AnyElement {
    let spinner = if size_px >= 96.0 {
        Spinner::new().large().color(palette.accent)
    } else if size_px >= 36.0 {
        Spinner::new().small().color(palette.accent)
    } else {
        Spinner::new().xsmall().color(palette.accent)
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.accent.opacity(if palette.is_dark { 0.14 } else { 0.08 }), 0.0),
            linear_color_stop(palette.card_bg, 1.0),
        ))
        .child(spinner)
        .when(size_px >= 120.0, |this| {
            this.child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.text_muted)
                    .child("Loading artwork..."),
            )
        })
        .into_any_element()
}

/// Subtle frosted gradient backdrop used behind widescreen spotlight cards while loading or on error.
pub fn media_backdrop_fallback(palette: GlassPalette) -> AnyElement {
    div()
        .size_full()
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.accent.opacity(if palette.is_dark { 0.28 } else { 0.16 }), 0.0),
            linear_color_stop(palette.card_bg, 1.0),
        ))
        .into_any_element()
}

pub fn cover_art(
    url: Option<&str>,
    size_px: f32,
    radius_px: f32,
    palette: GlassPalette,
) -> impl IntoElement {
    div()
        .size(px(size_px))
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(px(radius_px))
        .border_1()
        .border_color(palette.subtle_border)
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.pill_bg.opacity(0.60), 0.0),
            linear_color_stop(palette.card_bg, 1.0),
        ))
        .map(|this| match url {
            Some(u) if !u.is_empty() => {
                let img_id = SharedString::from(format!("img:{u}"));
                this.child(
                    img(u.to_string())
                        .id(img_id)
                        .size_full()
                        .rounded(px(radius_px))
                        .object_fit(ObjectFit::Cover)
                        .with_loading(move || cover_loading(palette, size_px))
                        .with_fallback(move || cover_fallback(palette)),
                )
            }
            _ => this.child(cover_fallback(palette)),
        })
}

pub fn explicit_badge(palette: GlassPalette) -> Div {
    div()
        .size(px(14.))
        .flex_shrink_0()
        .rounded(px(3.))
        .bg(palette.text_muted.opacity(if palette.is_dark { 0.80 } else { 0.72 }))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(9.))
        .line_height(px(9.))
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_color(if palette.is_dark {
            hsla(0.62, 0.45, 0.08, 1.0)
        } else {
            gpui_kit::white()
        })
        .child("E")
}

pub fn pill_badge(label: impl Into<SharedString>, palette: GlassPalette) -> Div {
    div()
        .px_2p5()
        .py_0p5()
        .rounded_full()
        .bg(palette.pill_bg)
        .border_1()
        .border_color(palette.specular_border)
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text_primary)
        .child(label.into())
}

pub fn floating_icon_orb(
    id: impl Into<ElementId>,
    icon: AppIcon,
    size_px: f32,
    active: bool,
    disabled: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .size(px(size_px))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(if active {
            palette.pill_active_bg
        } else {
            palette.pill_bg
        })
        .border_1()
        .border_color(if active {
            palette.active_ring
        } else {
            palette.specular_border
        })
        .shadow_md()
        .when(!disabled, |this| {
            this.cursor_pointer()
                .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.active_ring))
        })
        .when(disabled, |this| this.opacity(0.38))
        .child(
            Icon::new(icon)
                .small()
                .text_color(if active {
                    palette.accent
                } else {
                    palette.text_primary
                }),
        )
}

pub fn primary_cta_pill(
    id: impl Into<ElementId>,
    icon: AppIcon,
    label: impl Into<SharedString>,
    palette: GlassPalette,
) -> Stateful<Div> {
    h_flex()
        .id(id.into())
        .h(px(38.))
        .items_center()
        .gap_2()
        .px_5()
        .rounded_full()
        .bg(palette.cta_bg)
        .shadow_lg()
        .cursor_pointer()
        .hover(|s| s.opacity(0.90))
        .child(Icon::new(icon).xsmall().text_color(palette.cta_fg))
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.cta_fg)
                .child(label.into()),
        )
}

pub fn glass_cta_pill(
    id: impl Into<ElementId>,
    icon: AppIcon,
    label: impl Into<SharedString>,
    active: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
    h_flex()
        .id(id.into())
        .h(px(38.))
        .items_center()
        .gap_2()
        .px_4()
        .rounded_full()
        .bg(if active {
            palette.pill_active_bg
        } else {
            palette.pill_bg
        })
        .border_1()
        .border_color(if active {
            palette.active_ring
        } else {
            palette.specular_border
        })
        .cursor_pointer()
        .hover(|s| s.bg(palette.card_hover_bg).border_color(palette.active_ring))
        .child(
            Icon::new(icon).xsmall().text_color(if active {
                palette.accent
            } else {
                palette.text_primary
            }),
        )
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.text_primary)
                .child(label.into()),
        )
}

#[derive(Clone, Copy, Debug)]
pub struct MoodVisualMeta {
    pub icon: AppIcon,
    pub tint: Hsla,
    pub subtitle: &'static str,
}

/// Maps any YouTube Music mood, moment, or genre name to a cohesive Lucide icon, accent tint, and short subtitle.
pub fn mood_visual_meta(title: &str, group_title: Option<&str>, ix: usize) -> MoodVisualMeta {
    let key = title.trim().to_ascii_lowercase();
    let from_moods = group_title
        .map(|g| g.to_ascii_lowercase().contains("mood"))
        .unwrap_or(false);

    match key.as_str() {
        // Moods & Moments
        "chill" => MoodVisualMeta {
            icon: AppIcon::Coffee,
            tint: hsla(0.49, 0.72, 0.56, 1.0),
            subtitle: "Unwind & easy listening",
        },
        "commute" => MoodVisualMeta {
            icon: AppIcon::Car,
            tint: hsla(0.57, 0.78, 0.60, 1.0),
            subtitle: "Roadtrip & daily drive",
        },
        "energize" => MoodVisualMeta {
            icon: AppIcon::Zap,
            tint: hsla(0.12, 0.88, 0.58, 1.0),
            subtitle: "Upbeat high-tempo boost",
        },
        "feel good" => MoodVisualMeta {
            icon: AppIcon::Sparkles,
            tint: hsla(0.06, 0.84, 0.62, 1.0),
            subtitle: "Bright & uplifting hits",
        },
        "focus" => MoodVisualMeta {
            icon: AppIcon::Brain,
            tint: hsla(0.63, 0.75, 0.64, 1.0),
            subtitle: "Deep work & flow",
        },
        "gaming" => MoodVisualMeta {
            icon: AppIcon::Gamepad2,
            tint: hsla(0.76, 0.78, 0.64, 1.0),
            subtitle: "Synth, boss & clutch",
        },
        "hanukkah" => MoodVisualMeta {
            icon: AppIcon::Flame,
            tint: hsla(0.10, 0.84, 0.60, 1.0),
            subtitle: "Seasonal & festive warmth",
        },
        "party" => MoodVisualMeta {
            icon: AppIcon::PartyPopper,
            tint: hsla(0.88, 0.80, 0.62, 1.0),
            subtitle: "Dancefloor & late nights",
        },
        "romance" => MoodVisualMeta {
            icon: AppIcon::Heart,
            tint: hsla(0.96, 0.82, 0.60, 1.0),
            subtitle: "Love ballads & slow jams",
        },
        "sad" => MoodVisualMeta {
            icon: AppIcon::CloudRain,
            tint: hsla(0.59, 0.56, 0.58, 1.0),
            subtitle: "Rainy & introspective",
        },
        "sleep" => MoodVisualMeta {
            icon: AppIcon::MoonStar,
            tint: hsla(0.69, 0.68, 0.64, 1.0),
            subtitle: "Calm ambient & drift",
        },
        "workout" => MoodVisualMeta {
            icon: AppIcon::Dumbbell,
            tint: hsla(0.03, 0.86, 0.58, 1.0),
            subtitle: "High-BPM cardio & lift",
        },
        "relax" => MoodVisualMeta {
            icon: AppIcon::Feather,
            tint: hsla(0.42, 0.66, 0.54, 1.0),
            subtitle: "Breezy acoustic serenity",
        },

        // Genres
        "african" => MoodVisualMeta {
            icon: AppIcon::Drum,
            tint: hsla(0.07, 0.80, 0.58, 1.0),
            subtitle: "Afrobeats & rhythms",
        },
        "arabic" => MoodVisualMeta {
            icon: AppIcon::Moon,
            tint: hsla(0.11, 0.78, 0.58, 1.0),
            subtitle: "Oud, pop & maqam",
        },
        "bengali" => MoodVisualMeta {
            icon: AppIcon::BookOpen,
            tint: hsla(0.45, 0.68, 0.52, 1.0),
            subtitle: "Modern & Rabindra",
        },
        "bhojpuri" => MoodVisualMeta {
            icon: AppIcon::PartyPopper,
            tint: hsla(0.10, 0.86, 0.56, 1.0),
            subtitle: "Folk & festive beats",
        },
        "carnatic classical" => MoodVisualMeta {
            icon: AppIcon::Flower2,
            tint: hsla(0.92, 0.74, 0.62, 1.0),
            subtitle: "South Indian ragas",
        },
        "classical" => MoodVisualMeta {
            icon: AppIcon::Piano,
            tint: hsla(0.13, 0.74, 0.60, 1.0),
            subtitle: "Orchestral & piano",
        },
        "country & americana" => MoodVisualMeta {
            icon: AppIcon::Guitar,
            tint: hsla(0.09, 0.76, 0.56, 1.0),
            subtitle: "Strings & storytelling",
        },
        "dance & electronic" => MoodVisualMeta {
            icon: AppIcon::SlidersVertical,
            tint: hsla(0.52, 0.86, 0.56, 1.0),
            subtitle: "Synths, drops & club",
        },
        "decades" => MoodVisualMeta {
            icon: AppIcon::Clock,
            tint: hsla(0.95, 0.68, 0.60, 1.0),
            subtitle: "Timeless throwbacks",
        },
        "desi hip-hop" => MoodVisualMeta {
            icon: AppIcon::MicVocal,
            tint: hsla(0.54, 0.82, 0.58, 1.0),
            subtitle: "South Asian bars",
        },
        "devotional" => MoodVisualMeta {
            icon: AppIcon::Flame,
            tint: hsla(0.11, 0.84, 0.58, 1.0),
            subtitle: "Chants & spiritual",
        },
        "family" => MoodVisualMeta {
            icon: AppIcon::HouseHeart,
            tint: hsla(0.56, 0.76, 0.62, 1.0),
            subtitle: "All-ages favorites",
        },
        "folk & acoustic" => MoodVisualMeta {
            icon: AppIcon::Feather,
            tint: hsla(0.39, 0.66, 0.52, 1.0),
            subtitle: "Unplugged & warm",
        },
        "ghazal/sufi" => MoodVisualMeta {
            icon: AppIcon::Lamp,
            tint: hsla(0.98, 0.74, 0.58, 1.0),
            subtitle: "Poetry & qawwali",
        },
        "gujarati" => MoodVisualMeta {
            icon: AppIcon::Sun,
            tint: hsla(0.07, 0.86, 0.58, 1.0),
            subtitle: "Garba, folk & pop",
        },
        "haryanvi" => MoodVisualMeta {
            icon: AppIcon::RadioTower,
            tint: hsla(0.24, 0.72, 0.54, 1.0),
            subtitle: "High-energy anthems",
        },
        "hindi" => MoodVisualMeta {
            icon: AppIcon::Film,
            tint: hsla(0.97, 0.80, 0.60, 1.0),
            subtitle: "Cinema hits & ballads",
        },
        "hindustani classical" => MoodVisualMeta {
            icon: AppIcon::AudioWaveform,
            tint: hsla(0.08, 0.82, 0.58, 1.0),
            subtitle: "Vocal ragas & sitar",
        },
        "hip-hop" => MoodVisualMeta {
            icon: AppIcon::Mic,
            tint: hsla(0.06, 0.88, 0.58, 1.0),
            subtitle: "808s, trap & flow",
        },
        "indian indie" => MoodVisualMeta {
            icon: AppIcon::Compass,
            tint: hsla(0.46, 0.74, 0.56, 1.0),
            subtitle: "Independent acts",
        },
        "indian pop" => MoodVisualMeta {
            icon: AppIcon::Music3,
            tint: hsla(0.86, 0.76, 0.62, 1.0),
            subtitle: "Fresh desi charts",
        },
        "indie & alternative" => MoodVisualMeta {
            icon: AppIcon::Disc3,
            tint: hsla(0.72, 0.70, 0.64, 1.0),
            subtitle: "Alt anthems & chill",
        },
        "j-pop" => MoodVisualMeta {
            icon: AppIcon::Sparkle,
            tint: hsla(0.91, 0.82, 0.66, 1.0),
            subtitle: "Tokyo pop & anime",
        },
        "jazz" => MoodVisualMeta {
            icon: AppIcon::Turntable,
            tint: hsla(0.11, 0.76, 0.56, 1.0),
            subtitle: "Brass & swing grooves",
        },
        "k-pop" => MoodVisualMeta {
            icon: AppIcon::StarFill,
            tint: hsla(0.79, 0.82, 0.64, 1.0),
            subtitle: "Idols & hits",
        },
        "kannada" => MoodVisualMeta {
            icon: AppIcon::Mountain,
            tint: hsla(0.40, 0.70, 0.52, 1.0),
            subtitle: "Sandalwood melodies",
        },
        "latin" => MoodVisualMeta {
            icon: AppIcon::Sunrise,
            tint: hsla(0.04, 0.86, 0.60, 1.0),
            subtitle: "Urbano & rhythms",
        },
        "malayalam" => MoodVisualMeta {
            icon: AppIcon::TreePalm,
            tint: hsla(0.44, 0.72, 0.50, 1.0),
            subtitle: "Mollywood OSTs",
        },
        "marathi" => MoodVisualMeta {
            icon: AppIcon::Theater,
            tint: hsla(0.07, 0.84, 0.56, 1.0),
            subtitle: "Film pop & stage",
        },
        "metal" => MoodVisualMeta {
            icon: AppIcon::Skull,
            tint: hsla(0.99, 0.74, 0.56, 1.0),
            subtitle: "Heavy riffs & power",
        },
        "monsoon" => MoodVisualMeta {
            icon: AppIcon::Umbrella,
            tint: hsla(0.55, 0.76, 0.58, 1.0),
            subtitle: "Rainy day classics",
        },
        "pop" => MoodVisualMeta {
            icon: AppIcon::Headphones,
            tint: hsla(0.89, 0.82, 0.62, 1.0),
            subtitle: "Global chart-toppers",
        },
        "punjabi" => MoodVisualMeta {
            icon: AppIcon::Drum,
            tint: hsla(0.12, 0.88, 0.56, 1.0),
            subtitle: "Bhangra & urban pop",
        },
        "r&b & soul" => MoodVisualMeta {
            icon: AppIcon::HeartHandshake,
            tint: hsla(0.82, 0.70, 0.60, 1.0),
            subtitle: "Smooth vocals & groove",
        },
        "reggae & caribbean" => MoodVisualMeta {
            icon: AppIcon::Sun,
            tint: hsla(0.28, 0.76, 0.54, 1.0),
            subtitle: "Island riddims & dub",
        },
        "rock" => MoodVisualMeta {
            icon: AppIcon::Guitar,
            tint: hsla(0.01, 0.82, 0.58, 1.0),
            subtitle: "Guitars & arenas",
        },
        "tamil" => MoodVisualMeta {
            icon: AppIcon::DiscAlbum,
            tint: hsla(0.60, 0.78, 0.62, 1.0),
            subtitle: "Kollywood & scores",
        },
        "telugu" => MoodVisualMeta {
            icon: AppIcon::Crown,
            tint: hsla(0.11, 0.84, 0.58, 1.0),
            subtitle: "Tollywood & melodies",
        },
        _ => {
            let hue = ((ix * 47 + 19) % 360) as f32 / 360.0;
            let tint = hsla(hue, 0.74, 0.58, 1.0);
            let icon = if key.contains("hip") || key.contains("rap") {
                AppIcon::Mic
            } else if key.contains("rock") || key.contains("punk") || key.contains("blues") {
                AppIcon::Guitar
            } else if key.contains("metal") {
                AppIcon::Skull
            } else if key.contains("jazz") || key.contains("funk") || key.contains("soul") {
                AppIcon::Turntable
            } else if key.contains("class") || key.contains("piano") {
                AppIcon::Piano
            } else if key.contains("electr")
                || key.contains("dance")
                || key.contains("house")
                || key.contains("techno")
                || key.contains("edm")
            {
                AppIcon::SlidersVertical
            } else if key.contains("indie") || key.contains("alt") {
                AppIcon::Disc3
            } else if key.contains("folk") || key.contains("acoust") || key.contains("country") {
                AppIcon::Feather
            } else if key.contains("latin") || key.contains("reggae") || key.contains("sertanejo") {
                AppIcon::Sunrise
            } else if key.contains("pop") {
                AppIcon::Headphones
            } else if key.contains("anime") || key.contains("soundtrack") || key.contains("film") {
                AppIcon::Film
            } else if key.contains("kid") || key.contains("family") {
                AppIcon::HouseHeart
            } else if key.contains("christ") || key.contains("gospel") || key.contains("holiday") {
                AppIcon::Flame
            } else if key.contains("decade") || key.contains("80s") || key.contains("90s") || key.contains("70s") {
                AppIcon::Clock
            } else if key.contains("podcast") || key.contains("talk") {
                AppIcon::Radio
            } else if from_moods {
                AppIcon::Sparkles
            } else {
                AppIcon::Globe
            };
            let subtitle = if from_moods {
                "Curated vibe mix"
            } else {
                "Genre spotlight"
            };
            MoodVisualMeta {
                icon,
                tint,
                subtitle,
            }
        }
    }
}

pub fn mood_pill(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    dot_color: Option<Hsla>,
    active: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
    mood_pill_icon(id, label, dot_color, None, active, palette)
}

pub fn mood_pill_icon(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    accent_color: Option<Hsla>,
    icon: Option<AppIcon>,
    active: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
    let icon_color = if active {
        palette.cta_fg
    } else if let Some(tint) = accent_color {
        hsla(
            tint.h,
            tint.s,
            if palette.is_dark {
                tint.l.max(0.68)
            } else {
                tint.l.min(0.42)
            },
            1.0,
        )
    } else {
        palette.text_muted
    };

    h_flex()
        .id(id.into())
        .h(px(32.))
        .items_center()
        .gap_2()
        .px_3p5()
        .rounded_full()
        .bg(if active {
            palette.cta_bg
        } else {
            palette.pill_bg
        })
        .border_1()
        .border_color(if active {
            palette.cta_bg
        } else {
            palette.subtle_border
        })
        .cursor_pointer()
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(palette.card_hover_bg)
                    .border_color(accent_color.unwrap_or(palette.specular_border))
            }
        })
        .when_some(icon, |this, ic| {
            this.child(Icon::new(ic).xsmall().text_color(icon_color))
        })
        .when(icon.is_none() && accent_color.is_some(), |this| {
            this.child(
                div()
                    .size(px(7.))
                    .rounded_full()
                    .bg(accent_color.unwrap_or(palette.accent)),
            )
        })
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(if active {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if active {
                    palette.cta_fg
                } else {
                    palette.text_primary
                })
                .child(label.into()),
        )
}

/// Computes balanced per-tile width for mood/genre Bento grids so rows align cleanly at every viewport width.
pub fn mood_tile_width(content_width: f32, large: bool) -> f32 {
    let gap = 16.0_f32;
    let cols: usize = if large {
        if content_width < 540.0 {
            2
        } else if content_width < 820.0 {
            3
        } else if content_width < 1120.0 {
            4
        } else {
            5
        }
    } else if content_width < 480.0 {
        2
    } else if content_width < 720.0 {
        3
    } else if content_width < 980.0 {
        4
    } else if content_width < 1260.0 {
        5
    } else {
        6
    };
    ((content_width - gap * (cols.saturating_sub(1) as f32)) / cols as f32 - 0.5).max(150.0)
}

/// Maps Genre titles to expressive language script glyphs or monograms matching Android Discover tiles.
pub fn genre_script_glyph(title: &str) -> Option<&'static str> {
    let k = title.trim().to_ascii_lowercase();
    let glyph = if k.contains("bengali") {
        "ব"
    } else if k.contains("hindi") || k.contains("bollywood") || k.contains("desi") {
        "अ"
    } else if k.contains("tamil") || k.contains("kollywood") {
        "அ"
    } else if k.contains("telugu") || k.contains("tollywood") {
        "అ"
    } else if k.contains("punjabi") {
        "ਪ"
    } else if k.contains("malayalam") || k.contains("mollywood") {
        "അ"
    } else if k.contains("kannada") || k.contains("sandalwood") {
        "ಕ"
    } else if k.contains("gujarati") {
        "ગ"
    } else if k.contains("marathi") {
        "म"
    } else if k.contains("bhojpuri") {
        "भ"
    } else if k.contains("haryanvi") {
        "ह"
    } else if k.contains("assamese") {
        "অ"
    } else if k.contains("odia") || k.contains("oriya") {
        "ଅ"
    } else if k.contains("urdu") || k.contains("ghazal") || k.contains("sufi") {
        "غ"
    } else if k.contains("arabic") {
        "ع"
    } else if k.contains("j-pop") || k.contains("japanese") || k.contains("anime") {
        "あ"
    } else if k.contains("k-pop") || k.contains("korean") {
        "가"
    } else if k.contains("mandarin") || k.contains("cantonese") || k.contains("chinese") {
        "乐"
    } else if k.contains("carnatic") || k.contains("hindustani") || k.contains("classical") || k.contains("devotional") {
        "ॐ"
    } else if k.contains("african") || k.contains("afro") {
        "AF"
    } else if k.contains("country") {
        "CW"
    } else if k.contains("electronic") || k.contains("dance") || k.contains("edm") || k.contains("house") {
        "ED"
    } else if k.contains("decade") || k.contains("80s") || k.contains("90s") {
        "90"
    } else if k.contains("hip-hop") || k.contains("rap") {
        "HH"
    } else if k.contains("jazz") {
        "JZ"
    } else if k.contains("rock") {
        "RK"
    } else if k.contains("metal") {
        "MT"
    } else if k.contains("latin") || k.contains("reggae") {
        "LT"
    } else if k.contains("r&b") || k.contains("soul") {
        "RB"
    } else if k.contains("indie") || k.contains("folk") {
        "IN"
    } else if k.contains("pop") {
        "POP"
    } else {
        return None;
    };
    Some(glyph)
}

/// Frosted square-ish Bento card for Discover moods and genres with a tinted icon or language glyph badge and subtitle.
pub fn mood_tile_card(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    meta: MoodVisualMeta,
    card_w: f32,
    large: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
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
    let badge_sz = if large { 42.0 } else { 36.0 };
    let badge_radius = if large { 13.0 } else { 11.0 };
    let card_h = if large {
        (card_w * 0.86).clamp(148.0, 184.0)
    } else {
        (card_w * 0.84).clamp(134.0, 166.0)
    };
    let title_str: SharedString = title.into();
    let script_glyph = if large { None } else { genre_script_glyph(title_str.as_ref()) };
    let display_title = truncate_words(title_str.as_ref(), if large { 34 } else { 30 });

    v_flex()
        .id(id.into())
        .relative()
        .w(px(card_w))
        .h(px(card_h))
        .p_4()
        .justify_between()
        .overflow_hidden()
        .rounded(px(20.))
        .bg(palette.card_bg)
        .border_1()
        .border_color(palette.subtle_border)
        .shadow_md()
        .cursor_pointer()
        .hover(|s| {
            s.bg(palette.card_hover_bg).border_color(
                meta.tint
                    .opacity(if palette.is_dark { 0.68 } else { 0.74 }),
            )
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(20.))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(
                        meta.tint.opacity(if large {
                            if palette.is_dark { 0.20 } else { 0.14 }
                        } else if palette.is_dark {
                            0.15
                        } else {
                            0.10
                        }),
                        0.0,
                    ),
                    linear_color_stop(meta.tint.opacity(0.0), 0.78),
                )),
        )
        .child(
            div()
                .absolute()
                .top(px(-22.))
                .right(px(-22.))
                .size(px(if large { 96.0 } else { 82.0 }))
                .rounded_full()
                .bg(meta.tint.opacity(if palette.is_dark { 0.10 } else { 0.08 })),
        )
        .when_some(script_glyph, |this, glyph| {
            this.child(
                div()
                    .absolute()
                    .bottom(px(8.))
                    .right(px(14.))
                    .text_size(px(42.))
                    .line_height(px(44.))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(icon_color.opacity(if palette.is_dark { 0.20 } else { 0.16 }))
                    .child(glyph),
            )
        })
        .child(
            h_flex()
                .relative()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .size(px(badge_sz))
                        .flex_shrink_0()
                        .rounded(px(badge_radius))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(meta
                            .tint
                            .opacity(if palette.is_dark { 0.22 } else { 0.15 }))
                        .border_1()
                        .border_color(
                            meta.tint
                                .opacity(if palette.is_dark { 0.44 } else { 0.34 }),
                        )
                        .child(if let Some(glyph) = script_glyph {
                            div()
                                .text_size(px(if glyph.chars().count() == 1 { 17. } else { 12. }))
                                .font_weight(FontWeight::EXTRA_BOLD)
                                .text_color(icon_color)
                                .child(glyph)
                                .into_any_element()
                        } else if large {
                            Icon::new(meta.icon)
                                .large()
                                .text_color(icon_color)
                                .into_any_element()
                        } else {
                            Icon::new(meta.icon)
                                .small()
                                .text_color(icon_color)
                                .into_any_element()
                        }),
                ),
        )
        .child(
            v_flex()
                .relative()
                .w_full()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .text_size(px(if large { 15.5 } else { 14.5 }))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.22))
                        .text_color(palette.text_primary)
                        .child(display_title),
                )
                .child(
                    div()
                        .w_full()
                        .text_size(px(if large { 12.0 } else { 11.5 }))
                        .text_color(palette.text_muted)
                        .truncate()
                        .child(meta.subtitle),
                ),
        )
}

#[derive(Clone, Default)]
struct PillTrackBounds {
    row: Bounds<Pixels>,
    items: Vec<Bounds<Pixels>>,
    placed: Option<(usize, Pixels, Pixels, Pixels, Pixels)>,
}

/// Shared spring-animated sliding pill capsule track used by segmented tabs and the floating nav dock.
#[derive(IntoElement)]
pub struct AnimatedPillTrack {
    id_ns: &'static str,
    selected_ix: Option<usize>,
    items: Vec<AnyElement>,
    track_bg: Hsla,
    track_border: Hsla,
    active_bg: Hsla,
    active_border: Hsla,
    pad_x: f32,
    pad_y: f32,
    gap_px: f32,
    track_h: Option<f32>,
    dock_shadow: bool,
    pill_shadow: bool,
    occlude_track: bool,
    wrap_items: bool,
}

impl AnimatedPillTrack {
    pub fn new(
        id_ns: &'static str,
        selected_ix: Option<usize>,
        items: Vec<AnyElement>,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id_ns,
            selected_ix,
            items,
            track_bg: palette.pill_bg,
            track_border: palette.subtle_border,
            active_bg: palette.pill_active_bg,
            active_border: palette.specular_border,
            pad_x: 4.0,
            pad_y: 4.0,
            gap_px: 4.0,
            track_h: None,
            dock_shadow: false,
            pill_shadow: !palette.is_dark,
            occlude_track: false,
            wrap_items: true,
        }
    }

    pub fn with_padding(mut self, pad_x: f32, pad_y: f32) -> Self {
        self.pad_x = pad_x;
        self.pad_y = pad_y;
        self
    }

    pub fn with_gap(mut self, gap_px: f32) -> Self {
        self.gap_px = gap_px;
        self
    }

    pub fn with_height(mut self, h_px: f32) -> Self {
        self.track_h = Some(h_px);
        self
    }

    pub fn with_track_surface(mut self, bg: Hsla, border: Hsla) -> Self {
        self.track_bg = bg;
        self.track_border = border;
        self
    }

    pub fn with_dock_shadow(mut self, shadow: bool) -> Self {
        self.dock_shadow = shadow;
        self
    }

    pub fn with_occlude(mut self, occlude: bool) -> Self {
        self.occlude_track = occlude;
        self
    }

    pub fn with_wrap(mut self, wrap: bool) -> Self {
        self.wrap_items = wrap;
        self
    }
}

impl RenderOnce for AnimatedPillTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = window.current_view();
        let bounds_state = window.use_keyed_state(format!("{}-pill-bounds", self.id_ns), cx, |_, _| {
            Rc::new(RefCell::new(PillTrackBounds::default()))
        });
        let last_rect = window.use_keyed_state(format!("{}-pill-last", self.id_ns), cx, |_, _| {
            None::<(Pixels, Pixels, Pixels, Pixels)>
        });
        let rc = bounds_state.read(cx).clone();
        let num_items = self.items.len();
        rc.borrow_mut().items.resize(num_items, Bounds::default());

        let measured_target = {
            let mut st = rc.borrow_mut();
            if let Some(sel) = self.selected_ix
                && st.row.size.width > px(0.)
                && let Some(item_b) = st.items.get(sel).filter(|b| b.size.width > px(0.))
            {
                let rect = (
                    item_b.origin.x - st.row.origin.x,
                    item_b.origin.y - st.row.origin.y,
                    item_b.size.width,
                    item_b.size.height,
                );
                st.placed = Some((sel, rect.0, rect.1, rect.2, rect.3));
                Some(rect)
            } else {
                None
            }
        };

        if let Some(rect) = measured_target {
            last_rect.update(cx, |v, _| *v = Some(rect));
        }

        let active_target = measured_target.or_else(|| *last_rect.read(cx));
        let alpha = spring(
            (self.id_ns, "pill-alpha"),
            if self.selected_ix.is_some() { 1.0f32 } else { 0.0f32 },
            cx.theme().motion_tokens().spring_control,
            window,
            cx,
        );

        let slide_policy = Spring::new(Duration::from_millis(240))
            .with_damping(0.86)
            .with_epsilon(0.1);
        let indicator: Option<AnyElement> =
            if let Some((to_left, to_top, to_w, to_h)) = active_target
                && to_w > px(0.)
                && alpha > 0.01
            {
                let left = spring((self.id_ns, "pill-left"), to_left, slide_policy.clone(), window, cx);
                let top = spring((self.id_ns, "pill-top"), to_top, slide_policy.clone(), window, cx);
                let width = spring((self.id_ns, "pill-width"), to_w, slide_policy.clone(), window, cx);
                let height = spring((self.id_ns, "pill-height"), to_h, slide_policy, window, cx);
                Some(
                    div()
                        .absolute()
                        .left(left)
                        .top(top)
                        .w(width)
                        .h(height)
                        .rounded_full()
                        .opacity(alpha.clamp(0.0, 1.0))
                        .bg(self.active_bg)
                        .border_1()
                        .border_color(self.active_border)
                        .when(self.pill_shadow, |s| s.shadow_sm())
                        .into_any_element(),
                )
            } else {
                None
            };

        let child_els = self.items.into_iter().enumerate().map(|(ix, child)| {
            let rc_item = rc.clone();
            div()
                .flex_shrink_0()
                .on_prepaint(move |bounds, _, _| {
                    let mut st = rc_item.borrow_mut();
                    if let Some(slot) = st.items.get_mut(ix) {
                        *slot = bounds;
                    }
                })
                .child(child)
        });

        let selected_ix = self.selected_ix;
        let rc_row = rc.clone();
        let items_row = h_flex()
            .relative()
            .items_center()
            .gap(px(self.gap_px))
            .when(self.wrap_items, |s| s.flex_wrap())
            .when_some(indicator, |s, ind| s.child(ind))
            .children(child_els)
            .on_prepaint(move |row_bounds, window, _| {
                let mut st = rc_row.borrow_mut();
                st.row = row_bounds;
                if let Some(sel) = selected_ix
                    && row_bounds.size.width > px(0.)
                    && let Some(&b) = st.items.get(sel)
                    && b.size.width > px(0.)
                {
                    let rel = (
                        sel,
                        b.origin.x - row_bounds.origin.x,
                        b.origin.y - row_bounds.origin.y,
                        b.size.width,
                        b.size.height,
                    );
                    if st.placed != Some(rel) {
                        window.on_next_frame(move |_, cx| cx.notify(view));
                    }
                }
            });

        h_flex()
            .id(self.id_ns)
            .min_w_0()
            .max_w_full()
            .when_some(self.track_h, |s, h| s.h(px(h)))
            .px(px(self.pad_x))
            .py(px(self.pad_y))
            .items_center()
            .when(!self.wrap_items, |s| s.flex_shrink_0())
            .rounded(px(22.))
            .bg(self.track_bg)
            .border_1()
            .border_color(self.track_border)
            .when(self.dock_shadow, |s| s.shadow_2xl())
            .when(self.occlude_track, |s| s.occlude())
            .child(items_row)
    }
}

pub fn segmented_glass_tabs(
    id_ns: &'static str,
    labels: &[&'static str],
    selected_ix: usize,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
    on_select: impl Fn(&mut PulseMusicApp, usize, &mut Window, &mut Context<PulseMusicApp>) + 'static,
) -> AnimatedPillTrack {
    let on_select = Rc::new(on_select);
    let items: Vec<AnyElement> = labels
        .iter()
        .copied()
        .enumerate()
        .map(|(ix, label)| {
            let active = ix == selected_ix;
            let cb = on_select.clone();
            div()
                .id((id_ns, ix))
                .px_3p5()
                .py_1()
                .rounded_full()
                .cursor_pointer()
                .border_1()
                .border_color(hsla(0., 0., 0., 0.))
                .hover(|s| if active { s } else { s.bg(palette.card_hover_bg) })
                .text_size(px(12.5))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if active {
                    palette.text_primary
                } else {
                    palette.text_muted
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    cb(this, ix, window, cx);
                }))
                .child(label)
                .into_any_element()
        })
        .collect();

    AnimatedPillTrack::new(id_ns, Some(selected_ix), items, palette)
        .with_padding(3.0, 3.0)
        .with_gap(3.0)
}

#[allow(clippy::too_many_arguments)]
fn poster_tile(
    id_ns: &'static str,
    ix: usize,
    title: String,
    subtitle: String,
    thumbnail_url: Option<String>,
    circular: bool,
    is_explicit: bool,
    rank: Option<String>,
    width_px: f32,
    palette: GlassPalette,
) -> Stateful<Div> {
    let art_size = (width_px - 14.0).max(146.0);
    let radius = if circular { art_size * 0.5 } else { 14.0 };

    v_flex()
        .id((id_ns, ix))
        .w(px(width_px))
        .flex_shrink_0()
        .p_1p5()
        .gap_2p5()
        .rounded(px(18.))
        .border_1()
        .border_color(hsla(0., 0., 0., 0.))
        .cursor_pointer()
        .hover(|this| {
            this.bg(palette.card_hover_bg)
                .border_color(palette.accent.opacity(0.65))
                .shadow_lg()
        })
        .child(
            div()
                .relative()
                .size(px(art_size))
                .rounded(px(radius))
                .shadow_xl()
                .child(cover_art(
                    thumbnail_url.as_deref(),
                    art_size,
                    radius,
                    palette,
                ))
                .when_some(rank, |this, rk| {
                    this.child(
                        div()
                            .absolute()
                            .top_2p5()
                            .left_2p5()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(hsla(0., 0., 0., 0.74))
                            .border_1()
                            .border_color(palette.specular_border)
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(hsla(0., 0., 0.99, 1.0))
                            .child(format!("#{rk}")),
                    )
                }),
        )
        .child(
            v_flex()
                .gap_1()
                .min_w_0()
                .px_1()
                .child(
                    h_flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(title),
                        )
                        .when(is_explicit, |this| this.child(explicit_badge(palette))),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.text_muted)
                        .child(subtitle),
                ),
        )
}

pub fn media_card(
    id_ns: &'static str,
    ix: usize,
    item: MediaCardItem,
    width_px: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let item_open = item.clone();
    let is_artist = item.kind == "artist";
    let subtitle = if item.subtitle.is_empty() && item.rank.is_none() {
        item.kind.to_uppercase()
    } else {
        item.subtitle
    };

    poster_tile(
        id_ns,
        ix,
        item.title,
        subtitle,
        item.thumbnail_url,
        is_artist,
        item.is_explicit,
        item.rank,
        width_px,
        palette,
    )
    .on_click(cx.listener(move |this, _, window, cx| {
        this.open_card(&item_open, window, cx);
    }))
    .into_any_element()
}

pub fn track_poster_card(
    id_ns: &'static str,
    ix: usize,
    track: TrackItem,
    queue_context: Vec<TrackItem>,
    width_px: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let subtitle = track.artist_line();
    let play_tr = track.clone();
    poster_tile(
        id_ns,
        ix,
        track.title,
        subtitle,
        track.thumbnail_url,
        false,
        track.is_explicit,
        None,
        width_px,
        palette,
    )
    .on_click(cx.listener(move |this, _, _, cx| {
        let fetch_radio = queue_context.len() <= 1;
        this.play_track(play_tr.clone(), Some(queue_context.clone()), fetch_radio, cx);
    }))
    .into_any_element()
}

#[derive(IntoElement)]
struct HorizontalShelfContainer {
    id_ns: &'static str,
    cards: Vec<AnyElement>,
}

impl RenderOnce for HorizontalShelfContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll_handle = window
            .use_keyed_state((self.id_ns, 9000usize), cx, |_, _| ScrollHandle::default())
            .read(cx)
            .clone();

        div()
            .id((self.id_ns, 9001usize))
            .relative()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .child(
                div()
                    .id((self.id_ns, 9002usize))
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&scroll_handle)
                    .child(
                        h_flex()
                            .w_auto()
                            .min_w_full()
                            .flex_none()
                            .gap_4()
                            .pb_3()
                            .children(self.cards),
                    ),
            )
            // Capture-phase horizontal mask handles trackpad swipes & stops propagation
            // so vertical page scrolling never triggers while horizontally scrolling a shelf.
            .child(
                ScrollableMask::new(Axis::Horizontal, &scroll_handle)
                    .id((self.id_ns, 9003usize)),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(
                        Scrollbar::horizontal(&scroll_handle)
                            .id((self.id_ns, 9004usize))
                            .viewport_from_layout(),
                    ),
            )
    }
}

pub fn horizontal_shelf(
    id_ns: &'static str,
    items: &[MediaCardItem],
    card_width_px: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let cards = items
        .iter()
        .enumerate()
        .map(|(ix, item)| media_card(id_ns, ix, item.clone(), card_width_px, palette, cx))
        .collect();
    HorizontalShelfContainer { id_ns, cards }
}

pub fn horizontal_track_shelf(
    id_ns: &'static str,
    tracks: &[TrackItem],
    card_width_px: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let ctx = tracks.to_vec();
    let cards = tracks
        .iter()
        .enumerate()
        .map(|(ix, tr)| {
            track_poster_card(id_ns, ix, tr.clone(), ctx.clone(), card_width_px, palette, cx)
        })
        .collect();
    HorizontalShelfContainer { id_ns, cards }
}

#[allow(clippy::too_many_arguments)]
pub fn track_row(
    id_ns: &'static str,
    ix: usize,
    track: TrackItem,
    queue_context: Vec<TrackItem>,
    show_index: bool,
    show_album: bool,
    palette: GlassPalette,
    app: &PulseMusicApp,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let is_active = app
        .current_track()
        .is_some_and(|cur| cur.video_id == track.video_id);
    let is_liked = track.like_status.as_deref() == Some("LIKE")
        || app.is_track_liked(&track.video_id);
    let is_queued = !is_active && app.manually_queued_ids.contains(&track.video_id);
    let play_track = track.clone();
    let next_track = track.clone();
    let end_track = track.clone();
    let vid_like = track.video_id.clone();
    let artist_refs: Vec<ArtistRef> = track
        .artists
        .iter()
        .filter_map(|a| {
            let cleaned = strip_play_stats_text(&a.name);
            if cleaned.is_empty() {
                None
            } else {
                Some(ArtistRef {
                    name: cleaned,
                    id: a.id.clone(),
                })
            }
        })
        .collect();
    let album_ref = track.album.clone();

    h_flex()
        .id((id_ns, ix))
        .w_full()
        .min_h(px(52.))
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_1p5()
        .rounded(px(12.))
        .border_1()
        .cursor_pointer()
        .bg(if is_active {
            palette.pill_bg
        } else {
            hsla(0., 0., 0., 0.)
        })
        .border_color(if is_active {
            palette.active_ring
        } else {
            hsla(0., 0., 0., 0.)
        })
        .when(is_active, |this| this.shadow_sm())
        .hover(|this| {
            this.bg(if is_active {
                palette.pill_active_bg
            } else {
                palette.card_hover_bg
            })
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            let fetch_radio = queue_context.len() <= 1;
            this.play_track(
                play_track.clone(),
                Some(queue_context.clone()),
                fetch_radio,
                cx,
            );
        }))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_3()
                .when(show_index, |this| {
                    this.child(
                        div()
                            .w(px(24.))
                            .flex()
                            .justify_center()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if is_active {
                                palette.text_primary
                            } else {
                                palette.text_muted
                            })
                            .map(|el| {
                                if is_active && app.audio_snapshot.is_playing {
                                    el.child(
                                        Icon::new(AppIcon::AudioLines)
                                            .xsmall()
                                            .text_color(palette.accent),
                                    )
                                } else {
                                    el.child(format!("{:02}", ix + 1))
                                }
                            }),
                    )
                })
                .child(cover_art(
                    track.thumbnail_url.as_deref(),
                    40.0,
                    8.0,
                    palette,
                ))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(track.title.clone()),
                        )
                        .child(if artist_refs.is_empty() {
                            h_flex()
                                .min_w_0()
                                .items_center()
                                .gap_1p5()
                                .when(track.is_explicit, |this| this.child(explicit_badge(palette)))
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(12.5))
                                        .text_color(palette.text_muted)
                                        .child(track.artist_line()),
                                )
                                .into_any_element()
                        } else {
                            let art_len = artist_refs.len();
                            h_flex()
                                .min_w_0()
                                .overflow_hidden()
                                .items_center()
                                .when(track.is_explicit, |this| {
                                    this.child(div().mr_1p5().child(explicit_badge(palette)))
                                })
                                .children(artist_refs.into_iter().enumerate().map(|(a_ix, art)| {
                                    let art_click = art.clone();
                                    let label = if a_ix + 1 < art_len {
                                        format!("{}, ", art.name)
                                    } else {
                                        art.name.clone()
                                    };
                                    div()
                                        .id((id_ns, ix * 1000 + 20 + a_ix))
                                        .flex_shrink_0()
                                        .text_size(px(12.5))
                                        .text_color(palette.text_muted)
                                        .cursor_pointer()
                                        .hover(|s| s.text_color(palette.text_primary))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.open_artist_ref(art_click.clone(), window, cx);
                                        }))
                                        .child(label)
                                }))
                                .into_any_element()
                        }),
                ),
        )
        .when(show_album, |this| {
            this.child(
                div()
                    .id((id_ns, ix * 1000 + 2))
                    .w(px(155.))
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.5))
                    .text_color(palette.text_muted)
                    .when_some(album_ref.clone(), |el, alb| {
                        let alb_id = alb.id.clone();
                        el.when(alb_id.is_some(), |s| {
                            s.hover(|h| h.text_color(palette.text_primary)).on_click(
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    if let Some(id) = &alb_id {
                                        this.navigate(Route::Album(id.clone()), window, cx);
                                    }
                                }),
                            )
                        })
                        .child(alb.name)
                    }),
            )
        })
        .child(
            h_flex()
                .items_center()
                .gap_1()
                .flex_shrink_0()
                .child(
                    div()
                        .id((id_ns, ix * 1000 + 3))
                        .size(px(28.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(palette.pill_bg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.toggle_like_track(vid_like.clone(), window, cx);
                        }))
                        .child(
                            Icon::new(AppIcon::Heart).xsmall().text_color(if is_liked {
                                palette.accent
                            } else {
                                palette.text_muted
                            }),
                        ),
                )
                .when(!is_active, |this| {
                    this.child(
                        div()
                            .id((id_ns, ix * 1000 + 4))
                            .size(px(28.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(palette.pill_bg))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.toggle_queue_track(next_track.clone(), window, cx);
                            }))
                            .child(
                                Icon::new(if is_queued {
                                    AppIcon::ListCheck
                                } else {
                                    AppIcon::ListPlus
                                })
                                .xsmall()
                                .text_color(if is_queued {
                                    palette.accent
                                } else {
                                    palette.text_muted
                                }),
                            ),
                    )
                    .child(
                        div()
                            .id((id_ns, ix * 1000 + 5))
                            .size(px(28.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(palette.pill_bg))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.enqueue_end(end_track.clone(), window, cx);
                            }))
                            .child(
                                Icon::new(AppIcon::Plus)
                                    .xsmall()
                                    .text_color(palette.text_muted),
                            ),
                    )
                })
                .child({
                    let dl_track = track.clone();
                    let is_dl = app.downloads.is_downloaded(&dl_track.video_id);
                    let is_dlin = app.downloads.is_downloading(&dl_track.video_id);
                    div()
                        .id((id_ns, ix * 1000 + 6))
                        .size(px(28.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(palette.pill_bg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.toggle_download_track(dl_track.clone(), window, cx);
                        }))
                        .child(if is_dlin {
                            Spinner::new().xsmall().color(palette.accent).into_any_element()
                        } else {
                            Icon::new(if is_dl {
                                AppIcon::CircleCheck
                            } else {
                                AppIcon::ArrowDown
                            })
                            .xsmall()
                            .text_color(if is_dl {
                                palette.accent
                            } else {
                                palette.text_muted
                            })
                            .into_any_element()
                        })
                })
                .when_some(
                    track.duration.filter(|d| !d.trim().is_empty()),
                    |this, dur| {
                        this.child(
                            div()
                                .w(px(42.))
                                .text_right()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(palette.text_muted)
                                .child(dur),
                        )
                    },
                ),
        )
        .into_any_element()
}

pub fn responsive_card_grid(
    id_ns: &'static str,
    items: &[MediaCardItem],
    viewport_width_px: f32,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let cols = poster_columns(viewport_width_px);
    let avail = (viewport_width_px - 32.0).max(360.0);
    let gap = 16.0;
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).clamp(162.0, 204.0);

    h_flex()
        .w_full()
        .min_w_0()
        .flex_wrap()
        .gap(px(gap))
        .children(
            items
                .iter()
                .enumerate()
                .map(|(ix, item)| media_card(id_ns, ix, item.clone(), card_w, palette, cx)),
        )
}

pub fn skeleton_shelf(count: usize, palette: GlassPalette) -> impl IntoElement {
    h_flex().w_full().gap_5().overflow_hidden().children((0..count).map(|_| {
        v_flex()
            .w(px(230.))
            .flex_shrink_0()
            .gap_3()
            .child(Skeleton::new().w(px(220.)).h(px(220.)).rounded(px(18.)))
            .child(Skeleton::new().w(px(150.)).h(px(16.)).rounded(px(6.)))
            .child(Skeleton::new().w(px(100.)).h(px(13.)).rounded(px(6.)))
            .bg(palette.card_bg.opacity(0.0))
    }))
}

fn live_card_row(
    id_ns: &'static str,
    ix: usize,
    item: MediaCardItem,
    badge: &'static str,
    circular: bool,
    selected: bool,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let click_item = item.clone();
    let radius = if circular { 23.0 } else { 10.0 };
    h_flex()
        .id((id_ns, ix))
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(12.))
        .border_1()
        .border_color(if selected {
            palette.active_ring
        } else {
            hsla(0., 0., 0., 0.)
        })
        .bg(if selected {
            palette.pill_active_bg
        } else {
            hsla(0., 0., 0., 0.)
        })
        .cursor_pointer()
        .hover(|s| s.bg(palette.card_hover_bg))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_live_card(&click_item, window, cx);
        }))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_3()
                .child(cover_art(item.thumbnail_url.as_deref(), 46.0, radius, palette))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(item.title),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .text_color(palette.text_muted)
                                .child(if item.subtitle.is_empty() {
                                    badge.to_string()
                                } else {
                                    item.subtitle
                                }),
                        ),
                ),
        )
        .child(
            div()
                .px_2p5()
                .py_1()
                .rounded_full()
                .bg(palette.pill_bg)
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.text_muted)
                .child(badge),
        )
        .into_any_element()
}

#[derive(Clone, Debug)]
pub enum SearchNavTarget {
    Card(MediaCardItem),
    Track(TrackItem),
    ViewAll(String),
    RecentSearch(String),
    QuickJump {
        route: Route,
        library_tab: Option<LibraryTab>,
    },
}

#[derive(Clone)]
pub struct QuickJumpDest {
    pub label: &'static str,
    pub subtitle: &'static str,
    pub route: Route,
    pub library_tab: Option<LibraryTab>,
    pub icon: AppIcon,
}

pub fn quick_jump_destinations() -> Vec<QuickJumpDest> {
    vec![
        QuickJumpDest {
            label: "Home",
            subtitle: "For you & top picks",
            route: Route::Home,
            library_tab: None,
            icon: AppIcon::House,
        },
        QuickJumpDest {
            label: "Discover",
            subtitle: "Charts, moods & new releases",
            route: Route::Explore,
            library_tab: None,
            icon: AppIcon::Compass,
        },
        QuickJumpDest {
            label: "Library",
            subtitle: "Playlists, albums & artists",
            route: Route::Library,
            library_tab: Some(LibraryTab::Playlists),
            icon: AppIcon::Library,
        },
        QuickJumpDest {
            label: "Liked Songs",
            subtitle: "Your saved favorites",
            route: Route::Library,
            library_tab: Some(LibraryTab::Songs),
            icon: AppIcon::Heart,
        },
        QuickJumpDest {
            label: "Recently Played",
            subtitle: "Tracks played for 5s+",
            route: Route::Library,
            library_tab: Some(LibraryTab::Recent),
            icon: AppIcon::Clock,
        },
        QuickJumpDest {
            label: "Now Playing",
            subtitle: "Full stage, lyrics & queue",
            route: Route::NowPlaying,
            library_tab: None,
            icon: AppIcon::Disc3,
        },
        QuickJumpDest {
            label: "Settings",
            subtitle: "Appearance, playback & storage",
            route: Route::Settings,
            library_tab: None,
            icon: AppIcon::Settings,
        },
    ]
}

pub fn collect_unified_nav_targets(
    query: &str,
    recent_searches: &[String],
    results: Option<&SearchResponseData>,
) -> Vec<SearchNavTarget> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        let mut out = Vec::new();
        for q in recent_searches.iter().take(6) {
            out.push(SearchNavTarget::RecentSearch(q.clone()));
        }
        for dest in quick_jump_destinations() {
            out.push(SearchNavTarget::QuickJump {
                route: dest.route,
                library_tab: dest.library_tab,
            });
        }
        out
    } else {
        collect_live_nav_targets(query, results)
    }
}

pub fn collect_live_nav_targets(
    query: &str,
    results: Option<&SearchResponseData>,
) -> Vec<SearchNavTarget> {
    let mut out = Vec::new();
    let trimmed = query.trim();
    if let Some(res) = results {
        if let Some(top) = &res.top_result {
            out.push(SearchNavTarget::Card(top.clone()));
        }
        for tr in res.tracks.iter().take(4) {
            out.push(SearchNavTarget::Track(tr.clone()));
        }
        for item in res.artists.iter().take(3) {
            out.push(SearchNavTarget::Card(item.clone()));
        }
        for item in res.albums.iter().take(3) {
            out.push(SearchNavTarget::Card(item.clone()));
        }
        for item in res.podcasts.iter().take(2) {
            out.push(SearchNavTarget::Card(item.clone()));
        }
        for item in res.playlists.iter().take(2) {
            out.push(SearchNavTarget::Card(item.clone()));
        }
    }
    if !trimmed.is_empty() {
        out.push(SearchNavTarget::ViewAll(trimmed.to_string()));
    }
    out
}

fn live_search_queue_btn(
    id_prefix: &'static str,
    id_ix: usize,
    size_px: f32,
    palette: GlassPalette,
) -> Stateful<Div> {
    let icon = if size_px >= 32.0 {
        Icon::new(AppIcon::ListPlus).small()
    } else {
        Icon::new(AppIcon::ListPlus).xsmall()
    };
    div()
        .id((id_prefix, id_ix))
        .size(px(size_px))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(palette.pill_bg)
        .border_1()
        .border_color(palette.subtle_border)
        .cursor_pointer()
        .hover(|s| s.bg(palette.pill_active_bg).border_color(palette.active_ring))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(icon.text_color(palette.text_primary))
}

pub fn render_live_search_results(
    id_prefix: &'static str,
    query: String,
    app: &PulseMusicApp,
    palette: GlassPalette,
    cx: &mut Context<PulseMusicApp>,
) -> AnyElement {
    let trimmed = query.trim().to_string();
    let suggestions = app.search_suggestions.clone();
    let results = app.live_search_results.clone();
    let sel_nav = app.search_nav_index;
    let mut nav_ix: usize = 0;
    let mut panel = v_flex().w_full().gap_3();

    if app.live_search_loading {
        panel = panel.child(
            h_flex()
                .items_center()
                .gap_2p5()
                .px_3()
                .py_1p5()
                .child(Spinner::new().small().color(palette.accent))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(palette.text_muted)
                        .child(format!("Searching \"{trimmed}\"...")),
                ),
        );
    }

    if !suggestions.is_empty() {
        panel = panel.child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .children(suggestions.into_iter().take(4).enumerate().map(|(ix, sug)| {
                    let click_sug = sug.clone();
                    h_flex()
                        .id((id_prefix, 100 + ix))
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
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.search_input
                                .update(cx, |s, cx| s.set_value(click_sug.clone(), window, cx));
                            this.search_nav_index = None;
                            this.fetch_live_search(click_sug.clone(), cx);
                        }))
                        .child(Icon::new(AppIcon::Search).xsmall().text_color(palette.text_muted))
                        .child(div().text_size(px(12.5)).text_color(palette.text_primary).child(sug))
                })),
        );
    }

    if let Some(res) = results {
        let mut any_rendered = false;

        if let Some(top) = res.top_result.clone() {
            any_rendered = true;
            let row_ix = nav_ix;
            nav_ix += 1;
            let selected = sel_nav == Some(row_ix);
            let is_play = top.video_id.is_some();
            let top_click = top.clone();
            let top_q = top.clone();
            let top_radius = if top.kind == "artist" { 26.0 } else { 11.0 };
            panel = panel.child(
                v_flex()
                    .gap_1p5()
                    .child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_muted)
                            .child("TOP RESULT"),
                    )
                    .child(
                        h_flex()
                            .id((id_prefix, 200usize))
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .p_3()
                            .rounded(px(14.))
                            .bg(if selected {
                                palette.pill_active_bg
                            } else {
                                palette.pill_bg
                            })
                            .border_1()
                            .border_color(if selected {
                                palette.active_ring
                            } else {
                                palette.specular_border
                            })
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.pill_active_bg).border_color(palette.active_ring))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_live_card(&top_click, window, cx);
                            }))
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .items_center()
                                    .gap_3p5()
                                    .child(cover_art(
                                        top.thumbnail_url.as_deref(),
                                        52.0,
                                        top_radius,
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
                                                    .text_size(px(15.5))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(palette.text_primary)
                                                    .child(top.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .truncate()
                                                    .text_size(px(12.5))
                                                    .text_color(palette.text_muted)
                                                    .child(top.subtitle.clone()),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .px_4()
                                            .py_1p5()
                                            .rounded_full()
                                            .bg(palette.cta_bg)
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.cta_fg)
                                            .child(if is_play { "Play" } else { "Open" }),
                                    )
                                    .when(is_play, |el| {
                                        el.child(
                                            live_search_queue_btn(id_prefix, 250usize, 32.0, palette)
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.enqueue_card_end(&top_q, window, cx);
                                                })),
                                        )
                                    }),
                            ),
                    ),
            );
        }

        if !res.tracks.is_empty() {
            any_rendered = true;
            let start_ix = nav_ix;
            let count = res.tracks.iter().take(4).count();
            nav_ix += count;
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_muted)
                            .child("SONGS"),
                    )
                    .children(res.tracks.iter().take(4).enumerate().map(|(ix, tr)| {
                        let play_tr = tr.clone();
                        let queue_tr = tr.clone();
                        let is_video = tr.result_type.eq_ignore_ascii_case("video");
                        let selected = sel_nav == Some(start_ix + ix);
                        let sub = if tr.artists.is_empty() {
                            tr.album
                                .as_ref()
                                .map(|a| a.name.clone())
                                .unwrap_or_else(|| "Song".to_string())
                        } else {
                            tr.artist_line()
                        };
                        h_flex()
                            .id((id_prefix, 300 + ix))
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_3()
                            .py_2()
                            .rounded(px(12.))
                            .bg(if selected {
                                palette.pill_active_bg
                            } else {
                                hsla(0., 0., 0., 0.)
                            })
                            .border_1()
                            .border_color(if selected {
                                palette.active_ring
                            } else {
                                hsla(0., 0., 0., 0.)
                            })
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.card_hover_bg))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.play_live_track(play_tr.clone(), window, cx);
                            }))
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .items_center()
                                    .gap_3()
                                    .child(cover_art(
                                        tr.thumbnail_url.as_deref(),
                                        44.0,
                                        9.0,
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
                                                    .text_size(px(14.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(palette.text_primary)
                                                    .child(tr.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .truncate()
                                                    .text_size(px(12.))
                                                    .text_color(palette.text_muted)
                                                    .child(sub),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_shrink_0()
                                    .when(is_video, |el| {
                                        el.child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(palette.pill_bg)
                                                .border_1()
                                                .border_color(palette.subtle_border)
                                                .text_size(px(10.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.text_muted)
                                                .child("Video"),
                                        )
                                    })
                                    .when_some(tr.duration.clone(), |el, d| {
                                        el.child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(palette.text_muted)
                                                .child(d),
                                        )
                                    })
                                    .child(
                                        div()
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .bg(palette.cta_bg)
                                            .text_size(px(11.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.cta_fg)
                                            .child("Play"),
                                    )
                                    .child(
                                        live_search_queue_btn(id_prefix, 350 + ix, 30.0, palette)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                cx.stop_propagation();
                                                this.enqueue_end(queue_tr.clone(), window, cx);
                                            })),
                                    ),
                            )
                    })),
            );
        }

        if !res.artists.is_empty() {
            any_rendered = true;
            let start_ix = nav_ix;
            let count = res.artists.iter().take(3).count();
            nav_ix += count;
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_muted)
                            .child("ARTISTS"),
                    )
                    .children(res.artists.iter().take(3).enumerate().map(|(ix, item)| {
                        live_card_row(
                            id_prefix,
                            400 + ix,
                            item.clone(),
                            "ARTIST",
                            true,
                            sel_nav == Some(start_ix + ix),
                            palette,
                            cx,
                        )
                    })),
            );
        }

        if !res.albums.is_empty() {
            any_rendered = true;
            let start_ix = nav_ix;
            let count = res.albums.iter().take(3).count();
            nav_ix += count;
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_muted)
                            .child("ALBUMS"),
                    )
                    .children(res.albums.iter().take(3).enumerate().map(|(ix, item)| {
                        live_card_row(
                            id_prefix,
                            500 + ix,
                            item.clone(),
                            "ALBUM",
                            false,
                            sel_nav == Some(start_ix + ix),
                            palette,
                            cx,
                        )
                    })),
            );
        }

        if !res.podcasts.is_empty() || !res.playlists.is_empty() {
            any_rendered = true;
            let mut mixed: Vec<(&'static str, MediaCardItem)> = Vec::new();
            for p in res.podcasts.iter().take(2) {
                mixed.push(("PODCAST", p.clone()));
            }
            for pl in res.playlists.iter().take(2) {
                mixed.push(("PLAYLIST", pl.clone()));
            }
            let start_ix = nav_ix;
            nav_ix += mixed.len();
            panel = panel.child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(palette.text_muted)
                            .child("PODCASTS & PLAYLISTS"),
                    )
                    .children(mixed.into_iter().enumerate().map(|(ix, (tag, item))| {
                        live_card_row(
                            id_prefix,
                            600 + ix,
                            item,
                            tag,
                            false,
                            sel_nav == Some(start_ix + ix),
                            palette,
                            cx,
                        )
                    })),
            );
        }

        if !any_rendered && !app.live_search_loading {
            panel = panel.child(
                div()
                    .px_3()
                    .py_3()
                    .text_size(px(13.))
                    .text_color(palette.text_muted)
                    .child("No instant matches found — press Enter for full search."),
            );
        }
    }

    if !trimmed.is_empty() {
        let q_all = trimmed.clone();
        let view_all_selected = sel_nav == Some(nav_ix);
        panel = panel.child(
            div()
                .pt_2()
                .border_t_1()
                .border_color(palette.subtle_border)
                .child(
                    h_flex()
                        .id((id_prefix, 999usize))
                        .w_full()
                        .h(px(40.))
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .rounded(px(12.))
                        .bg(if view_all_selected {
                            palette.pill_active_bg
                        } else {
                            hsla(0., 0., 0., 0.)
                        })
                        .border_1()
                        .border_color(if view_all_selected {
                            palette.active_ring
                        } else {
                            hsla(0., 0., 0., 0.)
                        })
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.card_hover_bg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.close_search_overlays(window, cx);
                            this.search_input
                                .update(cx, |s, cx| s.set_value(q_all.clone(), window, cx));
                            this.navigate(Route::Search, window, cx);
                            this.run_search(q_all.clone(), cx);
                        }))
                        .child(Icon::new(AppIcon::Search).xsmall().text_color(palette.accent))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child(format!("View all results for \"{trimmed}\" (Enter)")),
                        ),
                ),
        );
    }

    panel.into_any_element()
}

pub fn detail_hero_shell(
    backdrop_url: Option<&str>,
    palette: GlassPalette,
    content: impl IntoElement,
) -> Div {
    div()
        .relative()
        .w_full()
        .min_w_0()
        .min_h(px(268.))
        .overflow_hidden()
        .when_some(backdrop_url.filter(|u| !u.is_empty()), |this, art_url| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(if palette.is_dark { 0.50 } else { 0.34 })
                    .child({
                        let bg_id = SharedString::from(format!("detail-bg:{art_url}"));
                        img(art_url.to_string())
                            .id(bg_id)
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .with_loading(move || media_backdrop_fallback(palette))
                            .with_fallback(move || media_backdrop_fallback(palette))
                    }),
            )
        })
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                135.,
                linear_color_stop(
                    palette.accent.opacity(if palette.is_dark { 0.24 } else { 0.14 }),
                    0.0,
                ),
                linear_color_stop(palette.canvas_obsidian.opacity(0.22), 0.7),
            )),
        )
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                90.,
                linear_color_stop(
                    palette.canvas_obsidian.opacity(if palette.is_dark { 0.86 } else { 0.96 }),
                    0.0,
                ),
                linear_color_stop(
                    palette.canvas_obsidian.opacity(if palette.is_dark { 0.24 } else { 0.45 }),
                    0.85,
                ),
            )),
        )
        .child(
            div().absolute().inset_0().bg(linear_gradient(
                180.,
                linear_color_stop(
                    palette.canvas_obsidian.opacity(if palette.is_dark { 0.22 } else { 0.52 }),
                    0.0,
                ),
                linear_color_stop(palette.canvas_obsidian, 1.0),
            )),
        )
        .child(
            div()
                .relative()
                .w_full()
                .min_w_0()
                .min_h(px(268.))
                .pt(px(80.))
                .pb_5()
                .px_8()
                .flex()
                .flex_col()
                .justify_end()
                .child(content),
        )
}

#[cfg(test)]
mod tests {
    use super::{
        SearchNavTarget, collect_unified_nav_targets, format_duration, mood_tile_width,
        mood_visual_meta, quick_jump_destinations, responsive_columns, truncate_words,
    };
    use crate::app_state::{LibraryTab, Route};

    #[test]
    fn truncate_words_preserves_word_boundaries() {
        assert_eq!(truncate_words("Short text", 20), "Short text");
        let bio = "Arijit Singh is an Indian singer and composer known for playback singing";
        let partial_prevented = truncate_words(bio, 30);
        assert_eq!(partial_prevented, "Arijit Singh is an Indian...");
        assert!(!partial_prevented.contains("sing"));
        let out = truncate_words(bio, 35);
        assert_eq!(out, "Arijit Singh is an Indian singer...");
    }

    #[test]
    fn mood_visual_meta_assigns_distinct_mood_and_genre_icons() {
        let chill = mood_visual_meta("Chill", Some("Moods & moments"), 0);
        let focus = mood_visual_meta("Focus", Some("Moods & moments"), 4);
        let workout = mood_visual_meta("Workout", Some("Moods & moments"), 11);
        let monsoon = mood_visual_meta("Monsoon", Some("Genres"), 30);
        let metal = mood_visual_meta("Metal", Some("Genres"), 29);
        assert_ne!(chill.icon.path(), focus.icon.path());
        assert_ne!(focus.icon.path(), workout.icon.path());
        assert_ne!(monsoon.icon.path(), metal.icon.path());
        assert!(!chill.subtitle.is_empty());
        assert!(!monsoon.subtitle.is_empty());
    }

    #[test]
    fn responsive_columns_breakpoints() {
        assert_eq!(responsive_columns(360.0), 2);
        assert_eq!(responsive_columns(539.9), 2);
        assert_eq!(responsive_columns(540.0), 3);
        assert_eq!(responsive_columns(819.9), 3);
        assert_eq!(responsive_columns(820.0), 4);
        assert_eq!(responsive_columns(1119.9), 4);
        assert_eq!(responsive_columns(1120.0), 5);
        assert_eq!(responsive_columns(1419.9), 5);
        assert_eq!(responsive_columns(1420.0), 6);
        assert_eq!(responsive_columns(1920.0), 6);
    }

    #[test]
    fn format_duration_formats_seconds_minutes_hours() {
        assert_eq!(format_duration(-5.0), "0:00");
        assert_eq!(format_duration(0.0), "0:00");
        assert_eq!(format_duration(9.0), "0:09");
        assert_eq!(format_duration(65.9), "1:05");
        assert_eq!(format_duration(3599.0), "59:59");
        assert_eq!(format_duration(3600.0), "1:00:00");
        assert_eq!(format_duration(3661.0), "1:01:01");
    }

    #[test]
    fn unified_nav_targets_empty_query_lists_recent_then_quick_jump() {
        let recent: Vec<String> = (0..8).map(|i| format!("q{i}")).collect();
        let targets = collect_unified_nav_targets("   ", &recent, None);
        let dests = quick_jump_destinations();
        assert_eq!(targets.len(), 6 + dests.len());
        match &targets[0] {
            SearchNavTarget::RecentSearch(q) => assert_eq!(q, "q0"),
            other => panic!("expected RecentSearch, got {other:?}"),
        }
        match &targets[6] {
            SearchNavTarget::QuickJump { route, library_tab } => {
                assert_eq!(*route, Route::Home);
                assert_eq!(*library_tab, None);
            }
            other => panic!("expected QuickJump Home, got {other:?}"),
        }
        match &targets[10] {
            SearchNavTarget::QuickJump { route, library_tab } => {
                assert_eq!(*route, Route::Library);
                assert_eq!(*library_tab, Some(LibraryTab::Recent));
            }
            other => panic!("expected QuickJump Recently Played, got {other:?}"),
        }
    }

    #[test]
    fn mood_tile_width_respects_bento_columns_and_gap() {
        assert!((mood_tile_width(1200.0, true) - 226.7).abs() < 0.2);
        assert!((mood_tile_width(1200.0, false) - 226.7).abs() < 0.2);
        assert!((mood_tile_width(1300.0, false) - 202.83).abs() < 0.2);
        assert_eq!(mood_tile_width(240.0, true), 150.0);
    }
}
