#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod common;

use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{
    APP_NAME, APP_VERSION, BrandAssets, ExistingInstall, InstallRelation, SetupPalette,
    apply_setup_theme, clean_app_files_for_install, classify_install_relation, create_shortcut,
    default_install_dir, desktop_shortcut_path, extract_payload, normalize_install_dir,
    refresh_windows_shell, register_uninstall_entry, remove_existing_installation, setup_titlebar,
    start_menu_dir, stop_running_processes, write_version_marker,
};
use gpui_kit::{
    assets::IconName as AppIcon,
    base::{Spring, spring},
    component::{Icon, Sizable, TitleBar, h_flex, spinner::Spinner, v_flex},
    prelude::FluentBuilder as _,
    *,
};

const PAYLOAD_PMPAK: &[u8] = include_bytes!("../payload.pmpak");

#[derive(Clone, Copy, PartialEq, Eq)]
enum SetupStage {
    Configure,
    Installing,
    Removing,
    Complete,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SameVersionAction {
    ReinstallFresh,
    RemovePrevious,
}

#[derive(Clone)]
struct InstallProgress {
    fraction: f32,
    written_bytes: u64,
    total_bytes: u64,
    status: String,
    done: bool,
    error: Option<String>,
}

struct SetupApp {
    install_dir: PathBuf,
    relation: InstallRelation,
    same_action: SameVersionAction,
    wipe_user_data: bool,
    create_desktop_shortcut: bool,
    create_start_menu: bool,
    launch_after_install: bool,
    stage: SetupStage,
    progress: Arc<Mutex<InstallProgress>>,
    _poll: Task<()>,
}

impl SetupApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let default_dir = default_install_dir();
        let relation = classify_install_relation(&default_dir, APP_VERSION);
        let install_dir = match &relation {
            InstallRelation::SameVersion(info)
            | InstallRelation::Upgrade(info)
            | InstallRelation::Downgrade(info) => info.install_dir.clone(),
            InstallRelation::Fresh => default_dir,
        };

