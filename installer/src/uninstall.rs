#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod common;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use common::{
    APP_NAME, BrandAssets, SetupPalette, apply_setup_theme, remove_existing_installation,
    schedule_dir_cleanup, setup_titlebar,
};
use gpui_kit::{
    assets::IconName as AppIcon,
    base::{Spring, spring},
    component::{Icon, Sizable, TitleBar, h_flex, spinner::Spinner, v_flex},
    prelude::FluentBuilder as _,
    *,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum UninstallStage {
    Confirm,
    Removing,
    Complete,
}

#[derive(Clone)]
struct UninstallProgress {
    fraction: f32,
    status: String,
    done: bool,
    error: Option<String>,
}

struct UninstallApp {
    install_dir: PathBuf,
    remove_user_data: bool,
    stage: UninstallStage,
    progress: Arc<Mutex<UninstallProgress>>,
    cleanup_scheduled: Arc<AtomicBool>,
    _poll: Task<()>,
}

impl UninstallApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(common::default_install_dir);

        let progress = Arc::new(Mutex::new(UninstallProgress {
            fraction: 0.0,
            status: "Ready to uninstall".to_string(),
            done: false,
            error: None,
        }));

        let cleanup_scheduled = Arc::new(AtomicBool::new(false));

        let poll = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(45))
                    .await;
                let keep_going = this.update_in(cx, |app, _, cx| {
                    if app.stage == UninstallStage::Removing {
                        let snap = app.progress.lock().unwrap().clone();
                        if snap.done {
                            app.stage = UninstallStage::Complete;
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
            install_dir: exe_dir,
            remove_user_data: false,
            stage: UninstallStage::Confirm,
            progress,
            cleanup_scheduled,
            _poll: poll,
        }
    }

    fn begin_uninstall(&mut self, cx: &mut Context<Self>) {
        self.stage = UninstallStage::Removing;
        let install_dir = self.install_dir.clone();
        let wipe_data = self.remove_user_data;
        let progress = self.progress.clone();
        cx.notify();

        std::thread::spawn(move || {
            let res = run_uninstall_steps(&install_dir, wipe_data, &progress);
            let mut p = progress.lock().unwrap();
            p.fraction = 1.0;
            p.done = true;
            if let Err(err) = res {
                p.error = Some(err.to_string());
                p.status = "Uninstall encountered an issue".to_string();
            } else {
                p.status = "Resona has been completely removed".to_string();
            }
        });
    }

    fn finalize_and_quit(&self, cx: &mut App) {
        if self.stage == UninstallStage::Complete
            && !self.cleanup_scheduled.swap(true, Ordering::SeqCst)
        {
            schedule_dir_cleanup(&self.install_dir);
        }
        cx.quit();
    }
}

impl Drop for UninstallApp {
    fn drop(&mut self) {
        if self.stage == UninstallStage::Complete
            && !self.cleanup_scheduled.swap(true, Ordering::SeqCst)
        {
            schedule_dir_cleanup(&self.install_dir);
        }
    }
}

fn run_uninstall_steps(
    install_dir: &Path,
    wipe_data: bool,
    progress: &Arc<Mutex<UninstallProgress>>,
) -> anyhow::Result<()> {
    remove_existing_installation(install_dir, wipe_data, true, |fraction, status| {
        let mut p = progress.lock().unwrap();
        p.fraction = fraction;
        p.status = status.to_string();
    })
}

impl Render for UninstallApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = SetupPalette::default();
        let snap = self.progress.lock().unwrap().clone();
        let anim_prog = spring(
            "uninst-progress-spring",
            snap.fraction.clamp(0.0, 1.0),
            Spring::new(Duration::from_millis(240)).with_damping(0.9),
            window,
            cx,
        );

        let body: AnyElement = match self.stage {
            UninstallStage::Confirm => v_flex()
                .flex_1()
                .justify_between()
                .gap_4()
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(24.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text)
                                .child("Uninstall Resona"),
                        )
                        .child(
                            div()
                                .text_size(px(13.5))
                                .line_height(px(20.))
                                .text_color(palette.muted)
                                .child(format!(
                                    "This will remove {APP_NAME} and its shortcuts from your computer:"
                                )),
                        )
                        .child(
                            div()
                                .px_3p5()
                                .py_2p5()
                                .rounded(px(12.))
                                .bg(palette.card)
                                .border_1()
                                .border_color(palette.border)
                                .text_size(px(12.5))
                                .text_color(palette.text)
                                .child(self.install_dir.to_string_lossy().to_string()),
                        )
                        .child(
                            h_flex()
                                .id("wipe-user-data-toggle")
                                .mt_1()
                                .p_3()
                                .gap_3()
                                .items_center()
                                .rounded(px(12.))
                                .bg(palette.card)
                                .border_1()
                                .border_color(if self.remove_user_data {
                                    palette.danger.opacity(0.6)
                                } else {
                                    palette.border
                                })
                                .cursor_pointer()
                                .hover(|s| s.border_color(palette.accent.opacity(0.6)))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.remove_user_data = !this.remove_user_data;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .size(px(18.))
                                        .rounded(px(5.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .bg(if self.remove_user_data {
                                            palette.danger
                                        } else {
                                            palette.pill
                                        })
                                        .border_1()
                                        .border_color(if self.remove_user_data {
                                            palette.danger
                                        } else {
                                            palette.border
                                        })
                                        .when(self.remove_user_data, |d| {
                                            d.child(
                                                Icon::new(AppIcon::Check)
                                                    .xsmall()
                                                    .text_color(palette.text),
                                            )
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
                                                .child("Also remove saved settings, local library & music cache"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .text_color(palette.muted)
                                                .child("Leave unchecked if you plan to reinstall or upgrade later"),
                                        ),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2p5()
                        .child(
                            div()
                                .id("uninst-cancel")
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
                                .child("Keep App"),
                        )
                        .child(
                            div()
                                .id("uninst-go")
                                .px_5()
                                .py_2()
                                .rounded_full()
                                .bg(palette.danger)
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text)
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.9))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.begin_uninstall(cx);
                                }))
                                .child("Uninstall Resona"),
                        ),
                )
                .into_any_element(),

            UninstallStage::Removing => v_flex()
                .flex_1()
                .justify_center()
                .gap_5()
                .child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .child(Spinner::new().small().color(palette.accent))
                        .child(
                            div()
                                .text_size(px(20.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text)
                                .child("Uninstalling Resona..."),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .w_full()
                                .h(px(8.))
                                .rounded_full()
                                .bg(palette.pill)
                                .overflow_hidden()
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(anim_prog))
                                        .rounded_full()
                                        .bg(palette.accent),
                                ),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(palette.muted)
                                        .child(snap.status.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(palette.text)
                                        .child(format!("{}%", (anim_prog * 100.0).round() as u32)),
                                ),
                        ),
                )
                .into_any_element(),

            UninstallStage::Complete => v_flex()
                .flex_1()
                .justify_between()
                .gap_4()
                .child(
                    v_flex()
                        .gap_3()
                        .mt_2()
                        .child(
                            div()
                                .size(px(46.))
                                .rounded_full()
                                .bg(palette.success.opacity(0.18))
                                .border_1()
                                .border_color(palette.success.opacity(0.55))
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
                                .text_size(px(22.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text)
                                .child(if snap.error.is_some() {
                                    "Uninstall Completed with Warnings"
                                } else {
                                    "Resona Uninstalled"
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .line_height(px(19.))
                                .text_color(palette.muted)
                                .child(
                                    snap.error.clone().unwrap_or_else(|| {
                                        "Resona has been removed from your computer. Click Finish to close."
                                            .to_string()
                                    }),
                                ),
                        ),
                )
                .child(
                    h_flex().justify_end().child(
                        div()
                            .id("uninst-finish")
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
                                this.finalize_and_quit(cx);
                            }))
                            .child("Finish"),
                    ),
                )
                .into_any_element(),
        };

        v_flex()
            .size_full()
            .bg(palette.bg)
            .border_1()
            .border_color(palette.border)
            .rounded(px(14.))
            .overflow_hidden()
            .child(setup_titlebar("Resona Uninstaller", palette))
            .child(div().flex_1().px_6().pb_6().pt_2().flex().flex_col().child(body))
    }
}

