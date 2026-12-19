//! v2.2: 自动更新（基于 GitHub Releases / Gitee 镜像的 latest.json 清单）。
//!
//! 流程：检查更新 -> 下载 NSIS 安装器（校验大小与 SHA-256）-> 启动隐藏的
//! PowerShell 助手等待本进程退出后静默原位升级并重新启动新版。

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 主清单：GitHub Releases 最新版附件 latest.json；镜像：GitHub main 分支 / Gitee master 分支原始文件
const PRIMARY_FEED: &str = "https://github.com/TinyAII/SelectionCard/releases/latest/download/latest.json";
const GITHUB_RAW_FEED: &str = "https://raw.githubusercontent.com/TinyAII/SelectionCard/main/latest.json";
const GITEE_RAW_FEED: &str = "https://gitee.com/ctsq/SelectionCard/raw/master/latest.json";
const GITHUB_RELEASE_PAGE: &str = "https://github.com/TinyAII/SelectionCard/releases/latest";
const GITEE_RELEASE_PAGE: &str = "https://gitee.com/ctsq/SelectionCard/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UpdateAsset {
    name: String,
    url: String,
    #[serde(default)]
    gitee_url: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UpdateManifest {
    version: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    release_url: Option<String>,
    #[serde(default)]
    assets: Vec<UpdateAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub available: bool,
    pub notes: String,
    pub published_at: String,
    pub asset_name: Option<String>,
    pub asset_size: Option<u64>,
    pub sha256: Option<String>,
    pub download_url: Option<String>,
    pub alt_download_url: Option<String>,
    pub release_url: String,
    pub checked_at: u64,
    pub source: Option<String>,
    pub error: Option<String>,
    pub downloaded_path: Option<String>,
    pub downloaded_version: Option<String>,
    pub download_ready: bool,
}

impl UpdateStatus {
    fn initial() -> Self {
        Self {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: None,
            available: false,
            notes: String::new(),
            published_at: String::new(),
            asset_name: None,
            asset_size: None,
            sha256: None,
            download_url: None,
            alt_download_url: None,
            release_url: GITHUB_RELEASE_PAGE.to_string(),
            checked_at: 0,
            source: None,
            error: None,
            downloaded_path: None,
            downloaded_version: None,
            download_ready: false,
        }
    }
}

static STATUS: Mutex<Option<UpdateStatus>> = Mutex::new(None);
static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

