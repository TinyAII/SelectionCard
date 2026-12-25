//! 设置与密钥存储（v2）。
//!
//! - 普通设置：`%APPDATA%\SelectionCard\settings.json`
//! - API Key：Windows DPAPI 加密后写入 `%APPDATA%\SelectionCard\secret.dat`，不落明文
//! - 首次启动自动迁移 v1 的 `config.json`（读取后清空其中的 api_key）
//! - 可用环境变量 `SELECTION_CARD_DATA_DIR` 覆盖数据目录（测试用）
//! - 环境变量 `SILICONFLOW_API_KEY` / `SILICONFLOW_MODEL` 可临时覆盖密钥/模型

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use serde::{Deserialize, Serialize};

pub const DEFAULT_BASE_URL: &str = "https://api.siliconflow.cn/v1";
pub const DEFAULT_MODEL: &str = "tencent/Hunyuan-MT-7B";
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;
pub const KNOWN_ACTIONS: [&str; 4] = ["copy", "translate", "search", "speak"];
/// 内置翻译平台（siliconflow 为原先的免费混元翻译，保持默认）
pub const TRANSLATE_PROVIDERS: [&str; 11] = [
    "siliconflow",
    "deepseek",
    "moonshot",
    "openai",
    "custom",
    "deepl",
    "baidu",
    "youdao",
    "azure",
    "mymemory",
    "googlefree",
];
pub const THEMES: [&str; 3] = ["system", "light", "dark"];
/// 卡片/设置页配色：mono = 经典黑白（默认），blue = 蓝色渐变
pub const CARD_COLORS: [&str; 2] = ["mono", "blue"];
pub const CARD_SCALE_MIN: u16 = 85;
pub const CARD_SCALE_MAX: u16 = 115;
pub const CARD_TEXT_SCALE_MIN: u16 = 90;
pub const CARD_TEXT_SCALE_MAX: u16 = 160;
pub const CARD_WIDTH_MIN: u16 = 280;
pub const CARD_WIDTH_MAX: u16 = 520;
pub const CARD_MAX_HEIGHT_MIN: u16 = 120;
pub const CARD_MAX_HEIGHT_MAX: u16 = 420;
pub const TARGET_LANGS: [&str; 9] = ["auto", "zh", "en", "ja", "ko", "fr", "de", "es", "ru"];
pub const SEARCH_ENGINES: [&str; 3] = ["bing", "baidu", "google"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionSetting {
    pub id: String,
    pub enabled: bool,
}

/// 单个翻译平台的非敏感配置（密钥另外保存在 DPAPI 加密的 secret.dat 中）
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct ProviderConfig {
    pub base_url: String,
    pub model: String,
    /// 百度/有道的 AppID(应用 ID)，Azure 的区域 Region，其余平台为空
    pub app_id: String,
}

pub fn default_provider_config(id: &str) -> ProviderConfig {
    let (base_url, model) = match id {
        "siliconflow" => (DEFAULT_BASE_URL, DEFAULT_MODEL),
        "deepseek" => ("https://api.deepseek.com/v1", "deepseek-chat"),
        "moonshot" => ("https://api.moonshot.cn/v1", "moonshot-v1-8k"),
        "openai" => ("https://api.openai.com/v1", "gpt-4o-mini"),
        "custom" => ("", "gpt-4o-mini"),
        _ => ("", ""),
    };
    ProviderConfig {
        base_url: base_url.to_string(),
        model: model.to_string(),
        app_id: String::new(),
    }
}

pub fn provider_name(id: &str) -> &'static str {
    match id {
        "siliconflow" => "硅基流动",
        "deepseek" => "DeepSeek",
        "moonshot" => "Kimi (Moonshot)",
        "openai" => "OpenAI",
        "custom" => "自定义 OpenAI 兼容",
        "deepl" => "DeepL",
        "baidu" => "百度翻译",
        "youdao" => "有道翻译",
        "azure" => "微软翻译",
        "mymemory" => "MyMemory",
        "googlefree" => "谷歌翻译",
        _ => "翻译平台",
    }
}

