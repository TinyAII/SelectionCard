//! 划词悬浮卡片 —— Tauri 2 后端（v2）。
//!
//! 结构：
//! - `hook`      : 全局低级鼠标 + 键盘钩子（独立线程 + 消息循环）
//! - `selection` : 模拟 Ctrl+C + 剪贴板读取/恢复
//! - `translate` : 硅基流动 Hunyuan-MT-7B 翻译
//! - `settings`  : 设置、DPAPI 加密密钥、旧配置迁移、开机自启
//! - 本文件      : Tauri 窗口、托盘、命令、单实例、事件循环

mod history;
mod hook;
mod selection;
mod settings;
mod translate;
mod uia;
mod updater;

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use settings::{ActionSetting, Settings, SettingsView};
use history::{HistoryEntry, HistoryView};

/// 调试日志：仅当设置了环境变量 SELECTION_CARD_DEBUG_LOG=<文件路径> 时才写入
pub(crate) fn debug_log(message: impl AsRef<str>) {
    if let Ok(path) = std::env::var("SELECTION_CARD_DEBUG_LOG") {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{}", message.as_ref());
        }
    }
}

const CARD_LABEL: &str = "card";
const SETTINGS_LABEL: &str = "settings";
/// 与前端 style.css 中 `#wrap { padding: 14px }` 保持一致（用于阴影的透明边距）
const SHADOW_MARGIN: f64 = 14.0;

/// 卡片窗口在屏幕上的物理像素矩形 [left, top, right, bottom]，供鼠标钩子判断点击位置
pub static CARD_RECT: [AtomicI32; 4] = [
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
];
pub static CARD_VISIBLE: AtomicBool = AtomicBool::new(false);
/// 托盘里的“暂停 / 恢复划词”（运行时状态，不落盘）
pub static PAUSED: AtomicBool = AtomicBool::new(false);
/// 卡片被固定后，点击外部不会隐藏；新选择 / Esc / 隐藏时自动取消
pub static PINNED: AtomicBool = AtomicBool::new(false);
/// 拖动开始时的 (光标 x, 光标 y, 窗口 x, 窗口 y)，物理像素
static DRAG_ORIGIN: Mutex<Option<(i32, i32, i32, i32)>> = Mutex::new(None);

pub struct CardState {
    /// 当前选中的文字
    pub text: Mutex<String>,
    /// 每次取到新文字自增，前端据此判断是否需要重置卡片
    pub version: AtomicU64,
    /// 前端上报的卡片逻辑尺寸（含阴影透明边距）
    pub size_logical: Mutex<(f64, f64)>,
    /// 唤出卡片时的鼠标屏幕坐标（物理像素）
    pub anchor: Mutex<(i32, i32)>,
    /// 用户手动拖动后的窗口外框物理坐标；新取词 / 隐藏时清空，恢复自动锚定
    pub manual_pos: Mutex<Option<(i32, i32)>>,
    pub visible: AtomicBool,
}

impl CardState {
    fn new() -> Self {
        Self {
            text: Mutex::new(String::new()),
            version: AtomicU64::new(0),
            size_logical: Mutex::new((420.0, 90.0)),
            anchor: Mutex::new((0, 0)),
            manual_pos: Mutex::new(None),
            visible: AtomicBool::new(false),
        }
    }
}

#[derive(Serialize, Clone)]
struct SelectionPayload {
    text: String,
    version: u64,
}

#[derive(Serialize)]
struct SelectionState {
    text: String,
    version: u64,
}

#[derive(Serialize)]
struct AppInfo {
    version: String,
    exe_path: String,
    data_dir: String,
}

#[derive(Deserialize)]
struct SettingsUpdate {
    #[serde(default)]
    timeout_secs: Option<u64>,
    #[serde(default)]
    trigger_drag: Option<bool>,
    #[serde(default)]
    trigger_double_click: Option<bool>,
    #[serde(default)]
    min_drag_px: Option<u32>,
    #[serde(default)]
    blacklist: Option<Vec<String>>,
    #[serde(default)]
    prefer_uia: Option<bool>,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    card_color: Option<String>,
    #[serde(default)]
    card_scale: Option<u16>,
    #[serde(default)]
    card_text_scale: Option<u16>,
    #[serde(default)]
    card_width: Option<u16>,
    #[serde(default)]
    card_max_height: Option<u16>,
    #[serde(default)]
    translate_provider: Option<String>,
    #[serde(default)]
    provider_configs: Option<std::collections::BTreeMap<String, settings::ProviderConfig>>,
    /// 本次 api_key / clear_api_key 操作针对的平台（不填则使用 translate_provider 或当前平台）
    #[serde(default)]
    provider_id: Option<String>,
    /// 一次保存中多个平台的密钥更新（provider -> 新密钥）
    #[serde(default)]
    provider_keys: Option<std::collections::BTreeMap<String, String>>,
    /// 一次保存中需要清除密钥的平台 id 列表
    #[serde(default)]
    clear_provider_keys: Option<Vec<String>>,
    #[serde(default)]
    target_lang: Option<String>,
    #[serde(default)]
    search_engine: Option<String>,
    #[serde(default)]
    glossary: Option<Vec<String>>,
    #[serde(default)]
    translate_chunk_chars: Option<u32>,
    #[serde(default)]
    save_history: Option<bool>,
    #[serde(default)]
    hotkey_translate: Option<String>,
    #[serde(default)]
    hotkey_speak: Option<String>,
    #[serde(default)]
    hotkey_settings: Option<String>,
    #[serde(default)]
    auto_check_update: Option<bool>,
    #[serde(default)]
    actions: Option<Vec<ActionSetting>>,
    #[serde(default)]
    autostart: Option<bool>,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    clear_api_key: Option<bool>,
}