fn run_deferred_dir_cleanup(target_dir: &Path) {
    // Wait briefly so `Uninstall Resona.exe` exits and releases its file lock.
    std::thread::sleep(Duration::from_millis(350));
    for _ in 0..20 {
        if !target_dir.exists() {
            break;
        }
        if fs::remove_dir_all(target_dir).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--cleanup")
        && let Some(dir_arg) = args.get(pos + 1)
    {
        run_deferred_dir_cleanup(Path::new(dir_arg));
        return;
    }

    if args.iter().any(|a| a == "--silent" || a == "/S") {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(common::default_install_dir);
        let progress = Arc::new(Mutex::new(UninstallProgress {
            fraction: 0.0,
            status: String::new(),
            done: false,
            error: None,
        }));
        let _ = run_uninstall_steps(&exe_dir, false, &progress);
        schedule_dir_cleanup(&exe_dir);
        return;
    }

    gpui_kit::application()
        .with_assets(BrandAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            apply_setup_theme(cx);

            let mut titlebar = TitleBar::title_bar_options();
            titlebar.title = Some("Resona Uninstaller".into());

            let options = WindowOptions {
                titlebar: Some(titlebar),
                window_background: WindowBackgroundAppearance::Blurred,
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(560.), px(390.)),
                    cx,
                ))),
                is_resizable: false,
                ..TitleBar::window_options()
            };

            let _ = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| UninstallApp::new(window, cx))
            })
            .expect("failed to open uninstaller window");

            cx.on_window_closed(|cx, _| cx.quit()).detach();
        });
}