/// 平台是否需要密钥（自定义 OpenAI 兼容允许自建无鉴权服务，不强制）
pub fn provider_requires_key(id: &str) -> bool {
    matches!(
        id,
        "siliconflow" | "deepseek" | "moonshot" | "openai" | "deepl" | "baidu" | "youdao" | "azure"
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 各平台密钥（内存中明文，落盘前经 DPAPI 加密）；绝不直接序列化进 settings.json
    #[serde(skip)]
    pub keys: BTreeMap<String, String>,
    /// 环境变量 SILICONFLOW_API_KEY 临时覆盖（不写回 secret.dat）
    #[serde(skip)]
    pub env_siliconflow_key: Option<String>,

    /// 旧版单平台字段：保留用于迁移与向后兼容，始终镜像 siliconflow 配置
    pub base_url: String,
    pub model: String,
    pub timeout_secs: u64,

    pub trigger_drag: bool,
    pub trigger_double_click: bool,
    pub min_drag_px: u32,
    pub blacklist: Vec<String>,
    /// 优先用 UI Automation 直接读取选区，失败再回退到剪贴板 Ctrl+C
    pub prefer_uia: bool,

    pub theme: String,
    /// 卡片配色：mono（经典黑白，默认）/ blue（蓝色渐变）
    pub card_color: String,
    /// 卡片整体缩放百分比（85–115，默认 100）
    pub card_scale: u16,
    /// 卡片文字缩放百分比（90–160，默认 100）；叠加在整体大小上，只影响文字
    pub card_text_scale: u16,
    /// 展开后的翻译面板宽度（280–520 逻辑像素，默认 380）
    pub card_width: u16,
    /// 译文显示区域的最大高度（120–420 逻辑像素，默认 200）；超出后卡片内部滚动
    pub card_max_height: u16,
    /// 当前使用的翻译平台（默认 siliconflow，即原先的免费混元翻译）
    pub translate_provider: String,
    /// 各内置平台的非敏感配置（接口地址、模型、AppID/Region）
    pub provider_configs: BTreeMap<String, ProviderConfig>,
    pub target_lang: String,
    pub search_engine: String,
    /// 术语表：每行一条“原文=译文”或“原文=>译文”
    pub glossary: Vec<String>,
    /// 单次请求的分段字数上限；0 表示不限制（整篇一次提交），总字数始终不设上限
    pub translate_chunk_chars: u32,
    /// 是否把翻译结果保存到本机历史记录
    pub save_history: bool,

    /// 全局快捷键（留空禁用），如 "Ctrl+Alt+T"
    pub hotkey_translate: String,
    pub hotkey_speak: String,
    pub hotkey_settings: String,
    /// 启动后自动检查更新
    pub auto_check_update: bool,

    pub actions: Vec<ActionSetting>,
    pub autostart: bool,
}

fn default_actions() -> Vec<ActionSetting> {
    KNOWN_ACTIONS
        .iter()
        .map(|id| ActionSetting {
            id: (*id).to_string(),
            enabled: true,
        })
        .collect()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keys: BTreeMap::new(),
            env_siliconflow_key: None,
            base_url: DEFAULT_BASE_URL.to_string(),
            model: DEFAULT_MODEL.to_string(),
            timeout_secs: DEFAULT_TIMEOUT_SECS,
            trigger_drag: true,
            trigger_double_click: true,
            min_drag_px: 5,
            blacklist: Vec::new(),
            prefer_uia: true,
            theme: "system".to_string(),
            card_color: "mono".to_string(),
            card_scale: 100,
            card_text_scale: 100,
            card_width: 380,
            card_max_height: 200,
            translate_provider: "siliconflow".to_string(),
            provider_configs: BTreeMap::new(),
            target_lang: "auto".to_string(),
            search_engine: "bing".to_string(),
            glossary: Vec::new(),
            translate_chunk_chars: 0,
            save_history: true,
            hotkey_translate: "Ctrl+Alt+F9".to_string(),
            hotkey_speak: "Ctrl+Alt+F10".to_string(),
            hotkey_settings: "Ctrl+Alt+F11".to_string(),
            auto_check_update: true,
            actions: default_actions(),
            autostart: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderView {
    pub base_url: String,
    pub model: String,
    pub app_id: String,
    pub api_key_configured: bool,
    pub api_key_hint: String,
}

/// 返回给前端的设置视图：不包含完整 API Key
#[derive(Debug, Clone, Serialize)]
pub struct SettingsView {
    pub base_url: String,
    pub model: String,
    pub timeout_secs: u64,
    pub trigger_drag: bool,
    pub trigger_double_click: bool,
    pub min_drag_px: u32,
    pub blacklist: Vec<String>,
    pub prefer_uia: bool,
    pub theme: String,
    pub card_color: String,
    pub card_scale: u16,
    pub card_text_scale: u16,
    pub card_width: u16,
    pub card_max_height: u16,
    pub translate_provider: String,
    pub providers: BTreeMap<String, ProviderView>,
    pub target_lang: String,
    pub search_engine: String,
    pub glossary: Vec<String>,
    pub translate_chunk_chars: u32,
    pub save_history: bool,
    pub hotkey_translate: String,
    pub hotkey_speak: String,
    pub hotkey_settings: String,
    pub auto_check_update: bool,
    pub actions: Vec<ActionSetting>,
    pub autostart: bool,
    pub api_key_configured: bool,
    pub api_key_hint: String,
    pub data_dir: String,
}

static SETTINGS: OnceLock<RwLock<Settings>> = OnceLock::new();

fn cell() -> &'static RwLock<Settings> {
    SETTINGS.get_or_init(|| RwLock::new(Settings::default()))
}

pub fn get() -> Settings {
    cell().read().unwrap().clone()
}

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("SELECTION_CARD_DATA_DIR") {
        let dir = dir.trim();
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let appdata = appdata.trim();
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("SelectionCard");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".selection-card")
}