#[derive(Deserialize)]
struct TestTranslationRequest {
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    app_id: Option<String>,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    target_lang: Option<String>,
    #[serde(default)]
    text: Option<String>,
}

// ───────────────────────────── Tauri 命令 ─────────────────────────────

#[tauri::command]
fn get_selection_state(state: State<'_, Arc<CardState>>) -> SelectionState {
    SelectionState {
        text: state.text.lock().unwrap().clone(),
        version: state.version.load(Ordering::SeqCst),
    }
}

#[tauri::command]
fn get_card_rect() -> (i32, i32, i32, i32) {
    (
        CARD_RECT[0].load(Ordering::SeqCst),
        CARD_RECT[1].load(Ordering::SeqCst),
        CARD_RECT[2].load(Ordering::SeqCst),
        CARD_RECT[3].load(Ordering::SeqCst),
    )
}

/// 前端布局变化后上报卡片逻辑尺寸；后端同步窗口大小并保持在屏幕可见范围内
#[cfg(target_os = "windows")]
fn clamp_card_size_to_work_area(
    anchor_x: i32,
    anchor_y: i32,
    width: f64,
    height: f64,
    scale: f64,
) -> (f64, f64) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    let scale = if scale > 0.0 { scale } else { 1.0 };
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: anchor_x, y: anchor_y }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            // position_card 在工作区左右/上下各留 6 逻辑像素
            let avail_w = ((info.rcWork.right - info.rcWork.left) as f64 / scale - 12.0).max(120.0);
            let avail_h = ((info.rcWork.bottom - info.rcWork.top) as f64 / scale - 12.0).max(40.0);
            return (width.min(avail_w), height.min(avail_h));
        }
    }
    (width, height)
}

#[cfg(not(target_os = "windows"))]
fn clamp_card_size_to_work_area(
    _anchor_x: i32,
    _anchor_y: i32,
    width: f64,
    height: f64,
    _scale: f64,
) -> (f64, f64) {
    (width, height)
}

#[tauri::command]
fn resize_card(
    window: WebviewWindow,
    state: State<'_, Arc<CardState>>,
    width: f64,
    height: f64,
) {
    let w = width.clamp(120.0, 1600.0);
    let h = height.clamp(40.0, 1400.0);
    let (ax, ay) = *state.anchor.lock().unwrap();
    let scale = window.scale_factor().unwrap_or(1.0);
    let (w, h) = clamp_card_size_to_work_area(ax, ay, w, h, scale);
    {
        let mut size = state.size_logical.lock().unwrap();
        *size = (w, h);
    }
    debug_log(format!("resize_card {w}x{h}"));
    let _ = window.set_size(LogicalSize::new(w, h));
    if state.visible.load(Ordering::SeqCst) {
        position_card(&window, &state);
    }
}

// ───────────────────────────── 卡片拖动（v2.2） ─────────────────────────────

#[cfg(target_os = "windows")]
fn cursor_screen_pos() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p).ok()?;
        Some((p.x, p.y))
    }
}

#[cfg(target_os = "windows")]
fn clamp_to_virtual_screen(x: i32, y: i32, pw: i32, ph: i32) -> (i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN,
    };
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if vw <= 0 || vh <= 0 {
            return (x, y);
        }
        let nx = x.clamp(vx, (vx + vw - pw).max(vx));
        let ny = y.clamp(vy, (vy + vh - ph).max(vy));
        (nx, ny)
    }
}

/// 在拖动手柄上按下鼠标：记录光标与窗口起点
#[tauri::command]
fn begin_card_drag(_state: State<'_, Arc<CardState>>) -> Result<(), String> {
    if !CARD_VISIBLE.load(Ordering::SeqCst) {
        return Err("卡片未显示".into());
    }
    #[cfg(target_os = "windows")]
    {
        let (cx, cy) = cursor_screen_pos().ok_or_else(|| "无法获取光标位置".to_string())?;
        let wx = CARD_RECT[0].load(Ordering::SeqCst);
        let wy = CARD_RECT[1].load(Ordering::SeqCst);
        *DRAG_ORIGIN.lock().unwrap() = Some((cx, cy, wx, wy));
        debug_log(format!("drag: begin cursor=({cx},{cy}) window=({wx},{wy})"));
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("当前平台不支持拖动".into())
    }
}

/// 鼠标移动：按光标位移移动窗口，并记住手动位置供展开/收起时保持
#[tauri::command]
fn drag_card_move(window: WebviewWindow, state: State<'_, Arc<CardState>>) {
    #[cfg(target_os = "windows")]
    {
        let Some((sx, sy, wx, wy)) = *DRAG_ORIGIN.lock().unwrap() else {
            return;
        };
        let Some((cx, cy)) = cursor_screen_pos() else {
            return;
        };
        let scale = window.scale_factor().unwrap_or(1.0);
        let (lw, lh) = *state.size_logical.lock().unwrap();
        let pw = (lw * scale).round() as i32;
        let ph = (lh * scale).round() as i32;
        let nx0 = wx + (cx - sx);
        let ny0 = wy + (cy - sy);
        let (nx, ny) = clamp_to_virtual_screen(nx0, ny0, pw, ph);
        *state.manual_pos.lock().unwrap() = Some((nx, ny));
        let _ = window.set_position(PhysicalPosition::new(nx, ny));
        CARD_RECT[0].store(nx, Ordering::SeqCst);
        CARD_RECT[1].store(ny, Ordering::SeqCst);
        CARD_RECT[2].store(nx + pw, Ordering::SeqCst);
        CARD_RECT[3].store(ny + ph, Ordering::SeqCst);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, state);
    }
}

