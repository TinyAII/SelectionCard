//! v2.3: 自动更新接入 BumpAPI（https://bump.tinyaii.cn）。
//!
//! 流程：
//! 1. `GET /api/v1/check?app_key=...&current_version=...&platform=windows-x64&channel=stable`
//! 2. 用内置 ECDSA P-256 公钥验证响应签名（P1363 r||s，base64），失败则拒绝更新；
//! 3. 校验通过后展示版本与更新说明；下载安装器并校验 SHA-256；
//! 4. 隐藏 PowerShell 助手等待应用退出后静默运行 NSIS 安装器并重启新版。
//!
//! 注意：BumpAPI 的 API 密钥只用于管理端发版，绝不会写入客户端或仓库；
//! 客户端仅内置公开的 app_key 和验签公钥。

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// BumpAPI 应用标识（公开值，不是 API 密钥）
pub const BUMP_APP_KEY: &str = "app_8f6933b6cc26a2f9b0c4a72c";
pub const BUMP_API_BASE: &str = "https://bump.tinyaii.cn";
const BUMP_CHANNEL: &str = "stable";
const BUMP_PLATFORM: &str = "windows-x64";
const BUMP_SIGNATURE_ALG: &str = "ecdsa-p256-sha256-v1";
const BUMP_KEY_ID: &str = "195f3d19";
const RELEASE_PAGE: &str = "https://github.com/TinyAII/SelectionCard/releases/latest";
const GITEE_RELEASE_PAGE: &str = "https://gitee.com/ctsq/SelectionCard/releases/latest";

/// 来自 `GET https://bump.tinyaii.cn/api/v1/pubkey` 的 SPKI PEM 公钥（ECDSA P-256）。
const BUMP_PUBLIC_KEY_PEM: &str = "-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEZkABFuBFGkc/O9Q7HpUsjIzp9ybz\npyqHjqd5dhdcT6Cq8j7/6p/nunbRGIJMAeRfR4nVGJhjCp/7ZiiE6R4Nkg==\n-----END PUBLIC KEY-----\n";

#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub available: bool,
    pub force_update: bool,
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
            force_update: false,
            notes: String::new(),
            published_at: String::new(),
            asset_name: None,
            asset_size: None,
            sha256: None,
            download_url: None,
            alt_download_url: None,
            release_url: RELEASE_PAGE.to_string(),
            checked_at: 0,
            source: Some(BUMP_API_BASE.to_string()),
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
                    Some(v) => format!("划词卡片 · 发现新版本 v{v}（BumpAPI 已验签）"),
                    None => format!("划词卡片 v{CURRENT_VERSION}"),
                }
            } else {
                format!("划词卡片 v{CURRENT_VERSION} · 拖选或双击文字唤出")
            };
            let _ = tray.set_tooltip(Some(&tip));
        }
    }
}

fn api_base(override_url: Option<String>) -> String {
    let custom = override_url
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| crate::settings::get().update_feed_url.trim().to_string());
    let base = if custom.is_empty() { BUMP_API_BASE.to_string() } else { custom };
    base.trim_end_matches('/').to_string()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

fn canonical_assets(resp: &Value) -> String {
    let mut items: Vec<(String, String, String)> = resp
        .get("assets")
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    let platform = a.get("platform")?.as_str()?.to_string();
                    let url = a.get("url")?.as_str()?.to_string();
                    let sha = a.get("sha256")?.as_str()?.to_string();
                    Some((platform, url, sha))
                })
                .collect()
        })
        .unwrap_or_default();
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
        .iter()
        .map(|(p, u, s)| format!("{p}|{u}|{s}"))
        .collect::<Vec<_>>()
        .join(";")
}

/// 按 `/api/v1/pubkey` 的 `payload_format` 重建待签名串：
/// 固定 12 行，`\n` 连接，末尾不加换行；字段值取响应体回显。
fn build_signed_payload(resp: &Value) -> Result<String, String> {
    let get = |key: &str| -> Result<String, String> {
        resp.get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("BumpAPI 响应缺少字段 {key}"))
    };
    let app_key = get("app_key")?;
    let current_version = get("current_version")?;
    let latest_version = get("latest_version")?;
    let release_notes = resp
        .get("release_notes")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let notes_hash = sha256_hex(release_notes.as_bytes());
    let force_update = resp
        .get("force_update")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let publish_time = get("publish_time")?;
    let platform = get("platform")?;
    let download_url = get("download_url")?;
    let sha256 = get("sha256")?;
    let channel = get("channel")?;
    let assets = canonical_assets(resp);
    Ok(format!(
        "v1\napp_key={app_key}\ncurrent_version={current_version}\nlatest_version={latest_version}\nrelease_notes_sha256={notes_hash}\nforce_update={force_update}\npublish_time={publish_time}\nplatform={platform}\ndownload_url={download_url}\nsha256={sha256}\nchannel={channel}\nassets={assets}"
    ))
}

