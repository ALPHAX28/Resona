use gpui_kit::{
    assets::IconName as AppIcon,
    component::{
        Icon, Sizable, h_flex, notification::NotificationType, switch::Switch, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

use super::page_back_pill;
use crate::{
    app_state::{PulseMusicApp, Route},
    models::{AudioQualityPref, BackdropStyle, ThemeModePref},
    services::http_client_impl::ReqwestHttpClient,
    ui::{
        components::{glass_card, pill_badge, segmented_glass_tabs},
        theme::{GlassPalette, sync_gpui_theme},
    },
};

fn compact_action_pill(
    id: &'static str,
    icon: AppIcon,
    label: &'static str,
    primary: bool,
    palette: GlassPalette,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .h(px(36.))
        .items_center()
        .gap_2()
        .px_4()
        .rounded_full()
        .bg(if primary { palette.cta_bg } else { palette.pill_bg })
        .border_1()
        .border_color(if primary {
            palette.cta_bg
        } else {
            palette.specular_border
        })
        .cursor_pointer()
        .hover(|s| {
            if primary {
                s.opacity(0.90)
            } else {
                s.bg(palette.card_hover_bg).border_color(palette.active_ring)
            }
        })
        .child(
            Icon::new(icon).xsmall().text_color(if primary {
                palette.cta_fg
            } else {
                palette.text_primary
            }),
        )
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if primary {
                    palette.cta_fg
                } else {
                    palette.text_primary
                })
                .child(label),
        )
}