/// 松开鼠标：结束拖动，保留当前手动位置
#[tauri::command]
fn end_card_drag(state: State<'_, Arc<CardState>>) {
    *DRAG_ORIGIN.lock().unwrap() = None;
    let pos = *state.manual_pos.lock().unwrap();
    if let Some((x, y)) = pos {
        debug_log(format!("drag: end at ({x},{y})"));
    }
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    selection::set_clipboard_text(&text)
}

#[tauri::command]
fn hide_card(window: WebviewWindow, state: State<'_, Arc<CardState>>) {
    let handle = window.app_handle().clone();
    do_hide(&handle, &state);
}

#[derive(Serialize, Clone)]
struct TranslateProgress {
    done: usize,
    total: usize,
    request_id: Option<String>,
}

#[derive(Serialize, Clone)]
struct TranslateDelta {
    delta: String,
    request_id: Option<String>,
}

#[tauri::command]
async fn translate_text(
    app: AppHandle,
    text: String,
    request_id: Option<String>,
) -> Result<String, String> {
    let app_progress = app.clone();
    let rid_progress = request_id.clone();
    let progress = move |done: usize, total: usize| {
        let _ = app_progress.emit(
            "translate-progress",
            TranslateProgress {
                done,
                total,
                request_id: rid_progress.clone(),
            },
        );
    };
    let app_delta = app.clone();
    let rid_delta = request_id.clone();
    let delta = move |part: &str| {
        let _ = app_delta.emit(
            "translate-delta",
            TranslateDelta {
                delta: part.to_string(),
                request_id: rid_delta.clone(),
            },
        );
    };
    let result = translate::translate_with_progress(&text, &progress, &delta).await?;
    let saved = settings::get();
    if saved.save_history {
        let cfg = settings::provider_config(&saved, &saved.translate_provider);
        let model_label = if !cfg.model.trim().is_empty() {
            cfg.model.trim().to_string()
        } else {
            settings::provider_name(&saved.translate_provider).to_string()
        };
        if let Err(e) = history::add(&text, &result, &saved.target_lang, &model_label) {
            debug_log(format!("history: add failed: {e}"));
        }
    }
    Ok(result)
}

#[derive(Deserialize)]
struct HistoryFavoriteRequest {
    id: String,
    #[serde(default)]
    favorite: Option<bool>,
}

#[tauri::command]
fn get_history() -> HistoryView {
    history::view()
}

#[tauri::command]
fn set_history_favorite(req: HistoryFavoriteRequest) -> Result<HistoryEntry, String> {
    history::set_favorite(&req.id, req.favorite)
}

#[tauri::command]
fn delete_history(id: String) -> Result<(), String> {
    history::delete(&id)
}

#[tauri::command]
fn clear_history() -> Result<usize, String> {
    history::clear_non_favorites()
}

#[tauri::command]
fn clear_translate_cache() -> usize {
    translate::clear_cache()
}

// ───────────────────────────── 自动更新（v2.2） ─────────────────────────────

#[tauri::command]
async fn check_for_update(app: AppHandle) -> Result<updater::UpdateStatus, String> {
    updater::check_update(Some(app)).await
}

#[tauri::command]
async fn download_update(app: AppHandle) -> Result<updater::UpdateStatus, String> {
    updater::download_update(app).await
}

#[tauri::command]
fn install_downloaded_update(app: AppHandle) -> Result<(), String> {
    updater::install_downloaded_update(&app)
}

#[tauri::command]
fn get_update_status() -> Option<updater::UpdateStatus> {
    updater::get_status()
}

#[tauri::command]
fn open_release_page() -> Result<(), String> {
    updater::open_release_page()
}

#[tauri::command]
fn open_provider_url(provider: String) -> Result<(), String> {
    let url = match provider.as_str() {
        "siliconflow" => "https://cloud.siliconflow.cn/account/ak",
        "deepseek" => "https://platform.deepseek.com/api_keys",
        "moonshot" => "https://platform.moonshot.cn/console/api-keys",
        "openai" => "https://platform.openai.com/api-keys",
        "deepl" => "https://www.deepl.com/your-account",
        "baidu" => "https://fanyi-api.baidu.com/choose",
        "youdao" => "https://ai.youdao.com/",
        "azure" => "https://portal.azure.com/",
        "mymemory" => "https://mymemory.translated.net/",
        "googlefree" => "https://translate.google.com/",
        _ => return Err("该平台没有可打开的官方页面".to_string()),
    };
    open::that(url).map_err(|e| format!("打开浏览器失败：{e}"))
}

static SPEECH_CHILD: std::sync::OnceLock<Mutex<Option<std::process::Child>>> = std::sync::OnceLock::new();

fn speech_cell() -> &'static Mutex<Option<std::process::Child>> {
    SPEECH_CHILD.get_or_init(|| Mutex::new(None))
}