/// 读取指定平台的密钥（硅基流动支持环境变量临时覆盖）
pub fn key_for(s: &Settings, provider: &str) -> String {
    if provider == "siliconflow" {
        if let Some(key) = s.env_siliconflow_key.as_ref() {
            if !key.trim().is_empty() {
                return key.trim().to_string();
            }
        }
    }
    s.keys.get(provider).map(|k| k.trim().to_string()).unwrap_or_default()
}

/// 读取指定平台配置；未保存过时返回内置默认值
pub fn provider_config(s: &Settings, provider: &str) -> ProviderConfig {
    let mut cfg = s
        .provider_configs
        .get(provider)
        .cloned()
        .unwrap_or_else(|| default_provider_config(provider));
    if provider == "siliconflow" {
        // 兼容直接修改旧版 base_url/model 的调用方
        if cfg.base_url.trim().is_empty() && !s.base_url.trim().is_empty() {
            cfg.base_url = s.base_url.clone();
        }
        if cfg.model.trim().is_empty() && !s.model.trim().is_empty() {
            cfg.model = s.model.clone();
        }
    }
    cfg
}

fn key_hint(key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        return String::new();
    }
    let tail: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("已保存（尾号 {tail}）")
}

pub fn view(s: &Settings) -> SettingsView {
    let mut providers = BTreeMap::new();
    for id in TRANSLATE_PROVIDERS {
        let cfg = provider_config(s, id);
        let key = key_for(s, id);
        providers.insert(
            id.to_string(),
            ProviderView {
                base_url: cfg.base_url,
                model: cfg.model,
                app_id: cfg.app_id,
                api_key_configured: !key.is_empty(),
                api_key_hint: key_hint(&key),
            },
        );
    }
    let active = if TRANSLATE_PROVIDERS.contains(&s.translate_provider.as_str()) {
        s.translate_provider.as_str()
    } else {
        "siliconflow"
    };
    let active_cfg = provider_config(s, active);
    let active_key = key_for(s, active);
    SettingsView {
        base_url: active_cfg.base_url.clone(),
        model: active_cfg.model.clone(),
        timeout_secs: s.timeout_secs,
        trigger_drag: s.trigger_drag,
        trigger_double_click: s.trigger_double_click,
        min_drag_px: s.min_drag_px,
        blacklist: s.blacklist.clone(),
        prefer_uia: s.prefer_uia,
        theme: s.theme.clone(),
        card_color: s.card_color.clone(),
        card_scale: s.card_scale,
        card_text_scale: s.card_text_scale,
        card_width: s.card_width,
        card_max_height: s.card_max_height,
        translate_provider: active.to_string(),
        providers,
        target_lang: s.target_lang.clone(),
        search_engine: s.search_engine.clone(),
        glossary: s.glossary.clone(),
        translate_chunk_chars: s.translate_chunk_chars,
        save_history: s.save_history,
        hotkey_translate: s.hotkey_translate.clone(),
        hotkey_speak: s.hotkey_speak.clone(),
        hotkey_settings: s.hotkey_settings.clone(),
        auto_check_update: s.auto_check_update,
        actions: s.actions.clone(),
        autostart: s.autostart,
        api_key_configured: !active_key.is_empty(),
        api_key_hint: key_hint(&active_key),
        data_dir: data_dir().to_string_lossy().to_string(),
    }
}

