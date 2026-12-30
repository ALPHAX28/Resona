#![allow(dead_code)]

use std::{
    borrow::Cow,
    fs,
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use anyhow::{Context as _, Result, anyhow};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use gpui_kit::{
    assets::IconName as AppIcon,
    component::{Icon, Sizable, Theme, ThemeMode, h_flex},
    *,
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

pub const APP_NAME: &str = "Resona";
pub const APP_VERSION: &str = match option_env!("RESONA_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
pub const APP_PUBLISHER: &str = "Resona";
pub const UNINSTALL_REG_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Resona";
pub const UNINSTALL_EXE_NAME: &str = "Uninstall Resona.exe";

const PMPAK_MAGIC: &[u8; 8] = b"PMPAK001";

pub struct BrandAssets;

impl AssetSource for BrandAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "brand/logo.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../../assets/logo.png"))));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

pub fn apply_setup_theme(cx: &mut App) {
    Theme::change(ThemeMode::Dark, None, cx);
    let accent = hsla(158. / 360., 0.84, 0.50, 1.0);
    Theme::update(cx, |t| {
        t.colors.primary = accent;
        t.colors.primary_hover = hsla(158. / 360., 0.86, 0.56, 1.0);
        t.colors.primary_active = hsla(158. / 360., 0.82, 0.44, 1.0);
        t.colors.progress_bar = accent;
        t.colors.ring = accent.opacity(0.6);
    });
}

#[derive(Clone, Copy)]
pub struct SetupPalette {
    pub bg: Hsla,
    pub card: Hsla,
    pub pill: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub accent_fg: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
}

impl Default for SetupPalette {
    fn default() -> Self {
        Self {
            bg: hsla(220. / 360., 0.36, 0.055, 0.94),
            card: hsla(220. / 360., 0.28, 0.11, 0.72),
            pill: hsla(0., 0., 1., 0.07),
            border: hsla(0., 0., 1., 0.12),
            text: hsla(0., 0., 0.98, 1.0),
            muted: hsla(220. / 360., 0.14, 0.68, 1.0),
            accent: hsla(158. / 360., 0.84, 0.50, 1.0),
            accent_fg: hsla(220. / 360., 0.42, 0.08, 1.0),
            success: hsla(152. / 360., 0.72, 0.48, 1.0),
            warning: hsla(36. / 360., 0.90, 0.56, 1.0),
            danger: hsla(4. / 360., 0.78, 0.56, 1.0),
        }
    }
}