/// 用 Windows 自带语音合成（System.Speech / SAPI）朗读选中文字；再次调用会打断上一段
#[tauri::command]
fn speak_text(text: String) -> Result<(), String> {
    let text: String = text.trim().chars().take(3000).collect();
    if text.is_empty() {
        return Err("没有可朗读的文本".into());
    }
    if let Ok(mut guard) = speech_cell().lock() {
        if let Some(mut old) = guard.take() {
            let _ = old.kill();
            let _ = old.wait();
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let escaped = text.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Speak('{escaped}')"
        );
        let ps = std::env::var("SystemRoot")
            .map(|r| format!("{r}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe"))
            .unwrap_or_else(|_| "powershell.exe".to_string());
        let child = Command::new(ps)
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("启动朗读失败：{e}"))?;
        if let Ok(mut guard) = speech_cell().lock() {
            *guard = Some(child);
        }
        debug_log(format!("speak: started, chars={}", text.chars().count()));
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("当前平台不支持朗读".into())
    }
}

#[tauri::command]
fn frontend_log(message: String) {
    debug_log(format!("[ui] {message}"));
}

#[tauri::command]
fn set_pinned(pinned: bool) {
    PINNED.store(pinned, Ordering::SeqCst);
    debug_log(format!("card pinned={pinned}"));
}

#[tauri::command]
fn get_settings() -> SettingsView {
    settings::view(&settings::get())
}

#[tauri::command]
fn save_settings(app: AppHandle, update: SettingsUpdate) -> Result<SettingsView, String> {
    let before = settings::get();
    let mut s = before.clone();

    macro_rules! assign {
        ($field:ident) => {
            if let Some(v) = update.$field {
                s.$field = v;
            }
        };
    }
    assign!(timeout_secs);
    assign!(trigger_drag);
    assign!(trigger_double_click);
    assign!(min_drag_px);
    assign!(blacklist);
    assign!(prefer_uia);
    assign!(theme);
    assign!(card_color);
    assign!(card_scale);
    assign!(card_text_scale);
    assign!(card_width);
    assign!(card_max_height);
    assign!(translate_provider);
    if let Some(configs) = update.provider_configs {
        s.provider_configs = configs;
    }
    if let Some(keys) = update.provider_keys {
        for (id, key) in keys {
            let key = key.trim();
            if !key.is_empty() && settings::TRANSLATE_PROVIDERS.contains(&id.as_str()) {
                s.keys.insert(id, key.to_string());
            }
        }
    }
    if let Some(ids) = update.clear_provider_keys {
        for id in ids {
            s.keys.remove(&id);
        }
    }
    assign!(target_lang);
    assign!(search_engine);
    assign!(glossary);
    assign!(translate_chunk_chars);
    assign!(save_history);
    assign!(hotkey_translate);
    assign!(hotkey_speak);
    assign!(hotkey_settings);
    assign!(auto_check_update);
    assign!(actions);
    assign!(autostart);

    let key_provider = update
        .provider_id
        .clone()
        .unwrap_or_else(|| s.translate_provider.clone());
    if let Some(key) = update.api_key {
        let key = key.trim();
        if !key.is_empty() {
            s.keys.insert(key_provider.clone(), key.to_string());
        }
    }
    if update.clear_api_key.unwrap_or(false) {
        s.keys.remove(&key_provider);
    }

    let saved = settings::persist(s)?;
    hook::apply_settings(&saved);

    let autostart_result = if saved.autostart != before.autostart || saved.autostart {
        settings::apply_autostart(saved.autostart)
    } else {
        Ok(())
    };
    if let Err(e) = &autostart_result {
        debug_log(format!("settings: apply_autostart failed: {e}"));
    }

    let view = settings::view(&saved);
    let _ = app.emit("settings-changed", view.clone());
    autostart_result?;
    Ok(view)
}

#[tauri::command]
async fn test_translation(req: TestTranslationRequest) -> Result<String, String> {
    let text = req
        .text
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| "Hello world, this is a selection card.".to_string());
    translate::translate_with(
        &text,
        req.provider.as_deref(),
        req.api_key.as_deref(),
        req.app_id.as_deref(),
        req.base_url.as_deref(),
        req.model.as_deref(),
        req.target_lang.as_deref(),
    )
    .await
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        exe_path: std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        data_dir: settings::data_dir().to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn open_data_dir() -> Result<(), String> {
    let dir = settings::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败：{e}"))?;
    open::that(&dir).map_err(|e| format!("打开数据目录失败：{e}"))
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    // 同步命令运行在主线程；推迟到下一轮事件循环再创建窗口，避免在命令分发期间重入死锁
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || open_settings_window(&handle));
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn restart_as_admin(app: AppHandle) -> Result<(), String> {
    restart_as_admin_impl(&app)
}

#[tauri::command]
fn open_search(text: String) -> Result<(), String> {
    let query: String = text.trim().chars().take(300).collect();
    if query.is_empty() {
        return Err("没有可搜索的文本".into());
    }
    let engine = settings::get().search_engine;
    let base = match engine.as_str() {
        "baidu" => "https://www.baidu.com/s?wd=",
        "google" => "https://www.google.com/search?q=",
        _ => "https://www.bing.com/search?q=",
    };
    let url = format!("{base}{}", urlencoding::encode(&query));
    open::that(url).map_err(|e| format!("打开浏览器失败：{e}"))
}

// ───────────────────────────── 窗口控制 ─────────────────────────────

#[cfg(target_os = "windows")]
fn raw_hwnd(window: &WebviewWindow) -> Option<windows::Win32::Foundation::HWND> {
    window
        .hwnd()
        .ok()
        .map(|h| windows::Win32::Foundation::HWND(h.0))
}

/// 让卡片窗口成为“不抢焦点、不显示在任务栏 / Alt+Tab”的悬浮工具窗
#[cfg(target_os = "windows")]
fn apply_overlay_style(window: &WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    if let Some(hwnd) = raw_hwnd(window) {
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex = ex | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
        }
    }
}