fn client() -> Result<reqwest::Client, String> {
    match CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .user_agent(format!("SelectionCard/{CURRENT_VERSION}"))
            .build()
            .map_err(|e| format!("初始化更新客户端失败：{e}"))
    }) {
        Ok(c) => Ok(c.clone()),
        Err(e) => Err(e.clone()),
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn normalize_version(v: &str) -> String {
    v.trim().trim_start_matches(['v', 'V']).to_string()
}

fn parse_version(v: &str) -> Vec<u64> {
    normalize_version(v)
        .split('.')
        .map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let a = parse_version(latest);
    let b = parse_version(current);
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn get_status() -> Option<UpdateStatus> {
    STATUS.lock().ok().and_then(|g| g.clone())
}

fn set_status(status: UpdateStatus, app: Option<&AppHandle>) {
    if let Ok(mut guard) = STATUS.lock() {
        *guard = Some(status.clone());
    }
    if let Some(app) = app {
        let _ = app.emit("update-status", &status);
        if let Some(tray) = app.tray_by_id("selection-card-tray") {
            let tip = if status.available {
                match &status.latest_version {
                    Some(v) => format!("划词卡片 · 发现新版本 v{v}"),
                    None => format!("划词卡片 v{CURRENT_VERSION}"),
                }
            } else {
                format!("划词卡片 v{CURRENT_VERSION} · 拖选或双击文字唤出")
            };
            let _ = tray.set_tooltip(Some(&tip));
        }
    }
}

fn feed_urls(override_url: Option<String>) -> Vec<String> {
    if let Some(u) = override_url {
        let u = u.trim().to_string();
        if !u.is_empty() {
            return vec![u];
        }
    }
    let custom = crate::settings::get().update_feed_url.trim().to_string();
    if !custom.is_empty() {
        return vec![custom];
    }
    vec![
        PRIMARY_FEED.to_string(),
        GITHUB_RAW_FEED.to_string(),
        GITEE_RAW_FEED.to_string(),
    ]
}

fn pick_asset(manifest: &UpdateManifest) -> Option<UpdateAsset> {
    manifest
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with("x64-setup.exe"))
        .or_else(|| manifest.assets.iter().find(|a| a.name.to_ascii_lowercase().ends_with(".exe")))
        .or_else(|| manifest.assets.first())
        .cloned()
}

/// 检查更新。`endpoint` 可临时指定 latest.json 地址（用于测试或镜像）。
pub async fn check_update(app: Option<AppHandle>, endpoint: Option<String>) -> Result<UpdateStatus, String> {
    let client = client()?;
    let urls = feed_urls(endpoint);
    let mut last_error = String::new();
    let mut fetched: Option<(String, UpdateManifest)> = None;
    for url in &urls {
        crate::debug_log(format!("update: checking {url}"));
        match client
            .get(url)
            .timeout(Duration::from_secs(20))
            .header("Accept", "application/json")
            .send()
            .await
        {
            Ok(resp) => {
                let status_code = resp.status();
                if !status_code.is_success() {
                    last_error = format!("{url} -> HTTP {}", status_code.as_u16());
                    continue;
                }
                match resp.json::<UpdateManifest>().await {
                    Ok(manifest) => {
                        fetched = Some((url.clone(), manifest));
                        break;
                    }
                    Err(e) => last_error = format!("{url} -> 解析清单失败：{e}"),
                }
            }
            Err(e) => last_error = format!("{url} -> {e}"),
        }
    }
    let Some((source, manifest)) = fetched else {
        let mut st = STATUS.lock().ok().and_then(|g| g.clone()).unwrap_or_else(UpdateStatus::initial);
        st.checked_at = now_millis();
        st.error = Some(format!("检查更新失败：{last_error}"));
        let err = st.error.clone().unwrap_or_default();
        set_status(st, app.as_ref());
        return Err(err);
    };

    let latest = normalize_version(&manifest.version);
    let available = is_newer(&latest, CURRENT_VERSION);
    let asset = pick_asset(&manifest);
    let is_gitee = source.contains("gitee.com");
    let release_url = manifest.release_url.clone().unwrap_or_else(|| {
        if is_gitee {
            GITEE_RELEASE_PAGE.to_string()
        } else {
            GITHUB_RELEASE_PAGE.to_string()
        }
    });

    let mut status = UpdateStatus {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: Some(latest.clone()),
        available,
        notes: manifest.notes.trim().to_string(),
        published_at: manifest.published_at.trim().to_string(),
        asset_name: asset.as_ref().map(|a| a.name.clone()),
        asset_size: asset.as_ref().and_then(|a| a.size),
        sha256: asset.as_ref().and_then(|a| a.sha256.clone()),
        download_url: asset.as_ref().map(|a| a.url.clone()),
        alt_download_url: asset.as_ref().and_then(|a| a.gitee_url.clone()),
        release_url,
        checked_at: now_millis(),
        source: Some(source),
        error: None,
        downloaded_path: None,
        downloaded_version: None,
        download_ready: false,
    };

    // 若之前已经下载好同一版本的安装器，保留已下载状态
    if let Ok(prev) = STATUS.lock() {
        if let Some(prev) = prev.as_ref() {
            if prev.downloaded_version.as_deref() == Some(latest.as_str()) && prev.download_ready {
                if let Some(path) = &prev.downloaded_path {
                    if std::path::Path::new(path).is_file() {
                        status.downloaded_path = Some(path.clone());
                        status.downloaded_version = Some(latest.clone());
                        status.download_ready = true;
                    }
                }
            }
        }
    }

    crate::debug_log(format!(
        "update: latest={} current={} available={} asset={:?}",
        latest, CURRENT_VERSION, available, status.asset_name
    ));
    set_status(status.clone(), app.as_ref());
    Ok(status)
}

fn emit_and_store(status: UpdateStatus, app: &AppHandle) {
    set_status(status, Some(app));
}

fn safe_file_component(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect()
}

/// 下载当前更新状态中的安装器到数据目录 updates/，校验大小与 SHA-256。
pub async fn download_update(app: AppHandle) -> Result<UpdateStatus, String> {
    let mut status = get_status().ok_or_else(|| "请先检查更新".to_string())?;
    if !status.available {
        return Err("当前已是最新版本".into());
    }
    if status.download_ready {
        if let Some(path) = &status.downloaded_path {
            if std::path::Path::new(path).is_file() {
                return Ok(status);
            }
        }
    }
    let version = status.latest_version.clone().ok_or_else(|| "更新清单缺少版本号".to_string())?;
    let default_name = format!("SelectionCard_{version}_x64-setup.exe");
    let asset_name = status.asset_name.clone().unwrap_or_else(|| default_name.clone());
    // 仅取文件名部分，防止路径穿越
    let base_name = asset_name.rsplit(['/', '\\']).next().unwrap_or(&default_name);
    let safe_name = safe_file_component(base_name);
    let safe_name = if safe_name.to_ascii_lowercase().ends_with(".exe") {
        safe_name
    } else {
        format!("{safe_name}.exe")
    };
    let url = status.download_url.clone().ok_or_else(|| "更新清单缺少安装包地址".to_string())?;
    let alt = status.alt_download_url.clone().filter(|u| !u.is_empty() && u != &url);
    let urls: Vec<String> = std::iter::once(url).chain(alt).collect();
    let dir = crate::settings::data_dir().join("updates");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建更新目录失败：{e}"))?;
    let path = dir.join(format!("{}-{}", safe_file_component(&version), safe_name));
    let client = client()?;
    let mut last_err = String::new();
    let mut downloaded: Option<Vec<u8>> = None;
    for (idx, u) in urls.iter().enumerate() {
        crate::debug_log(format!("update: downloading ({}/{}) {u}", idx + 1, urls.len()));
        match client.get(u).timeout(Duration::from_secs(180)).send().await {
            Ok(resp) => {
                let code = resp.status();
                if !code.is_success() {
                    last_err = format!("{u} -> HTTP {}", code.as_u16());
                    continue;
                }
                match resp.bytes().await {
                    Ok(bytes) => {
                        downloaded = Some(bytes.to_vec());
                        break;
                    }
                    Err(e) => last_err = format!("{u} -> {e}"),
                }
            }
            Err(e) => last_err = format!("{u} -> {e}"),
        }
    }
    let Some(bytes) = downloaded else {
        status.error = Some(format!("下载更新失败：{last_err}"));
        emit_and_store(status, &app);
        return Err(format!("下载更新失败：{last_err}"));
    };
    if let Some(expected) = status.asset_size {
        if expected > 0 && bytes.len() as u64 != expected {
            let msg = format!("安装包大小不匹配：期望 {expected} 字节，实际 {} 字节", bytes.len());
            status.error = Some(msg.clone());
            emit_and_store(status, &app);
            return Err(msg);
        }
    }
    if let Some(expected) = &status.sha256 {
        let expected = expected.trim().to_ascii_lowercase();
        if !expected.is_empty() {
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let actual = format!("{:x}", hasher.finalize());
            if actual != expected {
                let msg = format!("安装包 SHA-256 校验失败：期望 {expected}，实际 {actual}");
                status.error = Some(msg.clone());
                emit_and_store(status, &app);
                return Err(msg);
            }
        }
    }
    let tmp = path.with_extension("exe.part");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("写入更新包失败：{e}"))?;
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    std::fs::rename(&tmp, &path).map_err(|e| format!("保存更新包失败：{e}"))?;
    status.downloaded_path = Some(path.to_string_lossy().to_string());
    status.downloaded_version = Some(version);
    status.download_ready = true;
    status.error = None;
    emit_and_store(status.clone(), &app);
    crate::debug_log(format!("update: downloaded {} bytes to {}", bytes.len(), path.display()));
    Ok(status)
}