fn normalize(s: &mut Settings) {
    s.keys.retain(|id, key| {
        let key = key.trim();
        !key.is_empty() && TRANSLATE_PROVIDERS.contains(&id.as_str())
    });
    for key in s.keys.values_mut() {
        *key = key.trim().to_string();
    }
    if s.translate_provider.trim().is_empty() {
        s.translate_provider = "siliconflow".to_string();
    } else {
        s.translate_provider = s.translate_provider.trim().to_string();
    }
    if !TRANSLATE_PROVIDERS.contains(&s.translate_provider.as_str()) {
        s.translate_provider = "siliconflow".to_string();
    }

    // 旧版单平台字段迁移为 siliconflow 的平台配置
    let legacy_base = s.base_url.trim().trim_end_matches('/').to_string();
    let legacy_model = s.model.trim().to_string();
    s.provider_configs.retain(|id, _| TRANSLATE_PROVIDERS.contains(&id.as_str()));
    let sf = s
        .provider_configs
        .entry("siliconflow".to_string())
        .or_insert_with(|| ProviderConfig {
            base_url: if legacy_base.is_empty() { DEFAULT_BASE_URL.to_string() } else { legacy_base.clone() },
            model: if legacy_model.is_empty() { DEFAULT_MODEL.to_string() } else { legacy_model.clone() },
            app_id: String::new(),
        });
    let _ = sf;
    for id in TRANSLATE_PROVIDERS {
        if let Some(cfg) = s.provider_configs.get_mut(id) {
            let def = default_provider_config(id);
            cfg.base_url = cfg.base_url.trim().trim_end_matches('/').to_string();
            cfg.model = cfg.model.trim().to_string();
            cfg.app_id = cfg.app_id.trim().to_string();
            if cfg.base_url.is_empty() && id != "custom" {
                cfg.base_url = def.base_url;
            }
            if cfg.model.is_empty() {
                cfg.model = def.model;
            }
        }
    }
    // 保持旧字段与 siliconflow 配置一致（历史版本/测试仍可读取）
    if let Some(sf) = s.provider_configs.get("siliconflow") {
        s.base_url = sf.base_url.clone();
        s.model = sf.model.clone();
    }
    s.timeout_secs = s.timeout_secs.clamp(5, 180);
    s.min_drag_px = s.min_drag_px.clamp(2, 40);
    s.hotkey_translate = s.hotkey_translate.trim().to_string();
    s.hotkey_speak = s.hotkey_speak.trim().to_string();
    s.hotkey_settings = s.hotkey_settings.trim().to_string();

    if !THEMES.contains(&s.theme.as_str()) {
        s.theme = "system".to_string();
    }
    if !CARD_COLORS.contains(&s.card_color.as_str()) {
        s.card_color = "mono".to_string();
    }
    s.card_scale = s.card_scale.clamp(CARD_SCALE_MIN, CARD_SCALE_MAX);
    s.card_text_scale = s
        .card_text_scale
        .clamp(CARD_TEXT_SCALE_MIN, CARD_TEXT_SCALE_MAX);
    s.card_width = s.card_width.clamp(CARD_WIDTH_MIN, CARD_WIDTH_MAX);
    s.card_max_height = s.card_max_height.clamp(CARD_MAX_HEIGHT_MIN, CARD_MAX_HEIGHT_MAX);
    if !TARGET_LANGS.contains(&s.target_lang.as_str()) {
        s.target_lang = "auto".to_string();
    }
    if !SEARCH_ENGINES.contains(&s.search_engine.as_str()) {
        s.search_engine = "bing".to_string();
    }

    // 黑名单：去空白、转小写、去重
    let mut black = Vec::new();
    for item in &s.blacklist {
        let v = item.trim().to_ascii_lowercase();
        if !v.is_empty() && !black.contains(&v) {
            black.push(v);
        }
    }
    s.blacklist = black;

    // 术语表：逐行去空白、去重
    let mut glossary = Vec::new();
    for item in &s.glossary {
        let v = item.trim().to_string();
        if !v.is_empty() && !glossary.contains(&v) && glossary.len() < 300 {
            glossary.push(v);
        }
    }
    s.glossary = glossary;

    // 动作：只保留已知 id，去重，并补齐缺失项（默认启用）
    let mut actions: Vec<ActionSetting> = Vec::new();
    for a in &s.actions {
        if KNOWN_ACTIONS.contains(&a.id.as_str()) && !actions.iter().any(|x| x.id == a.id) {
            actions.push(ActionSetting {
                id: a.id.clone(),
                enabled: a.enabled,
            });
        }
    }
    for id in KNOWN_ACTIONS {
        if !actions.iter().any(|x| x.id == id) {
            actions.push(ActionSetting {
                id: id.to_string(),
                enabled: true,
            });
        }
    }
    s.actions = actions;
}