/// 根据光标位置与卡片大小，把卡片放到光标右下方；靠近屏幕边缘时自动翻转/收拢
fn position_card(window: &WebviewWindow, state: &CardState) {
    let (lw, lh) = {
        let size = state.size_logical.lock().unwrap();
        *size
    };
    let (ax, ay) = {
        let anchor = state.anchor.lock().unwrap();
        *anchor
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let pw = lw * scale;
    let ph = lh * scale;
    let margin = SHADOW_MARGIN * scale;
    let gap_x = 12.0 * scale;
    let gap_y = 16.0 * scale;

    // 用户手动拖动过的卡片：保持手动位置（窗口尺寸变化时只按边界收拢）
    if let Some((mx, my)) = *state.manual_pos.lock().unwrap() {
        let pw_i = pw.round() as i32;
        let ph_i = ph.round() as i32;
        #[cfg(target_os = "windows")]
        let (mx, my) = clamp_to_virtual_screen(mx, my, pw_i, ph_i);
        let _ = window.set_position(PhysicalPosition::new(mx, my));
        CARD_RECT[0].store(mx, Ordering::SeqCst);
        CARD_RECT[1].store(my, Ordering::SeqCst);
        CARD_RECT[2].store(mx + pw_i, Ordering::SeqCst);
        CARD_RECT[3].store(my + ph_i, Ordering::SeqCst);
        debug_log(format!("position_card manual rect=({mx},{my},{},{})", mx + pw_i, my + ph_i));
        return;
    }

    // 让“可见卡片”（不含透明阴影边距）出现在光标右下方 gap 处
    let mut x = ax as f64 + gap_x - margin;
    let mut y = ay as f64 + gap_y - margin;

    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        let monitor = MonitorFromPoint(POINT { x: ax, y: ay }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let rc = info.rcWork;
            let pad = 6.0 * scale;
            let left = rc.left as f64 + pad;
            let right = rc.right as f64 - pad;
            let top = rc.top as f64 + pad;
            let bottom = rc.bottom as f64 - pad;
            if x + pw > right {
                x = right - pw;
            }
            if x < left {
                x = left;
            }
            if y + ph > bottom {
                // 下方放不下时，改放到光标上方
                y = ay as f64 - gap_y - (ph - margin);
            }
            if y < top {
                y = top;
            }
        }
    }

    let x = x.round() as i32;
    let y = y.round() as i32;
    let _ = window.set_position(PhysicalPosition::new(x, y));

    CARD_RECT[0].store(x, Ordering::SeqCst);
    CARD_RECT[1].store(y, Ordering::SeqCst);
    CARD_RECT[2].store(x + pw.round() as i32, Ordering::SeqCst);
    CARD_RECT[3].store(y + ph.round() as i32, Ordering::SeqCst);
    debug_log(format!(
        "position_card auto rect=({}, {}, {}, {}) size={}x{}",
        CARD_RECT[0].load(Ordering::SeqCst),
        CARD_RECT[1].load(Ordering::SeqCst),
        CARD_RECT[2].load(Ordering::SeqCst),
        CARD_RECT[3].load(Ordering::SeqCst),
        pw.round() as i32,
        ph.round() as i32
    ));
}

fn do_show(app: &AppHandle, state: &CardState) {
    let Some(window) = app.get_webview_window(CARD_LABEL) else {
        return;
    };
    let (w, h) = {
        let size = state.size_logical.lock().unwrap();
        *size
    };
    let _ = window.set_size(LogicalSize::new(w, h));
    position_card(&window, state);
    let rect = (
        CARD_RECT[0].load(Ordering::SeqCst),
        CARD_RECT[1].load(Ordering::SeqCst),
        CARD_RECT[2].load(Ordering::SeqCst),
        CARD_RECT[3].load(Ordering::SeqCst),
    );
    debug_log(format!(
        "do_show size={w}x{h} rect={rect:?} anchor={:?}",
        state.anchor.lock().unwrap()
    ));

    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SW_SHOWNOACTIVATE,
        };
        if let Some(hwnd) = raw_hwnd(&window) {
            // SW_SHOWNOACTIVATE 返回的是“之前的可见状态”，不是失败标志
            let _previous_visible = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            // 无激活地把卡片提到置顶窗口带的最上层，避免被其他置顶窗口压住
            let raised = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            debug_log(format!("show card -> raised_to_top={}", raised.is_ok()));
        }
    }
    CARD_VISIBLE.store(true, Ordering::SeqCst);
    state.visible.store(true, Ordering::SeqCst);
}

fn do_hide(app: &AppHandle, state: &CardState) {
    CARD_VISIBLE.store(false, Ordering::SeqCst);
    state.visible.store(false, Ordering::SeqCst);
    PINNED.store(false, Ordering::SeqCst);
    *state.manual_pos.lock().unwrap() = None;
    *DRAG_ORIGIN.lock().unwrap() = None;
    if let Some(window) = app.get_webview_window(CARD_LABEL) {
        #[cfg(target_os = "windows")]
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            if let Some(hwnd) = raw_hwnd(&window) {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = window.hide();
    }
    // 通知前端收起翻译面板，使下次弹出时直接就是折叠后的尺寸，避免先大后小闪一下
    let _ = app.emit("card-hidden", ());
}

fn open_settings_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let result = WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
        .title("划词卡片 · 设置")
        .inner_size(840.0, 680.0)
        .min_inner_size(740.0, 600.0)
        .resizable(true)
        .center()
        .build();
    match result {
        Ok(window) => {
            let _ = window.set_focus();
        }
        Err(e) => debug_log(format!("open_settings failed: {e}")),
    }
}

