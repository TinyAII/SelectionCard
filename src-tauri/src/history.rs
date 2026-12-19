//! v2.1: 翻译历史与收藏（本地 JSON，最多保留 200 条）。
//! 文件：%APPDATA%\SelectionCard\history.json

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const MAX_ENTRIES: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    /// Unix 毫秒时间戳
    pub created_at: u64,
    pub source: String,
    pub translation: String,
    pub target_lang: String,
    pub model: String,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryView {
    pub entries: Vec<HistoryEntry>,
    pub total: usize,
    pub favorites: usize,
}

static ENTRIES: OnceLock<Mutex<Vec<HistoryEntry>>> = OnceLock::new();
static COUNTER: AtomicU64 = AtomicU64::new(1);

fn cell() -> &'static Mutex<Vec<HistoryEntry>> {
    ENTRIES.get_or_init(|| Mutex::new(Vec::new()))
}

fn file_path() -> std::path::PathBuf {
    crate::settings::data_dir().join("history.json")
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn save_locked(entries: &[HistoryEntry]) -> Result<(), String> {
    let dir = crate::settings::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败：{e}"))?;
    let json = serde_json::to_string_pretty(entries).map_err(|e| format!("序列化历史失败：{e}"))?;
    std::fs::write(file_path(), json).map_err(|e| format!("写入历史失败：{e}"))
}

/// 启动时加载 history.json；损坏时保留原文件并记录日志，以空列表启动
pub fn init() {
    let path = file_path();
    let mut loaded = Vec::new();
    if path.is_file() {
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Vec<HistoryEntry>>(&t).map_err(|e| e.to_string()))
        {
            Ok(v) => {
                loaded = v;
                loaded.truncate(MAX_ENTRIES);
            }
            Err(e) => crate::debug_log(format!("history: 读取历史失败，忽略旧文件：{e}")),
        }
    }
    *cell().lock().unwrap() = loaded;
}

pub fn view() -> HistoryView {
    let entries = cell().lock().unwrap().clone();
    let favorites = entries.iter().filter(|e| e.favorite).count();
    HistoryView {
        total: entries.len(),
        favorites,
        entries,
    }
}

/// 新增或更新一条历史（相同原文+译文会移到最前并保留收藏状态）
pub fn add(source: &str, translation: &str, target_lang: &str, model: &str) -> Result<HistoryEntry, String> {
    let source = source.trim();
    let translation = translation.trim();
    if source.is_empty() || translation.is_empty() {
        return Err("原文或译文为空".into());
    }
    // 历史中保存的原文/译文过长时截断，避免文件无限膨胀
    let source = source.chars().take(4000).collect::<String>();
    let translation = translation.chars().take(8000).collect::<String>();
    let now = now_millis();
    let mut guard = cell().lock().unwrap();
    let entry = if let Some(pos) = guard
        .iter()
        .position(|e| e.source == source && e.translation == translation)
    {
        let mut existing = guard.remove(pos);
        existing.created_at = now;
        existing.target_lang = target_lang.to_string();
        existing.model = model.to_string();
        guard.insert(0, existing.clone());
        existing
    } else {
        let entry = HistoryEntry {
            id: format!("{}-{}", now, COUNTER.fetch_add(1, Ordering::Relaxed)),
            created_at: now,
            source,
            translation,
            target_lang: target_lang.to_string(),
            model: model.to_string(),
            favorite: false,
        };
        guard.insert(0, entry.clone());
        entry
    };
    guard.truncate(MAX_ENTRIES);
    save_locked(&guard)?;
    Ok(entry)
}

pub fn set_favorite(id: &str, favorite: Option<bool>) -> Result<HistoryEntry, String> {
    let mut guard = cell().lock().unwrap();
    let entry = guard
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| "找不到该历史记录".to_string())?;
    entry.favorite = favorite.unwrap_or(!entry.favorite);
    let result = entry.clone();
    save_locked(&guard)?;
    Ok(result)
}

pub fn delete(id: &str) -> Result<(), String> {
    let mut guard = cell().lock().unwrap();
    let before = guard.len();
    guard.retain(|e| e.id != id);
    if guard.len() == before {
        return Err("找不到该历史记录".into());
    }
    save_locked(&guard)
}

/// 清空非收藏记录，返回删除条数
pub fn clear_non_favorites() -> Result<usize, String> {
    let mut guard = cell().lock().unwrap();
    let before = guard.len();
    guard.retain(|e| e.favorite);
    let removed = before - guard.len();
    save_locked(&guard)?;
    Ok(removed)
}