pub fn setup_titlebar(title: &str, palette: SetupPalette) -> impl IntoElement {
    h_flex()
        .flex_shrink_0()
        .w_full()
        .h(px(52.))
        .px_5()
        .items_center()
        .occlude()
        .child(
            h_flex()
                .items_center()
                .gap_2p5()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    img("brand/logo.png")
                        .size(px(28.))
                        .rounded(px(8.))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.text)
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(palette.pill)
                        .border_1()
                        .border_color(palette.border)
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.muted)
                        .child(format!("v{APP_VERSION}")),
                ),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        .child(
            h_flex()
                .gap_1()
                .child(
                    div()
                        .id("setup-min-btn")
                        .size(px(32.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .window_control_area(WindowControlArea::Min)
                        .hover(|s| s.bg(palette.pill))
                        .on_click(|_, window, cx| {
                            cx.stop_propagation();
                            window.minimize_window();
                        })
                        .child(
                            Icon::new(AppIcon::WindowMinimize)
                                .small()
                                .text_color(palette.text),
                        ),
                )
                .child(
                    div()
                        .id("setup-close-btn")
                        .size(px(32.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .window_control_area(WindowControlArea::Close)
                        .hover(|s| s.bg(hsla(4. / 360., 0.76, 0.48, 0.88)))
                        .on_click(|_, window, cx| {
                            cx.stop_propagation();
                            window.remove_window();
                        })
                        .child(
                            Icon::new(AppIcon::WindowClose)
                                .small()
                                .text_color(palette.text),
                        ),
                ),
        )
}

pub fn default_install_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"))
        .join(APP_NAME)
}

pub fn normalize_install_dir(picked: PathBuf) -> PathBuf {
    let matches_name = picked
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case(APP_NAME));
    if matches_name {
        picked
    } else {
        picked.join(APP_NAME)
    }
}

pub fn desktop_shortcut_path() -> Option<PathBuf> {
    dirs::desktop_dir().map(|d| d.join(format!("{APP_NAME}.lnk")))
}

pub fn all_desktop_shortcut_candidates() -> Vec<PathBuf> {
    let mut dirs_to_check = Vec::new();
    if let Some(d) = dirs::desktop_dir() {
        dirs_to_check.push(d);
    }
    if let Some(h) = dirs::home_dir() {
        dirs_to_check.push(h.join("Desktop"));
        dirs_to_check.push(h.join("OneDrive").join("Desktop"));
    }
    dirs_to_check.push(PathBuf::from(r"C:\Users\Public\Desktop"));
    let mut out = Vec::new();
    for dir in dirs_to_check {
        let p = dir.join(format!("{APP_NAME}.lnk"));
        if !out.contains(&p) {
            out.push(p);
        }
        let legacy = dir.join(legacy_shortcut_name());
        if !out.contains(&legacy) {
            out.push(legacy);
        }
    }
    out
}

fn legacy_shortcut_name() -> String {
    ["Pulse", "Music.lnk"].concat()
}

#[cfg(target_os = "windows")]
pub fn refresh_windows_shell() {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(w_event_id: i32, u_flags: u32, dw_item1: *const u8, dw_item2: *const u8);
    }
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0x0000;
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn refresh_windows_shell() {}

pub fn start_menu_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| {
        d.join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join(APP_NAME)
    })
}

pub fn pack_directory(src_dir: &Path, out_file: &Path) -> Result<(usize, u64, u64)> {
    let mut files = Vec::new();
    collect_files(src_dir, src_dir, &mut files)?;

    let mut total_raw = 0u64;
    for (_, path) in &files {
        total_raw += fs::metadata(path)?.len();
    }

    if let Some(parent) = out_file.parent() {
        fs::create_dir_all(parent)?;
    }

    let f = fs::File::create(out_file)?;
    let mut gz = GzEncoder::new(BufWriter::new(f), Compression::new(6));
    gz.write_all(PMPAK_MAGIC)?;
    gz.write_all(&(files.len() as u32).to_le_bytes())?;
    gz.write_all(&total_raw.to_le_bytes())?;

    for (rel, full) in &files {
        let data = fs::read(full).with_context(|| format!("reading {}", full.display()))?;
        let rel_bytes = rel.as_bytes();
        gz.write_all(&(rel_bytes.len() as u32).to_le_bytes())?;
        gz.write_all(rel_bytes)?;
        gz.write_all(&(data.len() as u64).to_le_bytes())?;
        gz.write_all(&data)?;
    }

    let inner = gz.finish()?;
    inner.into_inner()?.sync_all()?;
    let packed_size = fs::metadata(out_file)?.len();
    Ok((files.len(), total_raw, packed_size))
}