#[cfg(target_os = "windows")]
fn restart_as_admin_impl(app: &AppHandle) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe().map_err(|e| format!("获取程序路径失败：{e}"))?;
    let exe_wide: Vec<u16> = exe
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let verb: Vec<u16> = "runas\0".encode_utf16().collect();
    let params: Vec<u16> = "--replace-admin\0".encode_utf16().collect();

    let result = unsafe {
        ShellExecuteW(
            HWND(std::ptr::null_mut()),
            PCWSTR(verb.as_ptr()),
            PCWSTR(exe_wide.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR(std::ptr::null()),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize > 32 {
        // 新实例以 --replace-admin 启动（跳过单实例互斥），旧实例稍后退出
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(450));
            app.exit(0);
        });
        Ok(())
    } else {
        Err("已取消管理员授权或启动失败".into())
    }
}

#[cfg(not(target_os = "windows"))]
fn restart_as_admin_impl(_app: &AppHandle) -> Result<(), String> {
    Err("当前平台不支持".into())
}

// ───────────────────────────── 单实例 / 前台进程 ─────────────────────────────

#[cfg(target_os = "windows")]
fn acquire_single_instance() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::GetLastError;
    use windows::Win32::System::Threading::CreateMutexW;
    unsafe {
        match CreateMutexW(None, false, w!("Local\\SelectionCard.SingleInstance.v2")) {
            Ok(handle) => {
                let already = GetLastError().0 == 183; // ERROR_ALREADY_EXISTS
                if already {
                    false
                } else {
                    // HANDLE 本身是 Copy，不会因离开作用域被关闭；进程存活期间互斥体一直有效
                    let _keep_alive = handle;
                    true
                }
            }
            Err(e) => {
                debug_log(format!("single instance mutex failed: {e}"));
                true
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn acquire_single_instance() -> bool {
    true
}

/// 主实例创建命名事件，用于接收“再次启动”的激活请求（如再次双击快捷方式）。
#[cfg(target_os = "windows")]
fn create_activation_event() -> Option<isize> {
    use windows::core::w;
    use windows::Win32::System::Threading::CreateEventW;
    unsafe {
        match CreateEventW(None, false, false, w!("Local\\SelectionCard.Activate.v2")) {
            Ok(handle) => Some(handle.0 as isize),
            Err(e) => {
                debug_log(format!("single instance: create activation event failed: {e}"));
                None
            }
        }
    }
}

/// 第二个实例通知已运行的实例：打开/前置设置窗口，让用户立刻看到反馈。
#[cfg(target_os = "windows")]
fn signal_existing_instance() {
    use windows::core::w;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE};
    unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\SelectionCard.Activate.v2")) {
            Ok(event) => {
                let signaled = SetEvent(event).is_ok();
                let _ = CloseHandle(event);
                debug_log(format!(
                    "single instance: already running, activation signal sent={signaled}"
                ));
            }
            Err(e) => {
                debug_log(format!(
                    "single instance: already running, open activation event failed: {e}"
                ));
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn foreground_process_name() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size).is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..size as usize]);
        std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
    }
}

#[cfg(not(target_os = "windows"))]
fn foreground_process_name() -> Option<String> {
    None
}

/// 自身进程和黑名单中的进程不触发取词
/// 内置自动忽略的进程：Java 运行时用于 Minecraft Java 版（含常见第三方启动器），
/// 以及 Minecraft 基岩版/旧版进程；无需用户手动加入黑名单。
const BUILTIN_IGNORED_PROCESSES: &[&str] = &[
    "java.exe",
    "javaw.exe",
    "minecraft.windows.exe",
    "minecraft.exe",
    "minecraftpreview.windows.exe",
];

fn process_entry_matches_stem(entry: &str, stem: &str) -> bool {
    let entry = entry.trim().to_ascii_lowercase();
    if entry.is_empty() {
        return false;
    }
    entry.strip_suffix(".exe").unwrap_or(&entry) == stem
}

fn is_builtin_ignored_process(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    BUILTIN_IGNORED_PROCESSES
        .iter()
        .any(|entry| process_entry_matches_stem(entry, stem))
}

fn should_ignore_process(name: &str) -> bool {
    let current = settings::get();
    let lower = name.to_ascii_lowercase();
    let own = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    if !own.is_empty() && lower == own {
        return true;
    }
    if is_builtin_ignored_process(name) {
        return true;
    }
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    for entry in &current.blacklist {
        if process_entry_matches_stem(entry, stem) {
            return true;
        }
    }
    false
}

// ───────────────────────────── 取词处理 ─────────────────────────────

#[derive(Serialize, Clone)]
struct AutoActionPayload {
    version: u64,
    action: String,
}