        let progress = Arc::new(Mutex::new(InstallProgress {
            fraction: 0.0,
            written_bytes: 0,
            total_bytes: 0,
            status: "Preparing setup...".to_string(),
            done: false,
            error: None,
        }));

        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
                let keep_going = this.update_in(cx, |app, _, cx| {
                    if matches!(app.stage, SetupStage::Installing | SetupStage::Removing) {
                        let snap = app.progress.lock().unwrap().clone();
                        if snap.done {
                            app.stage = if app.stage == SetupStage::Removing {
                                SetupStage::Removed
                            } else {
                                SetupStage::Complete
                            };
                        }
                        cx.notify();
                    }
                });
                if keep_going.is_err() {
                    break;
                }
            }
        });

        Self {
            install_dir,
            relation,
            same_action: SameVersionAction::ReinstallFresh,
            wipe_user_data: false,
            create_desktop_shortcut: true,
            create_start_menu: true,
            launch_after_install: true,
            stage: SetupStage::Configure,
            progress,
            _poll: poll,
        }
    }

    fn existing_install(&self) -> Option<&ExistingInstall> {
        match &self.relation {
            InstallRelation::SameVersion(info)
            | InstallRelation::Upgrade(info)
            | InstallRelation::Downgrade(info) => Some(info),
            InstallRelation::Fresh => None,
        }
    }

    fn browse_install_dir(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose Resona Installation Folder".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(picked) = paths.into_iter().next()
            {
                let _ = this.update(cx, |app, cx| {
                    app.install_dir = normalize_install_dir(picked);
                    app.relation = classify_install_relation(&app.install_dir, APP_VERSION);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn start_install(&mut self, cx: &mut Context<Self>) {
        self.stage = SetupStage::Installing;
        {
            let mut p = self.progress.lock().unwrap();
            *p = InstallProgress {
                fraction: 0.02,
                written_bytes: 0,
                total_bytes: 0,
                status: "Preparing installation...".to_string(),
                done: false,
                error: None,
            };
        }
        let install_dir = self.install_dir.clone();
        let prev_dir = self.existing_install().map(|i| i.install_dir.clone());
        let desktop = self.create_desktop_shortcut;
        let start_menu = self.create_start_menu;
        let progress = self.progress.clone();
        cx.notify();

        std::thread::spawn(move || {
            let res = run_install_pipeline(
                &install_dir,
                prev_dir.as_deref(),
                desktop,
                start_menu,
                &progress,
            );
            let mut p = progress.lock().unwrap();
            p.fraction = 1.0;
            p.done = true;
            if let Err(err) = res {
                p.error = Some(err.to_string());
                p.status = "Installation failed".to_string();
            } else {
                p.status = "Installation complete".to_string();
            }
        });
    }

    fn start_remove_previous(&mut self, cx: &mut Context<Self>) {
        let target_dir = self
            .existing_install()
            .map(|i| i.install_dir.clone())
            .unwrap_or_else(|| self.install_dir.clone());
        let wipe_data = self.wipe_user_data;
        self.stage = SetupStage::Removing;
        {
            let mut p = self.progress.lock().unwrap();
            *p = InstallProgress {
                fraction: 0.05,
                written_bytes: 0,
                total_bytes: 0,
                status: "Preparing removal...".to_string(),
                done: false,
                error: None,
            };
        }
        let progress = self.progress.clone();
        cx.notify();

        std::thread::spawn(move || {
            let res = remove_existing_installation(
                &target_dir,
                wipe_data,
                false,
                |fraction, status| {
                    let mut p = progress.lock().unwrap();
                    p.fraction = fraction;
                    p.status = status.to_string();
                },
            );
            let mut p = progress.lock().unwrap();
            p.fraction = 1.0;
            p.done = true;
            if let Err(err) = res {
                p.error = Some(err.to_string());
                p.status = "Removal encountered an issue".to_string();
            } else {
                p.status = "Previous installation removed".to_string();
            }
        });
    }

    fn reset_to_fresh_install(&mut self, cx: &mut Context<Self>) {
        self.relation = classify_install_relation(&self.install_dir, APP_VERSION);
        self.same_action = SameVersionAction::ReinstallFresh;
        self.wipe_user_data = false;
        self.stage = SetupStage::Configure;
        cx.notify();
    }

    fn launch_and_exit(&self, cx: &mut App) {
        let exe = self.install_dir.join("resona.exe");
        if exe.exists() {
            let _ = Command::new(&exe)
                .current_dir(&self.install_dir)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
        cx.quit();
    }
}

fn run_install_pipeline(
    install_dir: &Path,
    previous_dir: Option<&Path>,
    desktop: bool,
    start_menu: bool,
    progress: &Arc<Mutex<InstallProgress>>,
) -> anyhow::Result<()> {
    {
        let mut p = progress.lock().unwrap();
        p.fraction = 0.04;
        p.status = "Checking for running Resona instances...".to_string();
    }
    stop_running_processes();

    if let Some(prev) = previous_dir {
        {
            let mut p = progress.lock().unwrap();
            p.fraction = 0.06;
            p.status = "Cleaning previous application files...".to_string();
        }
        clean_app_files_for_install(prev, prev == install_dir);
        if prev != install_dir {
            let _ = std::fs::remove_dir(prev);
        }
    }
    clean_app_files_for_install(install_dir, true);

    let total_bytes = extract_payload(PAYLOAD_PMPAK, install_dir, |written, total, rel| {
        let ratio = if total > 0 {
            written as f32 / total as f32
        } else {
            0.0
        };
        let mut p = progress.lock().unwrap();
        p.fraction = 0.08 + ratio * 0.78;
        p.written_bytes = written;
        p.total_bytes = total;
        p.status = if rel.starts_with("python/") {
            "Installing bundled audio & catalog runtime...".to_string()
        } else {
            format!("Extracting {rel}...")
        };
    })?;

    write_version_marker(install_dir)?;

    {
        let mut p = progress.lock().unwrap();
        p.fraction = 0.90;
        p.status = "Creating Desktop & Start Menu shortcuts...".to_string();
    }

    let app_exe = install_dir.join("resona.exe");
    let icon_path = install_dir.join("assets").join("resona.ico");
    let uninst_exe = install_dir.join(common::UNINSTALL_EXE_NAME);

    if desktop && let Some(lnk) = desktop_shortcut_path() {
        create_shortcut(
            &lnk,
            &app_exe,
            install_dir,
            &icon_path,
            "Resona Music Player",
        )?;
    }

    if start_menu && let Some(sm_dir) = start_menu_dir() {
        create_shortcut(
            &sm_dir.join(format!("{APP_NAME}.lnk")),
            &app_exe,
            install_dir,
            &icon_path,
            "Resona Music Player",
        )?;
        create_shortcut(
            &sm_dir.join("Uninstall Resona.lnk"),
            &uninst_exe,
            install_dir,
            &icon_path,
            "Uninstall Resona",
        )?;
    }

    refresh_windows_shell();

    {
        let mut p = progress.lock().unwrap();
        p.fraction = 0.96;
        p.status = "Registering with Windows Installed Apps...".to_string();
    }
    register_uninstall_entry(install_dir, total_bytes)?;

    Ok(())
}

fn option_row(
    id: &'static str,
    label: &'static str,
    hint: &'static str,
    checked: bool,
    palette: SetupPalette,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .px_3p5()
        .py_2p5()
        .gap_3()
        .items_center()
        .rounded(px(12.))
        .bg(palette.card)
        .border_1()
        .border_color(if checked {
            palette.accent.opacity(0.45)
        } else {
            palette.border
        })
        .cursor_pointer()
        .hover(|s| s.border_color(palette.accent.opacity(0.75)))
        .child(
            div()
                .size(px(18.))
                .flex_shrink_0()
                .rounded(px(5.))
                .flex()
                .items_center()
                .justify_center()
                .bg(if checked { palette.accent } else { palette.pill })
                .border_1()
                .border_color(if checked {
                    palette.accent
                } else {
                    palette.border
                })
                .when(checked, |d| {
                    d.child(Icon::new(AppIcon::Check).xsmall().text_color(palette.text))
                }),
        )
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.text)
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(palette.muted)
                        .child(hint),
                ),
        )
}

fn radio_choice_row(
    id: &'static str,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    selected: bool,
    danger_tone: bool,
    palette: SetupPalette,
) -> Stateful<Div> {
    let active_color = if danger_tone {
        palette.danger
    } else {
        palette.accent
    };
    h_flex()
        .id(id)
        .w_full()
        .px_3p5()
        .py_2p5()
        .gap_3()
        .items_center()
        .rounded(px(12.))
        .bg(palette.card)
        .border_1()
        .border_color(if selected {
            active_color.opacity(0.6)
        } else {
            palette.border
        })
        .cursor_pointer()
        .hover(move |s| s.border_color(active_color.opacity(0.85)))
        .child(
            div()
                .size(px(18.))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(palette.pill)
                .border_1()
                .border_color(if selected {
                    active_color
                } else {
                    palette.border
                })
                .when(selected, |d| {
                    d.child(div().size(px(8.)).rounded_full().bg(active_color))
                }),
        )
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.text)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(palette.muted)
                        .child(hint.into()),
                ),
        )
}