fn collect_files(root: &Path, cur: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(cur)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let p = entry.path();
        if p.is_dir() {
            collect_files(root, &p, out)?;
        } else if p.is_file() {
            let rel = p
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
    Ok(())
}

pub fn extract_payload(
    payload_bytes: &[u8],
    dest_dir: &Path,
    mut on_progress: impl FnMut(u64, u64, &str),
) -> Result<u64> {
    let mut gz = GzDecoder::new(BufReader::new(payload_bytes));
    let mut magic = [0u8; 8];
    gz.read_exact(&mut magic)?;
    if &magic != PMPAK_MAGIC {
        return Err(anyhow!("Corrupted installer payload header"));
    }

    let file_count = read_u32(&mut gz)?;
    let total_bytes = read_u64(&mut gz)?;
    let mut written_total = 0u64;

    fs::create_dir_all(dest_dir)?;

    let mut copy_buf = vec![0u8; 64 * 1024];
    for _ in 0..file_count {
        let path_len = read_u32(&mut gz)? as usize;
        let mut rel_buf = vec![0u8; path_len];
        gz.read_exact(&mut rel_buf)?;
        let rel = String::from_utf8(rel_buf)?;
        let file_len = read_u64(&mut gz)?;

        // Guard against any path traversal
        let mut target = dest_dir.to_path_buf();
        for comp in rel.split('/') {
            if comp.is_empty() || comp == "." || comp == ".." {
                return Err(anyhow!("Invalid relative path in archive: {rel}"));
            }
            target.push(comp);
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut out_f = BufWriter::new(fs::File::create(&target)?);
        let mut remaining = file_len;
        while remaining > 0 {
            let chunk = remaining.min(copy_buf.len() as u64) as usize;
            gz.read_exact(&mut copy_buf[..chunk])?;
            out_f.write_all(&copy_buf[..chunk])?;
            remaining -= chunk as u64;
            written_total += chunk as u64;
        }
        out_f.flush()?;
        on_progress(written_total, total_bytes, &rel);
    }

    Ok(total_bytes)
}

fn read_u32(r: &mut impl Read) -> Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn read_u64(r: &mut impl Read) -> Result<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

#[cfg(target_os = "windows")]
pub fn stop_running_processes() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "resona.exe", "/T"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    std::thread::sleep(std::time::Duration::from_millis(350));
}

#[cfg(not(target_os = "windows"))]
pub fn stop_running_processes() {}

#[cfg(target_os = "windows")]
pub fn create_shortcut(
    lnk_path: &Path,
    target_path: &Path,
    working_dir: &Path,
    icon_path: &Path,
    description: &str,
) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let script = r#"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($env:PM_LNK)
$s.TargetPath = $env:PM_TARGET
$s.WorkingDirectory = $env:PM_WORKDIR
$s.IconLocation = $env:PM_ICON
$s.Description = $env:PM_DESC
$s.Save()
"#;

    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .env("PM_LNK", lnk_path)
        .env("PM_TARGET", target_path)
        .env("PM_WORKDIR", working_dir)
        .env("PM_ICON", icon_path)
        .env("PM_DESC", description)
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("failed to invoke PowerShell to create shortcut")?;

    if !status.success() {
        return Err(anyhow!("shortcut creation failed with {status}"));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn create_shortcut(
    _lnk_path: &Path,
    _target_path: &Path,
    _working_dir: &Path,
    _icon_path: &Path,
    _description: &str,
) -> Result<()> {
    Ok(())
}

pub fn register_uninstall_entry(install_dir: &Path, total_bytes: u64) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey(UNINSTALL_REG_KEY)?;
    let uninstall_exe = install_dir.join(UNINSTALL_EXE_NAME);
    let icon_path = install_dir.join("assets").join("resona.ico");

    key.set_value("DisplayName", &APP_NAME)?;
    key.set_value("DisplayVersion", &APP_VERSION)?;
    key.set_value("Publisher", &APP_PUBLISHER)?;
    key.set_value("InstallLocation", &install_dir.to_string_lossy().as_ref())?;
    key.set_value("DisplayIcon", &icon_path.to_string_lossy().as_ref())?;
    key.set_value(
        "UninstallString",
        &format!("\"{}\"", uninstall_exe.to_string_lossy()),
    )?;
    key.set_value(
        "QuietUninstallString",
        &format!("\"{}\" --silent", uninstall_exe.to_string_lossy()),
    )?;
    key.set_value("NoModify", &1u32)?;
    key.set_value("NoRepair", &1u32)?;
    let size_kb = ((total_bytes / 1024).max(1)) as u32;
    key.set_value("EstimatedSize", &size_kb)?;
    Ok(())
}

pub fn unregister_uninstall_entry() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hkcu.delete_subkey_all(UNINSTALL_REG_KEY);
}