fn ps_single_quote(s: &str) -> String {
    s.replace('\'', "''")
}

/// 调度自动更新：启动隐藏 PowerShell 助手，等待 2 秒让本进程退出，再静默运行下载的 NSIS 安装器并重启新版。
pub fn install_downloaded_update(app: &AppHandle) -> Result<(), String> {
    let status = get_status().ok_or_else(|| "请先检查更新".to_string())?;
    let path = status.downloaded_path.ok_or_else(|| "请先下载更新".to_string())?;
    if !status.download_ready || !std::path::Path::new(&path).is_file() {
        return Err("更新安装包不存在，请重新下载".into());
    }
    if !path.to_ascii_lowercase().ends_with(".exe") {
        return Err("更新包格式不正确".into());
    }
    let current = std::env::current_exe().map_err(|e| format!("获取当前程序路径失败：{e}"))?;
    let script = format!(
        "$ErrorActionPreference='SilentlyContinue'; Start-Sleep -Seconds 2; $p = Start-Process -FilePath '{}' -ArgumentList '/S' -PassThru -Wait; $loc = (Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SelectionCard').InstallLocation; $exe = ''; if ($loc) {{ $loc = $loc.Trim('\"'); $candidate = Join-Path $loc 'selection-card.exe'; if (Test-Path $candidate) {{ $exe = $candidate }} }}; if ($exe -and (Test-Path $exe)) {{ Start-Process -FilePath $exe }} else {{ Start-Process -FilePath '{}' }}",
        ps_single_quote(&path),
        ps_single_quote(&current.to_string_lossy())
    );
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let ps = std::env::var("SystemRoot")
            .map(|r| format!("{r}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe"))
            .unwrap_or_else(|_| "powershell.exe".to_string());
        Command::new(ps)
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("启动更新助手失败：{e}"))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = script;
        return Err("当前平台不支持自动安装更新".into());
    }
    crate::debug_log(format!("update: installer helper launched for {path}; exiting app"));
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(450));
        app.exit(0);
    });
    Ok(())
}

pub fn release_url() -> String {
    get_status()
        .map(|s| s.release_url)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| GITHUB_RELEASE_PAGE.to_string())
}

pub fn open_release_page() -> Result<(), String> {
    open::that(release_url()).map_err(|e| format!("打开浏览器失败：{e}"))
}
