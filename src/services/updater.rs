use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use anyhow::{Result, anyhow};
use serde_json::Value;
use sha2::{Digest, Sha256};

const RELEASES_API: &str = "https://api.github.com/repos/ALPHAX28/Resona/releases/latest";
const MAX_INSTALLER_BYTES: u64 = 250 * 1024 * 1024;
const ALLOWED_HOSTS: [&str; 4] = [
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

#[derive(Clone, Debug)]
pub struct DesktopReleaseInfo {
    pub version: String,
    pub asset_name: String,
    pub download_url: String,
    pub checksum_url: Option<String>,
    pub notes: String,
}

#[derive(Clone, Debug)]
pub enum DesktopUpdateState {
    Idle,
    Checking,
    Available(DesktopReleaseInfo),
    Downloading {
        info: DesktopReleaseInfo,
        percent: u8,
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    ReadyToInstall {
        info: DesktopReleaseInfo,
        installer_path: PathBuf,
    },
    Error(String),
}

/// Returns true only for binaries compiled with `RESONA_RELEASE_BUILD=1`.
/// Local dev builds stay inert and never fetch GitHub Releases.
pub fn is_release_build() -> bool {
    option_env!("RESONA_RELEASE_BUILD") == Some("1")
}

pub fn current_version() -> &'static str {
    option_env!("RESONA_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
}

pub fn is_newer_semver(remote: &str, local: &str) -> bool {
    let parse = |v: &str| -> Vec<u32> {
        v.trim()
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()
            .unwrap_or("")
            .split('.')
            .map(|p| p.parse::<u32>().unwrap_or(0))
            .collect()
    };
    let r = parse(remote);
    let l = parse(local);
    let max_len = r.len().max(l.len());
    for i in 0..max_len {
        let rv = r.get(i).copied().unwrap_or(0);
        let lv = l.get(i).copied().unwrap_or(0);
        if rv != lv {
            return rv > lv;
        }
    }
    false
}

pub fn is_allowed_update_url(raw: &str) -> bool {
    let clean = raw.trim();
    if !clean.starts_with("https://") || clean.contains('\r') || clean.contains('\n') {
        return false;
    }
    let rest = &clean["https://".len()..];
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    ALLOWED_HOSTS.contains(&host.as_str())
}

pub fn updates_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("Resona").join("updates");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn http_client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(90))
        .user_agent(format!("ResonaDesktop/{}", current_version()))
        .build()?)
}

pub fn fetch_latest_release() -> Option<DesktopReleaseInfo> {
    if !is_release_build() {
        return None;
    }
    let client = http_client().ok()?;
    let resp = client
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let val: Value = resp.json().ok()?;
    let tag = val.get("tag_name")?.as_str()?.trim();
    let version = tag.trim_start_matches(['v', 'V']).trim().to_string();
    if version.is_empty() || !is_newer_semver(&version, current_version()) {
        return None;
    }
    let notes = val
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let assets = val.get("assets")?.as_array()?;
    let mut exe_name = None;
    let mut exe_url = None;
    let mut sums_url = None;
    for a in assets {
        let name = a.get("name").and_then(Value::as_str).unwrap_or("");
        let url = a
            .get("browser_download_url")
            .and_then(Value::as_str)
            .unwrap_or("");
        if name.to_ascii_lowercase().ends_with(".exe")
            && name.to_ascii_lowercase().contains("setup")
            && is_allowed_update_url(url)
        {
            exe_name = Some(name.to_string());
            exe_url = Some(url.to_string());
        } else if name.eq_ignore_ascii_case("SHA256SUMS.txt") && is_allowed_update_url(url) {
            sums_url = Some(url.to_string());
        }
    }
    Some(DesktopReleaseInfo {
        version,
        asset_name: exe_name?,
        download_url: exe_url?,
        checksum_url: sums_url,
        notes,
    })
}

pub fn download_update(
    info: &DesktopReleaseInfo,
    on_progress: &(dyn Fn(u8, u64, u64) + Send + Sync),
) -> Result<PathBuf> {
    if !is_allowed_update_url(&info.download_url) {
        return Err(anyhow!("Untrusted update URL"));
    }
    let dir = updates_dir();
    let safe_name: String = info
        .asset_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect();
    let target = dir.join(&safe_name);
    if target.parent() != Some(dir.as_path()) {
        return Err(anyhow!("Invalid target path"));
    }
    if fs::metadata(&target)
        .ok()
        .is_some_and(|m| m.is_file() && m.len() > 1_000_000)
    {
        return Ok(target);
    }

    let tmp = dir.join(format!("{safe_name}.tmp"));
    let client = http_client()?;
    let mut resp = client.get(&info.download_url).send()?;
    if !resp.status().is_success() {
        return Err(anyhow!("Download HTTP {}", resp.status().as_u16()));
    }
    if !is_allowed_update_url(resp.url().as_str()) {
        return Err(anyhow!("Untrusted redirect host"));
    }
    let total = resp.content_length().unwrap_or(0);
    if total > MAX_INSTALLER_BYTES {
        return Err(anyhow!("Update file too large"));
    }
    let mut out = fs::File::create(&tmp)?;
    let mut buf = vec![0u8; 32 * 1024];
    let mut downloaded = 0u64;
    let mut last_notify = std::time::Instant::now() - Duration::from_secs(1);
    loop {
        let n = resp.read(&mut buf)?;
        if n == 0 {
            break;
        }
        downloaded += n as u64;
        if downloaded > MAX_INSTALLER_BYTES {
            let _ = fs::remove_file(&tmp);
            return Err(anyhow!("Update file too large"));
        }
        out.write_all(&buf[..n])?;
        if last_notify.elapsed() >= Duration::from_millis(200) {
            last_notify = std::time::Instant::now();
            let pct = if total > 0 {
                ((downloaded * 100) / total).min(100) as u8
            } else {
                0
            };
            on_progress(pct, downloaded, total);
        }
    }
    out.flush()?;
    on_progress(100, downloaded, total.max(downloaded));

    // Optional SHA-256 verification against SHA256SUMS.txt
    if let Some(sums_url) = info.checksum_url.as_deref()
        && is_allowed_update_url(sums_url)
        && let Some(expected) = fetch_expected_sha256(&client, sums_url, &info.asset_name)
    {
        let actual = sha256_file(&tmp)?;
        if !actual.eq_ignore_ascii_case(&expected) {
            let _ = fs::remove_file(&tmp);
            return Err(anyhow!("Update checksum verification failed"));
        }
    }

    if fs::rename(&tmp, &target).is_err() {
        fs::copy(&tmp, &target)?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(target)
}

fn fetch_expected_sha256(
    client: &reqwest::blocking::Client,
    sums_url: &str,
    asset_name: &str,
) -> Option<String> {
    let text = client.get(sums_url).send().ok()?.text().ok()?;
    text.lines()
        .map(str::trim)
        .find(|line| line.ends_with(asset_name))
        .and_then(|line| line.split_whitespace().next())
        .filter(|h| h.len() == 64)
        .map(str::to_string)
}

fn sha256_file(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 32 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn launch_installer_and_exit(installer_path: &Path) -> Result<()> {
    Command::new(installer_path)
        .spawn()
        .map_err(|e| anyhow!("Failed to start installer: {e}"))?;
    std::process::exit(0);
}