fn verify_bump_signature(payload: &str, signature_b64: &str) -> Result<(), String> {
    let key = VerifyingKey::from_public_key_pem(BUMP_PUBLIC_KEY_PEM)
        .map_err(|e| format!("内置验签公钥解析失败：{e}"))?;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(signature_b64.trim())
        .map_err(|e| format!("签名 base64 解码失败：{e}"))?;
    if raw.len() != 64 {
        return Err(format!("签名长度错误：期望 64 字节 P1363，实际 {} 字节", raw.len()));
    }
    let sig = Signature::from_slice(&raw).map_err(|e| format!("签名格式无效：{e}"))?;
    key.verify(payload.as_bytes(), &sig)
        .map_err(|_| "ECDSA P-256 签名与清单内容不匹配".to_string())
}

fn extract_asset_name(url: &str, version: &str) -> String {
    let name = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim();
    if name.is_empty() {
        format!("SelectionCard_{version}_x64-setup.exe")
    } else {
        name.to_string()
    }
}

/// 检查更新：调用 BumpAPI `/api/v1/check`，强制验证响应签名。
/// `endpoint` 可覆盖 BumpAPI 基础地址（自建/测试）；`current_version_override` 仅用于测试。
pub async fn check_update(
    app: Option<AppHandle>,
    endpoint: Option<String>,
    current_version_override: Option<String>,
) -> Result<UpdateStatus, String> {
    let client = client()?;
    let base = api_base(endpoint);
    let reported_version = current_version_override
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| CURRENT_VERSION.to_string());
    let check_url = format!("{base}/api/v1/check");
    crate::debug_log(format!(
        "update: BumpAPI checking {check_url} app_key={BUMP_APP_KEY} current={reported_version} platform={BUMP_PLATFORM} channel={BUMP_CHANNEL}"
    ));
    let resp = match client
        .get(&check_url)
        .query(&[
            ("app_key", BUMP_APP_KEY),
            ("current_version", reported_version.as_str()),
            ("platform", BUMP_PLATFORM),
            ("channel", BUMP_CHANNEL),
        ])
        .timeout(Duration::from_secs(20))
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("检查更新失败：{e}");
            let mut st = STATUS.lock().ok().and_then(|g| g.clone()).unwrap_or_else(UpdateStatus::initial);
            st.checked_at = now_millis();
            st.error = Some(msg.clone());
            set_status(st, app.as_ref());
            return Err(msg);
        }
    };
    let status_code = resp.status();
    let raw_text = resp.text().await.unwrap_or_default();
    if !status_code.is_success() {
        let detail = serde_json::from_str::<Value>(&raw_text)
            .ok()
            .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(|s| s.to_string()))
            .unwrap_or_else(|| raw_text.chars().take(200).collect());
        let msg = format!("检查更新失败：BumpAPI HTTP {}（{}）", status_code.as_u16(), detail);
        let mut st = STATUS.lock().ok().and_then(|g| g.clone()).unwrap_or_else(UpdateStatus::initial);
        st.checked_at = now_millis();
        st.error = Some(msg.clone());
        set_status(st, app.as_ref());
        return Err(msg);
    }
    let value: Value = match serde_json::from_str(&raw_text) {
        Ok(v) => v,
        Err(e) => {
            let msg = format!("解析 BumpAPI 响应失败：{e}");
            let mut st = STATUS.lock().ok().and_then(|g| g.clone()).unwrap_or_else(UpdateStatus::initial);
            st.checked_at = now_millis();
            st.error = Some(msg.clone());
            set_status(st, app.as_ref());
            return Err(msg);
        }
    };

    let has_update = value.get("has_update").and_then(|v| v.as_bool()).unwrap_or(false);
    if !has_update {
        let st = UpdateStatus {
            current_version: CURRENT_VERSION.to_string(),
            checked_at: now_millis(),
            source: Some(base),
            ..UpdateStatus::initial()
        };
        crate::debug_log(format!(
            "update: BumpAPI result has_update=false current={CURRENT_VERSION}"
        ));
        set_status(st.clone(), app.as_ref());
        return Ok(st);
    }

    // 验签前置检查：算法、公钥 id 必须与内置公钥一致
    let sig_alg = value.get("signature_alg").and_then(|v| v.as_str()).unwrap_or("");
    let key_id = value.get("key_id").and_then(|v| v.as_str()).unwrap_or("");
    let signature = value.get("signature").and_then(|v| v.as_str()).unwrap_or("");
    let app_key_echo = value.get("app_key").and_then(|v| v.as_str()).unwrap_or("");
    let current_echo = value.get("current_version").and_then(|v| v.as_str()).unwrap_or("");
    let reject = |app: Option<&AppHandle>, msg: String| -> Result<UpdateStatus, String> {
        crate::debug_log(format!("update: signature rejected: {msg}"));
        let mut st = UpdateStatus::initial();
        st.current_version = reported_version.clone();
        st.checked_at = now_millis();
        st.source = Some(base.clone());
        st.error = Some(msg.clone());
        set_status(st, app);
        Err(msg)
    };
    if sig_alg != BUMP_SIGNATURE_ALG {
        return reject(app.as_ref(), format!("不支持的更新签名算法：{sig_alg}，已拒绝更新，请手动下载新版"));
    }
    if key_id != BUMP_KEY_ID {
        return reject(app.as_ref(), format!("更新签名公钥 id 不匹配（收到 {key_id}，内置 {BUMP_KEY_ID}），已拒绝更新，请手动下载新版"));
    }
    if app_key_echo != BUMP_APP_KEY || current_echo != reported_version {
        return reject(app.as_ref(), "BumpAPI 响应回显的 app_key/current_version 与请求不一致，已拒绝更新".into());
    }
    let payload = match build_signed_payload(&value) {
        Ok(p) => p,
        Err(e) => return reject(app.as_ref(), format!("更新响应字段不完整：{e}，已拒绝更新")),
    };
    if let Err(e) = verify_bump_signature(&payload, signature) {
        crate::debug_log(format!("update: BumpAPI verify failed ({e}); payload={payload:?}"));
        return reject(app.as_ref(), format!("更新签名校验失败（{e}），已拒绝更新，请手动前往发布页下载新版"));
    }
    crate::debug_log("update: BumpAPI signature verified OK (ecdsa-p256-sha256-v1)");

    let latest = value.get("latest_version").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let notes = value.get("release_notes").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let force_update = value.get("force_update").and_then(|v| v.as_bool()).unwrap_or(false);
    let publish_time = value.get("publish_time").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let download_url = value.get("download_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let sha256 = value.get("sha256").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let asset_name = if download_url.is_empty() { None } else { Some(extract_asset_name(&download_url, &latest)) };

    let mut status = UpdateStatus {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: Some(latest.clone()),
        available: true,
        force_update,
        notes,
        published_at: publish_time,
        asset_name,
        asset_size: None,
        sha256: Some(sha256),
        download_url: Some(download_url),
        alt_download_url: None,
        release_url: RELEASE_PAGE.to_string(),
        checked_at: now_millis(),
        source: Some(format!("BumpAPI {base}")),
        error: None,
        downloaded_path: None,
        downloaded_version: None,
        download_ready: false,
    };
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
        "update: BumpAPI available latest={} current={} force={} asset={:?}",
        latest, CURRENT_VERSION, status.force_update, status.asset_name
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

/// 下载当前更新状态中的安装器到数据目录 updates/，校验 SHA-256（以及可选的字节数）。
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
    let version = status.latest_version.clone().ok_or_else(|| "更新响应缺少版本号".to_string())?;
    let default_name = format!("SelectionCard_{version}_x64-setup.exe");
    let asset_name = status.asset_name.clone().unwrap_or_else(|| default_name.clone());
    let base_name = asset_name.rsplit(['/', '\\']).next().unwrap_or(&default_name);
    let safe_name = safe_file_component(base_name);
    let safe_name = if safe_name.to_ascii_lowercase().ends_with(".exe") {
        safe_name
    } else {
        format!("{safe_name}.exe")
    };
    let url = status.download_url.clone().ok_or_else(|| "更新响应缺少下载地址".to_string())?;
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
        if expected.is_empty() {
            let msg = "更新响应缺少 SHA-256，已拒绝下载".to_string();
            status.error = Some(msg.clone());
            emit_and_store(status, &app);
            return Err(msg);
        }
        let actual = sha256_hex(&bytes);
        if actual != expected {
            let msg = format!("安装包 SHA-256 校验失败：期望 {expected}，实际 {actual}");
            status.error = Some(msg.clone());
            emit_and_store(status, &app);
            return Err(msg);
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
        .unwrap_or_else(|| RELEASE_PAGE.to_string())
}

pub fn open_release_page() -> Result<(), String> {
    open::that(release_url()).map_err(|e| format!("打开浏览器失败：{e}"))
}

#[allow(dead_code)]
pub fn mirror_release_page() -> &'static str {
    GITEE_RELEASE_PAGE
}