pub fn render(
    app: &mut PulseMusicApp,
    cx: &mut Context<PulseMusicApp>,
) -> impl IntoElement {
    let palette = GlassPalette::from_app(app.active_accent, app.config.backdrop, cx);
    let audio_cache_mb = app.audio.cache_bytes_size() as f32 / (1024.0 * 1024.0);
    let img_cache_mb = ReqwestHttpClient::img_cache_bytes_size() as f32 / (1024.0 * 1024.0);

    let header = v_flex()
        .w_full()
        .pt_2()
        .gap_3()
        .child(h_flex().w_full().items_center().child(page_back_pill("settings-back", palette, cx)))
        .child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_size(px(28.))
                        .line_height(px(32.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text_primary)
                        .child("Settings"),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(palette.text_muted)
                        .child("Manage your local library, frosted backdrop, playback quality, and audio cache"),
                ),
        );

    let counts = [
        ("Playlists", app.config.local_playlists.len()),
        ("Songs", app.synced_songs().len()),
        ("Albums", app.config.saved_albums.len()),
        ("Artists", app.config.followed_artists.len()),
        ("Podcasts", app.config.saved_podcasts.len()),
        ("Recently Played", app.config.recently_played.len()),
    ];

    let library_sync_card = glass_card(palette)
        .w_full()
        .p_5()
        .rounded(px(18.))
        .gap_4()
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_3()
                .justify_between()
                .items_center()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(220.))
                        .gap_1()
                        .child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(16.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(palette.text_primary)
                                        .child("App Library & Sync"),
                                )
                                .child(pill_badge("On Device", palette)),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(palette.text_muted)
                                .child("Your library syncs automatically on this device as you listen and save music — no account required."),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_2p5()
                        .flex_wrap()
                        .child(
                            compact_action_pill(
                                "settings-open-library",
                                AppIcon::Library,
                                "Open Library",
                                true,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.navigate(Route::Library, window, cx);
                            })),
                        )
                        .child(
                            compact_action_pill(
                                "settings-clear-recent",
                                AppIcon::Trash,
                                "Clear Recently Played",
                                false,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_recently_played(cx);
                                this.toast(
                                    NotificationType::Info,
                                    "Recently played history cleared",
                                    window,
                                    cx,
                                );
                            })),
                        ),
                ),
        )
        .child(
            h_flex()
                .pt_3()
                .border_t_1()
                .border_color(palette.subtle_border)
                .gap_2()
                .flex_wrap()
                .children(counts.into_iter().map(|(label, count)| {
                    h_flex()
                        .items_center()
                        .gap_1p5()
                        .px_3()
                        .py_1()
                        .rounded_full()
                        .bg(palette.pill_bg)
                        .border_1()
                        .border_color(palette.subtle_border)
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child(count.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(palette.text_muted)
                                .child(label),
                        )
                })),
        );

    let theme_labels: Vec<&'static str> = ThemeModePref::ALL.iter().map(|m| m.label()).collect();
    let theme_ix = ThemeModePref::ALL
        .iter()
        .position(|m| *m == app.config.theme_mode)
        .unwrap_or(0);

    let backdrop_labels: Vec<&'static str> = BackdropStyle::ALL.iter().map(|s| s.label()).collect();
    let backdrop_ix = BackdropStyle::ALL
        .iter()
        .position(|s| *s == app.config.backdrop)
        .unwrap_or(0);

    let quality_labels: Vec<&'static str> = AudioQualityPref::ALL.iter().map(|q| q.label()).collect();
    let quality_ix = AudioQualityPref::ALL
        .iter()
        .position(|q| *q == app.config.audio_quality)
        .unwrap_or(0);

    let prefs_card = glass_card(palette)
        .w_full()
        .p_5()
        .rounded(px(18.))
        .gap_2()
        .child(
            div()
                .pb_1()
                .text_size(px(16.5))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child("Appearance & Playback"),
        )
        .child(
            h_flex()
                .py_2p5()
                .justify_between()
                .items_center()
                .flex_wrap()
                .gap_3()
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Theme Mode"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(palette.text_muted)
                                .child("Choose Dark, Light, or follow Windows appearance"),
                        ),
                )
                .child(segmented_glass_tabs(
                    "theme-mode-tabs",
                    &theme_labels,
                    theme_ix,
                    palette,
                    cx,
                    |this, ix, window, cx| {
                        let mode = ThemeModePref::ALL.get(ix).copied().unwrap_or_default();
                        this.set_theme_mode(mode, window, cx);
                    },
                )),
        )
        .child(
            h_flex()
                .py_2p5()
                .border_t_1()
                .border_color(palette.subtle_border)
                .justify_between()
                .items_center()
                .flex_wrap()
                .gap_3()
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Window Glass Backdrop"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(palette.text_muted)
                                .child("Adjust frosted translucency in Dark mode"),
                        ),
                )
                .child(segmented_glass_tabs(
                    "backdrop-tabs",
                    &backdrop_labels,
                    backdrop_ix,
                    palette,
                    cx,
                    |this, ix, window, cx| {
                        let style = BackdropStyle::ALL.get(ix).copied().unwrap_or_default();
                        this.config.backdrop = style;
                        this.config.save();
                        sync_gpui_theme(
                            this.config.dark_mode,
                            this.active_accent,
                            style,
                            Some(window),
                            cx,
                        );
                        cx.notify();
                    },
                )),
        )
        .child(setting_switch(
            "set-dyn-accent",
            "Dynamic Album Accent & Ambient Glow",
            "Tint glass borders & ambient background from current cover art",
            app.config.dynamic_album_accent,
            palette,
            cx.listener(|this, next: &bool, _, cx| {
                this.config.dynamic_album_accent = *next;
                this.config.save();
                cx.notify();
            }),
        ))
        .child(setting_switch(
            "set-prefetch",
            "Pre-fetch Next Track",
            "Prepare upcoming tracks for faster skips",
            app.config.prefetch_next_track,
            palette,
            cx.listener(|this, next: &bool, _, cx| {
                this.config.prefetch_next_track = *next;
                this.config.save();
                cx.notify();
            }),
        ))
        .child(setting_switch(
            "set-allow-explicit",
            "Allow Explicit Content",
            "Show explicit tracks in search and recommendations",
            app.config.allow_explicit,
            palette,
            cx.listener(|this, next: &bool, _, cx| {
                this.set_allow_explicit(*next, cx);
            }),
        ))
        .child(
            h_flex()
                .py_2p5()
                .border_t_1()
                .border_color(palette.subtle_border)
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.text_primary)
                        .child("Audio Quality"),
                )
                .child(segmented_glass_tabs(
                    "quality-tabs",
                    &quality_labels,
                    quality_ix,
                    palette,
                    cx,
                    |this, ix, _, cx| {
                        let q = AudioQualityPref::ALL.get(ix).copied().unwrap_or_default();
                        this.config.audio_quality = q;
                        this.config.save();
                        cx.notify();
                    },
                )),
        )
        .child(
            h_flex()
                .pt_3()
                .border_t_1()
                .border_color(palette.subtle_border)
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .gap_2p5()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Audio Cache"),
                        )
                        .child(pill_badge(format!("{audio_cache_mb:.1} MB"), palette)),
                )
                .child(
                    compact_action_pill("clear-audio-cache", AppIcon::Trash, "Clear Audio", false, palette)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.audio.clear_cache();
                            this.toast(NotificationType::Success, "Audio cache cleared", window, cx);
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .pt_3()
                .border_t_1()
                .border_color(palette.subtle_border)
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .gap_2p5()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Artwork Cache"),
                        )
                        .child(pill_badge(format!("{img_cache_mb:.1} MB"), palette)),
                )
                .child(
                    compact_action_pill("clear-img-cache", AppIcon::Trash, "Clear Artwork", false, palette)
                        .on_click(cx.listener(|this, _, window, cx| {
                            ReqwestHttpClient::clear_img_cache();
                            this.toast(NotificationType::Success, "Artwork cache cleared", window, cx);
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .pt_3()
                .border_t_1()
                .border_color(palette.subtle_border)
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    h_flex()
                        .gap_2p5()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Downloads"),
                        )
                        .child(pill_badge(format!("{:.1} MB", app.downloads_mb()), palette)),
                )
                .child(
                    compact_action_pill("clear-downloads", AppIcon::Trash, "Clear Downloads", false, palette)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.clear_downloads(window, cx);
                        })),
                ),
        )
        .child(
            h_flex()
                .pt_3()
                .border_t_1()
                .border_color(palette.subtle_border)
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    v_flex()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text_primary)
                                .child("Audio Equalizer & Bass Boost"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(palette.text_muted)
                                .child(if app.config.eq_enabled {
                                    format!("Preset: {}", app.config.eq_preset)
                                } else {
                                    "Flat bypass".to_string()
                                }),
                        ),
                )
                .child(
                    compact_action_pill(
                        "settings-open-eq",
                        AppIcon::SlidersVertical,
                        "Open Equalizer",
                        app.config.eq_enabled,
                        palette,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.eq_modal_open = true;
                        cx.notify();
                    })),
                ),
        )
        .child(setting_switch(
            "set-auto-update",
            "Auto-Update",
            if crate::services::updater::is_release_build() {
                "Download updates automatically"
            } else {
                "Dev build — release checks off"
            },
            app.config.auto_update,
            palette,
            cx.listener(|this, next: &bool, window, cx| {
                this.set_auto_update(*next, window, cx);
            }),
        ))
        .when(crate::services::updater::is_release_build(), |this| {
            this.child(
                h_flex()
                    .pt_2p5()
                    .border_t_1()
                    .border_color(palette.subtle_border)
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(palette.text_muted)
                            .child(match &app.update_state {
                                crate::services::updater::DesktopUpdateState::Idle => {
                                    "You're up to date".to_string()
                                }
                                crate::services::updater::DesktopUpdateState::Checking => {
                                    "Checking for updates...".to_string()
                                }
                                crate::services::updater::DesktopUpdateState::Available(info) => {
                                    format!("Update available: v{}", info.version)
                                }
                                crate::services::updater::DesktopUpdateState::Downloading {
                                    info,
                                    percent,
                                    ..
                                } => format!("Downloading v{} ({percent}%)", info.version),
                                crate::services::updater::DesktopUpdateState::ReadyToInstall {
                                    info,
                                    ..
                                } => format!("Ready to install: v{}", info.version),
                                crate::services::updater::DesktopUpdateState::Error(msg) => {
                                    msg.clone()
                                }
                            }),
                    )
                    .child(match app.update_state.clone() {
                        crate::services::updater::DesktopUpdateState::Available(info) => {
                            compact_action_pill(
                                "upd-download",
                                AppIcon::ArrowDown,
                                "Download",
                                true,
                                palette,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.download_update(info.clone(), window, cx);
                            }))
                            .into_any_element()
                        }
                        crate::services::updater::DesktopUpdateState::ReadyToInstall { .. } => {
                            compact_action_pill(
                                "upd-install",
                                AppIcon::RefreshCw,
                                "Install",
                                true,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.install_ready_update(window, cx);
                            }))
                            .into_any_element()
                        }
                        crate::services::updater::DesktopUpdateState::Idle
                        | crate::services::updater::DesktopUpdateState::Error(_) => {
                            compact_action_pill(
                                "upd-check",
                                AppIcon::RefreshCw,
                                "Check",
                                false,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.check_updates_manual(window, cx);
                            }))
                            .into_any_element()
                        }
                        _ => div().into_any_element(),
                    }),
            )
        });

    let backup_card = glass_card(palette)
        .w_full()
        .p_5()
        .rounded(px(18.))
        .gap_3()
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_3()
                .justify_between()
                .items_center()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(240.))
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(16.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child("Backup & Restore"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(palette.text_muted)
                                .child("Save a cross-platform .json backup (Desktop & Android) with playlists, likes, history, taste & EQ settings."),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2p5()
                        .flex_wrap()
                        .child(
                            compact_action_pill(
                                "settings-export-backup",
                                AppIcon::Download,
                                "Save Backup",
                                true,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.export_backup_interactive(window, cx);
                            })),
                        )
                        .child(
                            compact_action_pill(
                                "settings-import-backup",
                                AppIcon::Upload,
                                "Import Backup",
                                false,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.import_backup_interactive(window, cx);
                            })),
                        ),
                ),
        );

    v_flex().w_full().items_center().child(
        v_flex()
            .w_full()
            .max_w(px(760.))
            .gap_6()
            .child(header)
            .child(library_sync_card)
            .child(backup_card)
            .child(prefs_card)
            .child(
                h_flex()
                    .w_full()
                    .pt_2()
                    .pb_4()
                    .justify_center()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.text_muted.opacity(0.72))
                            .child(format!(
                                "Resona · v{}",
                                crate::services::updater::current_version()
                            )),
                    ),
            ),
    )
}

fn setting_switch(
    id: &'static str,
    title: &'static str,
    subtitle: impl Into<SharedString>,
    checked: bool,
    palette: GlassPalette,
    on_click: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    h_flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_2p5()
        .border_t_1()
        .border_color(palette.subtle_border)
        .child(
            v_flex()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(palette.text_muted)
                        .child(subtitle.into()),
                ),
        )
        .child(Switch::new(id).checked(checked).on_click(on_click))
}