fn write_settings_file(s: &Settings) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败（{}）：{e}", dir.display()))?;
    let json = serde_json::to_string_pretty(s).map_err(|e| format!("序列化设置失败：{e}"))?;
    std::fs::write(dir.join("settings.json"), json).map_err(|e| format!("写入设置失败：{e}"))
}

fn write_secret(s: &Settings) -> Result<(), String> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败：{e}"))?;
    let path = dir.join("secret.dat");
    if s.keys.is_empty() {
        let _ = std::fs::remove_file(path);
        return Ok(());
    }
    let payload = serde_json::to_vec(&s.keys).map_err(|e| format!("序列化密钥失败：{e}"))?;
    let cipher = dpapi::protect(&payload)?;
    std::fs::write(&path, cipher).map_err(|e| format!("写入加密密钥失败：{e}"))
}

fn read_secrets() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = data_dir().join("secret.dat");
    let Ok(cipher) = std::fs::read(path) else {
        return out;
    };
    if cipher.is_empty() {
        return out;
    }
    match dpapi::unprotect(&cipher) {
        Ok(plain) => {
            // 新格式：JSON map（provider -> key）；旧格式：单个明文硅基流动 Key
            if let Ok(map) = serde_json::from_str::<BTreeMap<String, String>>(&plain) {
                for (id, key) in map {
                    let key = key.trim().to_string();
                    if !key.is_empty() && TRANSLATE_PROVIDERS.contains(&id.as_str()) {
                        out.insert(id, key);
                    }
                }
            } else {
                let key = plain.trim().to_string();
                if !key.is_empty() {
                    out.insert("siliconflow".to_string(), key);
                }
            }
        }
        Err(e) => {
            crate::debug_log(format!("settings: secret.dat 解密失败：{e}"));
        }
    }
    out
}

/// v1 旧配置结构，仅用于迁移
#[derive(Deserialize, Default)]
struct LegacyConfig {
    #[serde(default)]
    api_key: String,
    #[serde(default)]
    base_url: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    timeout_secs: u64,
}

fn legacy_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(explicit) = std::env::var("SELECTION_CARD_CONFIG") {
        let p = explicit.trim();
        if !p.is_empty() {
            out.push(PathBuf::from(p));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join("config.json"));
        }
    }
    out.push(data_dir().join("config.json"));
    if let Ok(cwd) = std::env::current_dir() {
        out.push(cwd.join("config.json"));
    }
    out
}