fn process_capture(
    app: &AppHandle,
    state: &CardState,
    x: i32,
    y: i32,
    kind: &str,
    auto_action: Option<&str>,
) {
    if PAUSED.load(Ordering::SeqCst) {
        debug_log(format!("worker: {kind} ignored (paused)"));
        return;
    }
    // 等目标程序完成选区
    std::thread::sleep(Duration::from_millis(55));

    if let Some(proc_name) = foreground_process_name() {
        if should_ignore_process(&proc_name) {
            debug_log(format!("worker: {kind} ignored (blacklisted/exe: {proc_name})"));
            return;
        }
    }

    let cfg = settings::get();
    let mut used_channel = "clipboard";
    let mut raw_opt: Option<String> = None;
    if cfg.prefer_uia {
        let uia_started = std::time::Instant::now();
        match uia::read_selection() {
            Some(selected) => {
                debug_log(format!(
                    "worker: {kind} uia captured {} chars in {} ms",
                    selected.chars().count(),
                    uia_started.elapsed().as_millis()
                ));
                raw_opt = Some(selected);
                used_channel = "uia";
            }
            None => {
                debug_log(format!(
                    "worker: {kind} uia none ({} ms), fallback to clipboard",
                    uia_started.elapsed().as_millis()
                ));
            }
        }
    }
    let raw = match raw_opt {
        Some(text) => text,
        None => match selection::read_selection() {
            Some(text) => text,
            None => {
                debug_log(format!("worker: {kind} read_selection -> None"));
                return;
            }
        },
    };
    let text = raw.trim().to_string();
    debug_log(format!(
        "worker: {kind} captured via {used_channel} {} chars",
        text.chars().count()
    ));
    if text.is_empty() {
        return;
    }

    PINNED.store(false, Ordering::SeqCst);
    *state.manual_pos.lock().unwrap() = None;
    *DRAG_ORIGIN.lock().unwrap() = None;
    let version = state.version.fetch_add(1, Ordering::SeqCst) + 1;
    *state.text.lock().unwrap() = text.clone();
    *state.anchor.lock().unwrap() = (x, y);
    let _ = app.emit("selection", SelectionPayload { text, version });
    do_show(app, state);
    if let Some(action) = auto_action {
        debug_log(format!("worker: auto action={action} version={version}"));
        let _ = app.emit(
            "auto-action",
            AutoActionPayload {
                version,
                action: action.to_string(),
            },
        );
    }
}

// ───────────────────────────── 托盘 ─────────────────────────────

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let hint = MenuItem::with_id(app, "hint", "拖选或双击选中文字唤出卡片", false, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "设置…", true, None::<&str>)?;
    let update_item = MenuItem::with_id(app, "check_update", "检查更新…", true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pause", "暂停 / 恢复划词", true, None::<&str>)?;
    let admin_item = MenuItem::with_id(app, "admin", "以管理员身份重启", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出划词卡片", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&hint, &settings_item, &update_item, &pause_item, &admin_item, &quit],
    )?;

    let mut builder = TrayIconBuilder::with_id("selection-card-tray")
        .tooltip("划词卡片 · 拖选或双击文字唤出")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            if event.id() == "quit" {
                app.exit(0);
            } else if event.id() == "settings" {
                open_settings_window(app);
            } else if event.id() == "check_update" {
                open_settings_window(app);
                let _ = app.emit("open-settings-tab", "about");
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = updater::check_update(Some(handle)).await {
                        debug_log(format!("update: manual check failed: {e}"));
                    }
                });
            } else if event.id() == "pause" {
                let now = !PAUSED.load(Ordering::SeqCst);
                PAUSED.store(now, Ordering::SeqCst);
                debug_log(format!("tray: paused={now}"));
                let _ = app.emit("pause-changed", now);
            } else if event.id() == "admin" {
                if let Err(e) = restart_as_admin_impl(app) {
                    debug_log(format!("restart_as_admin failed: {e}"));
                }
            }
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                debug_log("tray: left click -> open settings");
                open_settings_window(tray.app_handle());
            }
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                debug_log("tray: left double click -> open settings");
                open_settings_window(tray.app_handle());
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

// ───────────────────────────── 入口 ─────────────────────────────