fn version_pill(label: impl Into<SharedString>, tone: Hsla) -> impl IntoElement {
    div()
        .px_2p5()
        .py_1()
        .rounded_full()
        .bg(tone.opacity(0.14))
        .border_1()
        .border_color(tone.opacity(0.45))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(tone)
        .child(label.into())
}

impl Render for SetupApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = SetupPalette::default();
        let snap = self.progress.lock().unwrap().clone();
        let anim_prog = spring(
            "setup-progress-spring",
            snap.fraction.clamp(0.0, 1.0),
            Spring::new(Duration::from_millis(220)).with_damping(0.9),
            window,
            cx,
        );

        let body: AnyElement = match self.stage {
            SetupStage::Configure => {
                let (heading, subtitle, badge_el) = match &self.relation {
                    InstallRelation::Fresh => (
                        "Install Resona".to_string(),
                        "Minimal desktop music player with local library sync, instant playback, and clean uninstall.".to_string(),
                        None,
                    ),
                    InstallRelation::SameVersion(info) => (
                        format!("Resona v{} is Already Installed", info.version),
                        "This exact version is already present on your computer. Choose to install fresh or remove the previous installation.".to_string(),
                        Some(version_pill(
                            format!("Installed: v{}", info.version),
                            palette.accent,
                        )),
                    ),
                    InstallRelation::Upgrade(info) => (
                        format!("Update Resona to v{APP_VERSION}"),
                        "A newer version is ready. Your saved library, liked songs, and settings will be preserved.".to_string(),
                        Some(version_pill(
                            format!("v{}  ->  v{APP_VERSION}", info.version),
                            palette.accent,
                        )),
                    ),
                    InstallRelation::Downgrade(info) => (
                        "Downgrade Resona".to_string(),
                        format!(
                            "A newer version (v{}) is already installed. Continuing will replace it with older release v{APP_VERSION}.",
                            info.version
                        ),
                        Some(version_pill(
                            format!("v{}  ->  v{APP_VERSION}", info.version),
                            palette.warning,
                        )),
                    ),
                };

                let is_same_version = matches!(self.relation, InstallRelation::SameVersion(_));
                let is_downgrade = matches!(self.relation, InstallRelation::Downgrade(_));

                let middle_content: AnyElement = if is_same_version {
                    v_flex()
                        .gap_2p5()
                        .child(
                            div()
                                .w_full()
                                .px_3p5()
                                .py_2p5()
                                .rounded(px(12.))
                                .bg(palette.card)
                                .border_1()
                                .border_color(palette.border)
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.muted)
                                                .child("CURRENT LOCATION"),
                                        )
                                        .child(
                                            div()
                                                .truncate()
                                                .text_size(px(12.5))
                                                .text_color(palette.text)
                                                .child(self.install_dir.to_string_lossy().to_string()),
                                        ),
                                ),
                        )
                        .child(
                            radio_choice_row(
                                "same-act-reinstall",
                                format!("Install Fresh (v{APP_VERSION})"),
                                "Removes old application files and writes a clean copy while keeping saved settings & library",
                                self.same_action == SameVersionAction::ReinstallFresh,
                                false,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.same_action = SameVersionAction::ReinstallFresh;
                                cx.notify();
                            })),
                        )
                        .child(
                            radio_choice_row(
                                "same-act-remove",
                                "Remove Previous Installation",
                                "Uninstalls the current Resona installation and removes Desktop & Start Menu shortcuts",
                                self.same_action == SameVersionAction::RemovePrevious,
                                true,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.same_action = SameVersionAction::RemovePrevious;
                                cx.notify();
                            })),
                        )
                        .child(if self.same_action == SameVersionAction::ReinstallFresh {
                            option_row(
                                "opt-launch-same",
                                "Launch Resona after install",
                                "Open Resona right after fresh setup completes",
                                self.launch_after_install,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.launch_after_install = !this.launch_after_install;
                                cx.notify();
                            }))
                        } else {
                            option_row(
                                "opt-wipe-same",
                                "Also remove saved settings, local library & cache",
                                "Leave unchecked if you want to keep your liked songs and history",
                                self.wipe_user_data,
                                palette,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.wipe_user_data = !this.wipe_user_data;
                                cx.notify();
                            }))
                        })
                        .into_any_element()
                } else {
                    v_flex()
                        .gap_2p5()
                        .when(is_downgrade, |this| {
                            this.child(
                                h_flex()
                                    .w_full()
                                    .px_3p5()
                                    .py_2p5()
                                    .gap_2p5()
                                    .items_center()
                                    .rounded(px(12.))
                                    .bg(palette.warning.opacity(0.11))
                                    .border_1()
                                    .border_color(palette.warning.opacity(0.4))
                                    .child(
                                        Icon::new(AppIcon::TriangleAlert)
                                            .small()
                                            .text_color(palette.warning),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_size(px(11.5))
                                            .line_height(px(16.))
                                            .text_color(palette.text)
                                            .child("Downgrading replaces newer app files with this older version while keeping your saved library & settings."),
                                    ),
                            )
                        })
                        .child(
                            v_flex()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(palette.muted)
                                        .child("INSTALL DESTINATION"),
                                )
                                .child(
                                    h_flex()
                                        .w_full()
                                        .p_2()
                                        .pl_3p5()
                                        .gap_2()
                                        .items_center()
                                        .rounded(px(12.))
                                        .bg(palette.card)
                                        .border_1()
                                        .border_color(palette.border)
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(px(12.5))
                                                .text_color(palette.text)
                                                .child(self.install_dir.to_string_lossy().to_string()),
                                        )
                                        .child(
                                            div()
                                                .id("setup-browse-btn")
                                                .px_3()
                                                .py_1p5()
                                                .rounded(px(8.))
                                                .bg(palette.pill)
                                                .border_1()
                                                .border_color(palette.border)
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.text)
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(palette.accent.opacity(0.7)))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.browse_install_dir(cx);
                                                }))
                                                .child("Browse..."),
                                        ),
                                ),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .child(
                                    option_row(
                                        "opt-desktop",
                                        "Desktop shortcut",
                                        "Quick launch icon on your Windows Desktop",
                                        self.create_desktop_shortcut,
                                        palette,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.create_desktop_shortcut =
                                            !this.create_desktop_shortcut;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    option_row(
                                        "opt-start",
                                        "Start Menu & Installed Apps",
                                        "Register cleanly in Start Menu and Windows Settings",
                                        self.create_start_menu,
                                        palette,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.create_start_menu = !this.create_start_menu;
                                        cx.notify();
                                    })),
                                )
                                .child(
                                    option_row(
                                        "opt-launch",
                                        "Launch Resona after install",
                                        "Open Resona right after setup finishes",
                                        self.launch_after_install,
                                        palette,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.launch_after_install = !this.launch_after_install;
                                        cx.notify();
                                    })),
                                ),
                        )
                        .into_any_element()
                };

                let (cta_label, cta_bg, cta_fg, is_remove_cta) = match &self.relation {
                    InstallRelation::Fresh => ("Install".to_string(), palette.accent, palette.accent_fg, false),
                    InstallRelation::SameVersion(_) => match self.same_action {
                        SameVersionAction::ReinstallFresh => {
                            ("Install Fresh".to_string(), palette.accent, palette.accent_fg, false)
                        }
                        SameVersionAction::RemovePrevious => {
                            ("Remove Resona".to_string(), palette.danger, palette.text, true)
                        }
                    },
                    InstallRelation::Upgrade(_) => (
                        format!("Update to v{APP_VERSION}"),
                        palette.accent,
                        palette.accent_fg,
                        false,
                    ),
                    InstallRelation::Downgrade(_) => (
                        format!("Downgrade to v{APP_VERSION}"),
                        palette.warning,
                        palette.accent_fg,
                        false,
                    ),
                };

                v_flex()
                    .flex_1()
                    .justify_between()
                    .gap_4()
                    .child(
                        v_flex()
                            .gap_3()
                            .child(
                                v_flex()
                                    .gap_1p5()
                                    .child(
                                        h_flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(22.))
                                                    .font_weight(FontWeight::EXTRA_BOLD)
                                                    .text_color(palette.text)
                                                    .child(heading),
                                            )
                                            .when_some(badge_el, |d, pill| d.child(pill)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .line_height(px(18.))
                                            .text_color(palette.muted)
                                            .child(subtitle),
                                    ),
                            )
                            .child(middle_content),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .justify_end()
                            .gap_2p5()
                            .child(
                                div()
                                    .id("setup-cancel-btn")
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(palette.pill)
                                    .border_1()
                                    .border_color(palette.border)
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.text)
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.85))
                                    .on_click(|_, _, cx| cx.quit())
                                    .child("Cancel"),
                            )
                            .child(
                                div()
                                    .id("setup-install-btn")
                                    .px_5()
                                    .py_2()
                                    .rounded_full()
                                    .bg(cta_bg)
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(cta_fg)
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.92))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if is_remove_cta {
                                            this.start_remove_previous(cx);
                                        } else {
                                            this.start_install(cx);
                                        }
                                    }))
                                    .child(cta_label),
                            ),
                    )
                    .into_any_element()
            }

            SetupStage::Installing | SetupStage::Removing => {
                let progress_title = if self.stage == SetupStage::Removing {
                    "Removing Previous Installation...".to_string()
                } else {
                    match &self.relation {
                        InstallRelation::Fresh => "Installing Resona...".to_string(),
                        InstallRelation::SameVersion(_) => "Reinstalling Resona Fresh...".to_string(),
                        InstallRelation::Upgrade(_) => format!("Updating Resona to v{APP_VERSION}..."),
                        InstallRelation::Downgrade(_) => format!("Downgrading Resona to v{APP_VERSION}..."),
                    }
                };
                let bar_color = if self.stage == SetupStage::Removing {
                    palette.danger
                } else {
                    palette.accent
                };

                v_flex()
                    .flex_1()
                    .justify_center()
                    .gap_6()
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .items_center()
                                    .gap_3()
                                    .child(Spinner::new().small().color(bar_color))
                                    .child(
                                        div()
                                            .text_size(px(22.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .child(progress_title),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(palette.muted)
                                    .child(format!(
                                        "{} {}",
                                        if self.stage == SetupStage::Removing {
                                            "Cleaning"
                                        } else {
                                            "Destination:"
                                        },
                                        self.install_dir.to_string_lossy()
                                    )),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_2p5()
                            .p_4()
                            .rounded(px(16.))
                            .bg(palette.card)
                            .border_1()
                            .border_color(palette.border)
                            .child(
                                div()
                                    .w_full()
                                    .h(px(10.))
                                    .rounded_full()
                                    .bg(palette.pill)
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(anim_prog))
                                            .rounded_full()
                                            .bg(bar_color),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(12.5))
                                            .text_color(palette.muted)
                                            .child(snap.status.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .child(if snap.total_bytes > 0 {
                                                format!(
                                                    "{:.1} / {:.1} MB ({}%)",
                                                    snap.written_bytes as f64 / (1024.0 * 1024.0),
                                                    snap.total_bytes as f64 / (1024.0 * 1024.0),
                                                    (anim_prog * 100.0).round() as u32
                                                )
                                            } else {
                                                format!("{}%", (anim_prog * 100.0).round() as u32)
                                            }),
                                    ),
                            ),
                    )
                    .into_any_element()
            }

            SetupStage::Removed => v_flex()
                .flex_1()
                .justify_between()
                .gap_4()
                .child(
                    v_flex()
                        .gap_3()
                        .mt_3()
                        .child(
                            div()
                                .size(px(52.))
                                .rounded_full()
                                .bg(if snap.error.is_some() {
                                    palette.danger.opacity(0.18)
                                } else {
                                    palette.success.opacity(0.18)
                                })
                                .border_1()
                                .border_color(if snap.error.is_some() {
                                    palette.danger.opacity(0.55)
                                } else {
                                    palette.success.opacity(0.55)
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(if snap.error.is_some() {
                                        AppIcon::TriangleAlert
                                    } else {
                                        AppIcon::Check
                                    })
                                    .large()
                                    .text_color(if snap.error.is_some() {
                                        palette.danger
                                    } else {
                                        palette.success
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(24.))
                                .font_weight(FontWeight::EXTRA_BOLD)
                                .text_color(palette.text)
                                .child(if snap.error.is_some() {
                                    "Removal Encountered an Issue"
                                } else {
                                    "Previous Installation Removed"
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .line_height(px(20.))
                                .text_color(palette.muted)
                                .child(snap.error.clone().unwrap_or_else(|| {
                                    "The previous Resona installation has been removed. You can install a fresh copy now or click Finish to close."
                                        .to_string()
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2p5()
                        .child(
                            div()
                                .id("setup-removed-finish")
                                .px_4()
                                .py_2()
                                .rounded_full()
                                .bg(palette.pill)
                                .border_1()
                                .border_color(palette.border)
                                .text_size(px(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.text)
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.85))
                                .on_click(|_, _, cx| cx.quit())
                                .child("Finish"),
                        )
                        .child(
                            div()
                                .id("setup-removed-install-fresh")
                                .px_5()
                                .py_2()
                                .rounded_full()
                                .bg(palette.accent)
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.accent_fg)
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.92))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.reset_to_fresh_install(cx);
                                }))
                                .child(format!("Install v{APP_VERSION}")),
                        ),
                )
                .into_any_element(),

            SetupStage::Complete => {
                let done_heading = if snap.error.is_some() {
                    "Installation Could Not Complete".to_string()
                } else {
                    match &self.relation {
                        InstallRelation::Upgrade(_) => format!("Resona Updated to v{APP_VERSION}"),
                        InstallRelation::Downgrade(_) => format!("Resona v{APP_VERSION} Installed"),
                        _ => "Resona is Ready".to_string(),
                    }
                };
                v_flex()
                    .flex_1()
                    .justify_between()
                    .gap_4()
                    .child(
                        v_flex()
                            .gap_3()
                            .mt_3()
                            .child(
                                div()
                                    .size(px(52.))
                                    .rounded_full()
                                    .bg(if snap.error.is_some() {
                                        palette.danger.opacity(0.18)
                                    } else {
                                        palette.success.opacity(0.18)
                                    })
                                    .border_1()
                                    .border_color(if snap.error.is_some() {
                                        palette.danger.opacity(0.55)
                                    } else {
                                        palette.success.opacity(0.55)
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Icon::new(if snap.error.is_some() {
                                            AppIcon::TriangleAlert
                                        } else {
                                            AppIcon::Check
                                        })
                                        .large()
                                        .text_color(if snap.error.is_some() {
                                            palette.danger
                                        } else {
                                            palette.success
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(24.))
                                    .font_weight(FontWeight::EXTRA_BOLD)
                                    .text_color(palette.text)
                                    .child(done_heading),
                            )
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .line_height(px(20.))
                                    .text_color(palette.muted)
                                    .child(snap.error.clone().unwrap_or_else(|| {
                                        format!(
                                            "Installed cleanly to {}. You can uninstall anytime from Start Menu or Windows Settings → Apps → Installed apps.",
                                            self.install_dir.to_string_lossy()
                                        )
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_end()
                            .gap_2p5()
                            .child(
                                div()
                                    .id("setup-close-done")
                                    .px_4()
                                    .py_2()
                                    .rounded_full()
                                    .bg(palette.pill)
                                    .border_1()
                                    .border_color(palette.border)
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.text)
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.85))
                                    .on_click(|_, _, cx| cx.quit())
                                    .child("Close"),
                            )
                            .when(snap.error.is_none(), |this| {
                                this.child(
                                    div()
                                        .id("setup-launch-done")
                                        .px_5()
                                        .py_2()
                                        .rounded_full()
                                        .bg(palette.text)
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(hsla(228. / 360., 0.30, 0.06, 1.0))
                                        .cursor_pointer()
                                        .hover(|s| s.opacity(0.9))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if this.launch_after_install {
                                                this.launch_and_exit(cx);
                                            } else {
                                                cx.quit();
                                            }
                                        }))
                                        .child(if self.launch_after_install {
                                            "Launch Resona"
                                        } else {
                                            "Finish"
                                        }),
                                )
                            }),
                    )
                    .into_any_element()
            }
        };

        v_flex()
            .size_full()
            .bg(palette.bg)
            .border_1()
            .border_color(palette.border)
            .rounded(px(14.))
            .overflow_hidden()
            .child(setup_titlebar("Resona Setup", palette))
            .child(div().flex_1().px_7().pb_6().pt_2().flex().flex_col().child(body))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(BrandAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            apply_setup_theme(cx);

            let mut titlebar = TitleBar::title_bar_options();
            titlebar.title = Some("Resona Setup".into());

            let options = WindowOptions {
                titlebar: Some(titlebar),
                window_background: WindowBackgroundAppearance::Blurred,
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(620.), px(560.)),
                    cx,
                ))),
                is_resizable: false,
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| SetupApp::new(window, cx))
            })
            .expect("failed to open Resona Setup window");

            cx.on_window_closed(|cx, _| cx.quit()).detach();
        });
}