/// 把旧配置里的 api_key 清空（其余字段保留），避免磁盘上残留明文密钥
fn strip_legacy_key(path: &PathBuf) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    if let Some(obj) = value.as_object_mut() {
        let had_key = obj
            .get("api_key")
            .and_then(|v| v.as_str())
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        if had_key {
            obj.insert("api_key".to_string(), serde_json::Value::String(String::new()));
            if let Ok(pretty) = serde_json::to_string_pretty(&value) {
                let _ = std::fs::write(path, pretty);
                crate::debug_log(format!("settings: 已迁移并清空旧配置中的明文 api_key（{}）", path.display()));
            }
        }
    }
}

/// 进程启动时调用一次：加载设置、迁移旧配置、应用环境变量覆盖
pub fn init() -> Settings {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);

    let settings_path = dir.join("settings.json");
    let existed = settings_path.is_file();
    let mut s = if existed {
        match std::fs::read_to_string(&settings_path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Settings>(&t).map_err(|e| e.to_string()))
        {
            Ok(v) => v,
            Err(e) => {
                crate::debug_log(format!("settings: settings.json 读取失败，使用默认值：{e}"));
                Settings::default()
            }
        }
    } else {
        Settings::default()
    };

    // 1. 加密存储的密钥（支持旧版单 Key 与新版本多平台密钥 map）
    s.keys = read_secrets();

    // 2. 从 v1 的 config.json 迁移
    if !s.keys.contains_key("siliconflow") {
        for path in legacy_candidates() {
            if !path.is_file() {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(legacy) = serde_json::from_str::<LegacyConfig>(&text) else {
                continue;
            };
            if legacy.api_key.trim().is_empty() {
                continue;
            }
            crate::debug_log(format!("settings: 迁移旧配置 {}", path.display()));
            s.keys.insert("siliconflow".to_string(), legacy.api_key.trim().to_string());
            if !existed {
                if !legacy.base_url.trim().is_empty() {
                    s.base_url = legacy.base_url.trim().to_string();
                }
                if !legacy.model.trim().is_empty() {
                    s.model = legacy.model.trim().to_string();
                }
                if legacy.timeout_secs > 0 {
                    s.timeout_secs = legacy.timeout_secs;
                }
                let mut cfg = default_provider_config("siliconflow");
                if !s.base_url.trim().is_empty() {
                    cfg.base_url = s.base_url.clone();
                }
                if !s.model.trim().is_empty() {
                    cfg.model = s.model.clone();
                }
                s.provider_configs.insert("siliconflow".to_string(), cfg);
            }
            normalize(&mut s);
            if let Err(e) = write_settings_file(&s).and_then(|_| write_secret(&s)) {
                crate::debug_log(format!("settings: 迁移保存失败：{e}"));
            } else {
                strip_legacy_key(&path);
            }
            break;
        }
    }

    // 3. 环境变量临时覆盖（不写回 secret.dat）
    if let Ok(key) = std::env::var("SILICONFLOW_API_KEY") {
        let key = key.trim();
        if !key.is_empty() {
            s.env_siliconflow_key = Some(key.to_string());
        }
    }
    if let Ok(model) = std::env::var("SILICONFLOW_MODEL") {
        let model = model.trim();
        if !model.is_empty() {
            let cfg = s
                .provider_configs
                .entry("siliconflow".to_string())
                .or_insert_with(|| default_provider_config("siliconflow"));
            cfg.model = model.to_string();
            s.model = model.to_string();
        }
    }

    normalize(&mut s);

    // 首次启动，或旧版本 settings.json 缺少新字段 / 迁移后动作列表发生变化时，回写规范化后的设置
    let need_write = !existed
        || !settings_path.is_file()
        || serde_json::to_string_pretty(&s)
            .ok()
            .map(|normalized| std::fs::read_to_string(&settings_path).map(|old| old != normalized).unwrap_or(true))
            .unwrap_or(false);
    if need_write {
        if let Err(e) = write_settings_file(&s) {
            crate::debug_log(format!("settings: 写入规范化设置失败：{e}"));
        }
    }

    *cell().write().unwrap() = s.clone();
    s
}