pub fn run() {
    // 单实例：以管理员身份重启的实例带 --replace-admin，跳过互斥检查
    let replace_admin = std::env::args().any(|a| a == "--replace-admin");
    let mut activation_event: Option<isize> = None;
    if !replace_admin {
        if !acquire_single_instance() {
            // 再次双击桌面/开始菜单快捷方式时，不再静默退出：通知已运行的实例打开设置窗口
            #[cfg(target_os = "windows")]
            signal_existing_instance();
            #[cfg(not(target_os = "windows"))]
            debug_log("single instance: already running, exiting");
            return;
        }
        #[cfg(target_os = "windows")]
        {
            activation_event = create_activation_event();
        }
    }

    let initial: Settings = settings::init();
    history::init();
    hook::apply_settings(&initial);
    if initial.autostart {
        if let Err(e) = settings::apply_autostart(true) {
            debug_log(format!("settings: refresh autostart failed: {e}"));
        }
    }

    let state = Arc::new(CardState::new());
    let state_for_worker = state.clone();

    tauri::Builder::default()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            get_selection_state,
            get_card_rect,
            resize_card,
            begin_card_drag,
            drag_card_move,
            end_card_drag,
            copy_text,
            hide_card,
            translate_text,
            clear_translate_cache,
            check_for_update,
            download_update,
            install_downloaded_update,
            get_update_status,
            open_release_page,
            open_provider_url,
            get_history,
            set_history_favorite,
            delete_history,
            clear_history,
            speak_text,
            open_search,
            frontend_log,
            set_pinned,
            get_settings,
            save_settings,
            test_translation,
            get_app_info,
            open_data_dir,
            open_settings,
            quit_app,
            restart_as_admin
        ])
        .setup(move |app| {
            // 1. 创建卡片窗口：透明、无边框、置顶、不占任务栏、初始隐藏
            let window = WebviewWindowBuilder::new(app, CARD_LABEL, WebviewUrl::App("index.html".into()))
                .title("划词卡片")
                .inner_size(420.0, 90.0)
                .resizable(false)
                .maximizable(false)
                .minimizable(false)
                .closable(false)
                .decorations(false)
                .transparent(true)
                .always_on_top(true)
                .skip_taskbar(true)
                .shadow(false)
                .visible(false)
                .focused(false)
                .build()?;

            #[cfg(target_os = "windows")]
            apply_overlay_style(&window);
            debug_log(format!(
                "window created: hwnd={:?} scale={:?}",
                window.hwnd().map(|h| h.0 as usize),
                window.scale_factor()
            ));

            // 2. 托盘图标
            setup_tray(app)?;

            // 2.5 监听二次启动激活请求：再次双击快捷方式时打开/前置设置窗口
            #[cfg(target_os = "windows")]
            if let Some(raw_handle) = activation_event {
                let app_for_activate = app.handle().clone();
                let _ = std::thread::Builder::new()
                    .name("single-instance-activate".into())
                    .spawn(move || {
                        use windows::Win32::Foundation::HANDLE;
                        use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
                        let handle = HANDLE(raw_handle as *mut std::ffi::c_void);
                        loop {
                            let wait = unsafe { WaitForSingleObject(handle, INFINITE) };
                            if wait.0 != 0 {
                                break;
                            }
                            debug_log("single instance: activation event received, opening settings");
                            let handle_on_main = app_for_activate.clone();
                            let _ = app_for_activate.run_on_main_thread(move || {
                                open_settings_window(&handle_on_main);
                            });
                        }
                    });
            }

            // 3. 鼠标 + 键盘钩子与处理线程
            let (tx, rx) = std::sync::mpsc::channel::<hook::HookEvent>();
            hook::spawn_mouse_hook(tx);

            let app_handle = app.handle().clone();
            std::thread::Builder::new()
                .name("selection-worker".into())
                .spawn(move || {
                    for event in rx {
                        match event {
                            hook::HookEvent::DragSelect { x, y } => {
                                debug_log(format!("worker: DragSelect at {x},{y}"));
                                process_capture(&app_handle, &state_for_worker, x, y, "DragSelect", None);
                            }
                            hook::HookEvent::DoubleClickSelect { x, y } => {
                                debug_log(format!("worker: DoubleClickSelect at {x},{y}"));
                                process_capture(&app_handle, &state_for_worker, x, y, "DoubleClick", None);
                            }
                            hook::HookEvent::HotkeyTranslate => {
                                let (x, y) = cursor_screen_pos().unwrap_or((0, 0));
                                debug_log(format!("worker: HotkeyTranslate at {x},{y}"));
                                process_capture(&app_handle, &state_for_worker, x, y, "Hotkey", Some("translate"));
                            }
                            hook::HookEvent::HotkeySpeak => {
                                let (x, y) = cursor_screen_pos().unwrap_or((0, 0));
                                debug_log(format!("worker: HotkeySpeak at {x},{y}"));
                                process_capture(&app_handle, &state_for_worker, x, y, "Hotkey", Some("speak"));
                            }
                            hook::HookEvent::HotkeySettings => {
                                debug_log("worker: HotkeySettings");
                                let handle_on_main = app_handle.clone();
                                let _ = app_handle.run_on_main_thread(move || {
                                    open_settings_window(&handle_on_main);
                                });
                            }
                            hook::HookEvent::Hide { force } => {
                                if force || !PINNED.load(Ordering::SeqCst) {
                                    debug_log(format!("worker: Hide force={force}"));
                                    do_hide(&app_handle, &state_for_worker);
                                } else {
                                    debug_log("worker: Hide ignored (pinned)");
                                }
                            }
                            hook::HookEvent::Trace(message) => {
                                debug_log(message);
                            }
                        }
                    }
                })
                .expect("failed to spawn selection-worker thread");

            // 支持 `SelectionCard.exe --settings` 直接打开设置窗口
            if std::env::args().any(|a| a == "--settings") {
                open_settings_window(app.handle());
            }

            // 4. 启动后自动检查更新（v2.2）
            let disable_check = std::env::var("SELECTION_CARD_DISABLE_UPDATE_CHECK").map(|v| v == "1").unwrap_or(false);
            if !disable_check && settings::get().auto_check_update {
                let update_handle = app.handle().clone();
                std::thread::Builder::new()
                    .name("auto-update-check".into())
                    .spawn(move || {
                        std::thread::sleep(Duration::from_secs(6));
                        let handle = update_handle;
                        tauri::async_runtime::spawn(async move {
                            match updater::check_update(Some(handle)).await {
                                Ok(st) => debug_log(format!(
                                    "update: auto check done available={} latest={:?}",
                                    st.available, st.latest_version
                                )),
                                Err(e) => debug_log(format!("update: auto check failed: {e}")),
                            }
                        });
                    })
                    .ok();
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod process_ignore_tests {
    use super::*;

    #[test]
    fn minecraft_runtime_processes_are_ignored_automatically() {
        for name in [
            "javaw.exe",
            "java.exe",
            "JAVA.EXE",
            "Minecraft.Windows.exe",
            "Minecraft.exe",
            "MinecraftPreview.Windows.exe",
        ] {
            assert!(is_builtin_ignored_process(name), "{name} should be ignored");
        }
    }

    #[test]
    fn regular_text_apps_are_not_builtin_ignored() {
        for name in ["chrome.exe", "WINWORD.EXE", "notepad.exe", "Code.exe", "myjava.exe"] {
            assert!(!is_builtin_ignored_process(name), "{name} should not be ignored");
        }
    }
}