pub fn write_version_marker(install_dir: &Path) -> Result<()> {
    fs::create_dir_all(install_dir)?;
    fs::write(install_dir.join("version.txt"), format!("{APP_VERSION}\n"))?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingInstall {
    pub version: String,
    pub install_dir: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallRelation {
    Fresh,
    SameVersion(ExistingInstall),
    Upgrade(ExistingInstall),
    Downgrade(ExistingInstall),
}

fn parse_semver_parts(raw: &str) -> (u64, u64, u64) {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    let mut nums = core
        .split('.')
        .map(|part| part.trim().parse::<u64>().unwrap_or(0));
    let major = nums.next().unwrap_or(0);
    let minor = nums.next().unwrap_or(0);
    let patch = nums.next().unwrap_or(0);
    (major, minor, patch)
}

pub fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    parse_semver_parts(a).cmp(&parse_semver_parts(b))
}

fn read_dir_installed_version(dir: &Path) -> Option<String> {
    if !dir.join("resona.exe").is_file() {
        return None;
    }
    let marker = dir.join("version.txt");
    if let Ok(text) = fs::read_to_string(marker) {
        let ver = text.trim().trim_start_matches(['v', 'V']).to_string();
        if !ver.is_empty() {
            return Some(ver);
        }
    }
    None
}

pub fn detect_existing_install(candidate_dir: &Path) -> Option<ExistingInstall> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey(UNINSTALL_REG_KEY) {
        let reg_loc: Option<String> = key.get_value("InstallLocation").ok();
        let reg_ver: Option<String> = key.get_value("DisplayVersion").ok();
        if let Some(loc) = reg_loc {
            let loc_path = PathBuf::from(loc);
            if loc_path.join("resona.exe").is_file() {
                let ver = read_dir_installed_version(&loc_path)
                    .or_else(|| reg_ver.map(|v| v.trim().trim_start_matches(['v', 'V']).to_string()))
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| APP_VERSION.to_string());
                return Some(ExistingInstall {
                    version: ver,
                    install_dir: loc_path,
                });
            }
        }
    }

    if candidate_dir.join("resona.exe").is_file() {
        let ver = read_dir_installed_version(candidate_dir)
            .unwrap_or_else(|| APP_VERSION.to_string());
        return Some(ExistingInstall {
            version: ver,
            install_dir: candidate_dir.to_path_buf(),
        });
    }

    None
}

pub fn classify_existing(existing: Option<ExistingInstall>, installer_version: &str) -> InstallRelation {
    match existing {
        None => InstallRelation::Fresh,
        Some(info) => match compare_semver(installer_version, &info.version) {
            std::cmp::Ordering::Equal => InstallRelation::SameVersion(info),
            std::cmp::Ordering::Greater => InstallRelation::Upgrade(info),
            std::cmp::Ordering::Less => InstallRelation::Downgrade(info),
        },
    }
}

pub fn classify_install_relation(candidate_dir: &Path, installer_version: &str) -> InstallRelation {
    classify_existing(detect_existing_install(candidate_dir), installer_version)
}

/// Remove application files from `install_dir` cleanly while keeping `img_cache` if reinstalling/upgrading.
pub fn clean_app_files_for_install(install_dir: &Path, keep_img_cache: bool) {
    if !install_dir.exists() {
        return;
    }
    let current_exe = std::env::current_exe().ok();
    if let Ok(entries) = fs::read_dir(install_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if current_exe.as_ref().is_some_and(|cur| {
                cur.to_string_lossy()
                    .eq_ignore_ascii_case(&path.to_string_lossy())
            }) {
                continue;
            }
            if keep_img_cache
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("img_cache"))
            {
                continue;
            }
            if path.is_dir() {
                let _ = fs::remove_dir_all(&path);
            } else {
                let _ = fs::remove_file(&path);
            }
        }
    }
}