/// 校验、落盘并更新内存中的设置；返回规范化后的设置
pub fn persist(mut new_settings: Settings) -> Result<Settings, String> {
    normalize(&mut new_settings);
    write_settings_file(&new_settings)?;
    write_secret(&new_settings)?;
    *cell().write().unwrap() = new_settings.clone();
    Ok(new_settings)
}

// ───────────────────────────── 开机自启 ─────────────────────────────

#[cfg(target_os = "windows")]
pub fn apply_autostart(enabled: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = std::env::current_exe().map_err(|e| format!("获取程序路径失败：{e}"))?;
    let mut cmd = std::process::Command::new("reg");
    if enabled {
        let value = format!("\"{}\"", exe.display());
        cmd.args([
            "add",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "SelectionCard",
            "/t",
            "REG_SZ",
            "/d",
            &value,
            "/f",
        ]);
    } else {
        cmd.args([
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "SelectionCard",
            "/f",
        ]);
    }
    let status = cmd
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("写入开机自启设置失败：{e}"))?;
    if enabled && !status.success() {
        return Err(format!("设置开机自启失败（reg 退出码 {:?}）", status.code()));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn apply_autostart(_enabled: bool) -> Result<(), String> {
    Err("当前平台不支持开机自启".into())
}

// ───────────────────────────── DPAPI ─────────────────────────────

#[cfg(target_os = "windows")]
mod dpapi {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    fn take_blob(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let out = if blob.pbData.is_null() || blob.cbData == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(blob.pbData, blob.cbData as usize).to_vec() }
        };
        unsafe {
            let _ = LocalFree(HLOCAL(blob.pbData as *mut core::ffi::c_void));
        }
        out
    }

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: plain.len() as u32,
                pbData: plain.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: std::ptr::null_mut(),
            };
            CryptProtectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| format!("Windows DPAPI 加密失败：{e}"))?;
            Ok(take_blob(output))
        }
    }

    pub fn unprotect(cipher: &[u8]) -> Result<String, String> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: cipher.len() as u32,
                pbData: cipher.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: std::ptr::null_mut(),
            };
            CryptUnprotectData(&input, None, None, None, None, 0, &mut output)
                .map_err(|e| format!("Windows DPAPI 解密失败：{e}"))?;
            let bytes = take_blob(output);
            String::from_utf8(bytes).map_err(|_| "解密后的 API Key 不是有效的 UTF-8".to_string())
        }
    }
}

#[cfg(test)]
mod card_layout_tests {
    use super::*;

    #[test]
    fn card_layout_defaults_keep_existing_appearance() {
        let s = Settings::default();
        assert_eq!(s.card_scale, 100);
        assert_eq!(s.card_text_scale, 100);
        assert_eq!(s.card_width, 380);
        assert_eq!(s.card_max_height, 200);
    }

    #[test]
    fn card_layout_is_clamped_on_normalize() {
        let mut s = Settings::default();
        s.card_scale = 10;
        s.card_text_scale = 10;
        s.card_width = 999;
        s.card_max_height = 5;
        normalize(&mut s);
        assert_eq!(s.card_scale, CARD_SCALE_MIN);
        assert_eq!(s.card_text_scale, CARD_TEXT_SCALE_MIN);
        assert_eq!(s.card_width, CARD_WIDTH_MAX);
        assert_eq!(s.card_max_height, CARD_MAX_HEIGHT_MIN);

        s.card_scale = 240;
        s.card_text_scale = 500;
        s.card_width = 1;
        s.card_max_height = 900;
        normalize(&mut s);
        assert_eq!(s.card_scale, CARD_SCALE_MAX);
        assert_eq!(s.card_text_scale, CARD_TEXT_SCALE_MAX);
        assert_eq!(s.card_width, CARD_WIDTH_MIN);
        assert_eq!(s.card_max_height, CARD_MAX_HEIGHT_MAX);
    }
}

#[cfg(not(target_os = "windows"))]
mod dpapi {
    pub fn protect(_plain: &[u8]) -> Result<Vec<u8>, String> {
        Err("当前平台不支持 DPAPI".into())
    }
    pub fn unprotect(_cipher: &[u8]) -> Result<String, String> {
        Err("当前平台不支持 DPAPI".into())
    }
}