pub fn remove_existing_installation(
    install_dir: &Path,
    wipe_data: bool,
    keep_running_self: bool,
    mut on_step: impl FnMut(f32, &str),
) -> Result<()> {
    on_step(0.18, "Closing running Resona processes...");
    stop_running_processes();

    on_step(0.38, "Removing Desktop and Start Menu shortcuts...");
    for lnk in all_desktop_shortcut_candidates() {
        let _ = fs::remove_file(lnk);
    }
    if let Some(sm_dir) = start_menu_dir() {
        let _ = fs::remove_dir_all(sm_dir);
    }
    refresh_windows_shell();

    on_step(0.58, "Unregistering from Windows Installed Apps...");
    unregister_uninstall_entry();

    on_step(0.78, "Removing application files...");
    if install_dir.exists() {
        let current_exe = std::env::current_exe().ok();
        for entry in fs::read_dir(install_dir)? {
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            if keep_running_self
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(UNINSTALL_EXE_NAME))
            {
                continue;
            }
            if current_exe.as_ref().is_some_and(|cur| {
                cur.to_string_lossy()
                    .eq_ignore_ascii_case(&path.to_string_lossy())
            }) {
                continue;
            }
            if path.is_dir() {
                let _ = fs::remove_dir_all(&path);
            } else {
                let _ = fs::remove_file(&path);
            }
        }
        if !keep_running_self {
            let _ = fs::remove_dir(install_dir);
        }
    }

    if wipe_data {
        on_step(0.92, "Removing saved settings, local library & music cache...");
        if let Some(cfg) = dirs::config_dir() {
            let _ = fs::remove_dir_all(cfg.join(APP_NAME));
        }
        if let Some(cache) = dirs::cache_dir() {
            let _ = fs::remove_dir_all(cache.join(APP_NAME));
        }
        if let Some(local) = dirs::data_local_dir() {
            let _ = fs::remove_dir_all(local.join(APP_NAME));
        }
        let _ = fs::remove_dir_all(std::env::temp_dir().join(APP_NAME));
    }

    Ok(())
}

#[cfg(target_os = "windows")]
pub fn schedule_dir_cleanup(install_dir: &Path) {
    // Spawn a pure GUI copy of `resona-uninstall` in `%TEMP%` with `--cleanup`
    // so Windows NEVER opens a console or Windows Terminal window after uninstall.
    let Ok(current_exe) = std::env::current_exe() else {
        return;
    };
    let temp = std::env::temp_dir();
    let helper_exe = temp.join("resona-cleanup.exe");
    if fs::copy(&current_exe, &helper_exe).is_err() {
        return;
    }
    let _ = Command::new(&helper_exe)
        .arg("--cleanup")
        .arg(install_dir)
        .current_dir(&temp)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(not(target_os = "windows"))]
pub fn schedule_dir_cleanup(_install_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    #[::core::prelude::v1::test]
    fn semver_compares_numeric_segments() {
        assert_eq!(compare_semver("0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_semver("v0.2.0", "0.1.9"), Ordering::Greater);
        assert_eq!(compare_semver("0.10.0", "0.2.0"), Ordering::Greater);
        assert_eq!(compare_semver("0.1.0", "0.2.0"), Ordering::Less);
        assert_eq!(compare_semver("1.0.0", "0.99.99"), Ordering::Greater);
    }

    #[::core::prelude::v1::test]
    fn classify_existing_distinguishes_fresh_same_upgrade_downgrade() {
        let dir = PathBuf::from(r"C:\Users\Test\AppData\Local\Resona");
        assert_eq!(classify_existing(None, "0.1.0"), InstallRelation::Fresh);

        let same = ExistingInstall {
            version: "0.1.0".into(),
            install_dir: dir.clone(),
        };
        assert_eq!(
            classify_existing(Some(same.clone()), "0.1.0"),
            InstallRelation::SameVersion(same)
        );

        let older = ExistingInstall {
            version: "0.1.0".into(),
            install_dir: dir.clone(),
        };
        assert_eq!(
            classify_existing(Some(older.clone()), "0.2.0"),
            InstallRelation::Upgrade(older)
        );

        let newer = ExistingInstall {
            version: "0.2.0".into(),
            install_dir: dir,
        };
        assert_eq!(
            classify_existing(Some(newer.clone()), "0.1.0"),
            InstallRelation::Downgrade(newer)
        );
    }
}
