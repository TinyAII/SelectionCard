//! 全局低级鼠标 + 键盘钩子与全局快捷键（RegisterHotKey）：
//! - 鼠标：检测拖拽划选、双击选词完成，以及卡片外的点击
//! - 键盘：卡片显示时按 Esc 强制隐藏
//! - 全局快捷键：翻译选中文字 / 朗读选中文字 / 打开设置（可在设置里修改或留空禁用）
//!
//! 回调函数必须极快返回（系统对低级钩子有超时限制），因此这里只做
//! 少量原子操作并把事件丢进 channel，真正的取词与窗口操作在后台线程完成。

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_HOTKEY,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEMOVE, WM_RBUTTONDOWN,
    WM_SYSKEYDOWN,
};

pub enum HookEvent {
    /// 用户完成了一次拖拽（起点在卡片外，且移动距离超过阈值）
    DragSelect { x: i32, y: i32 },
    /// 用户在卡片外双击了一个词（第二次按下并抬起后触发）
    DoubleClickSelect { x: i32, y: i32 },
    /// 隐藏卡片；`force` 来自 Esc，即使固定也隐藏
    Hide { force: bool },
    /// 全局快捷键触发
    HotkeyTranslate,
    HotkeySpeak,
    HotkeySettings,
    /// 仅用于调试的轻量跟踪消息
    Trace(&'static str),
}

static TX: OnceLock<Sender<HookEvent>> = OnceLock::new();
static DOWN_X: AtomicI32 = AtomicI32::new(0);
static DOWN_Y: AtomicI32 = AtomicI32::new(0);
static LEFT_DOWN: AtomicBool = AtomicBool::new(false);
static DRAGGED: AtomicBool = AtomicBool::new(false);
static DOWN_ON_CARD: AtomicBool = AtomicBool::new(false);

static TRIGGER_DRAG: AtomicBool = AtomicBool::new(true);
static TRIGGER_DOUBLE_CLICK: AtomicBool = AtomicBool::new(true);
static MIN_DRAG_SQ: AtomicU32 = AtomicU32::new(25);

static LAST_CLICK_TICK: AtomicU64 = AtomicU64::new(0);
static LAST_CLICK_X: AtomicI32 = AtomicI32::new(0);
static LAST_CLICK_Y: AtomicI32 = AtomicI32::new(0);

const HOTKEY_ID_TRANSLATE: i32 = 1;
const HOTKEY_ID_SPEAK: i32 = 2;
const HOTKEY_ID_SETTINGS: i32 = 3;
const WM_RELOAD_HOTKEYS: u32 = WM_APP + 1;
static HOTKEY_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static HOTKEY_STRINGS: Mutex<Option<(String, String, String)>> = Mutex::new(None);

/// 由设置模块在启动与保存设置时调用
pub fn apply_settings(s: &crate::settings::Settings) {
    TRIGGER_DRAG.store(s.trigger_drag, Ordering::SeqCst);
    TRIGGER_DOUBLE_CLICK.store(s.trigger_double_click, Ordering::SeqCst);
    let px = s.min_drag_px.clamp(2, 40);
    MIN_DRAG_SQ.store(px.saturating_mul(px), Ordering::Relaxed);
    if let Ok(mut guard) = HOTKEY_STRINGS.lock() {
        *guard = Some((
            s.hotkey_translate.clone(),
            s.hotkey_speak.clone(),
            s.hotkey_settings.clone(),
        ));
    }
    let tid = HOTKEY_THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 {
        let posted = unsafe { PostThreadMessageW(tid, WM_RELOAD_HOTKEYS, WPARAM(0), LPARAM(0)) };
        crate::debug_log(format!("hook: hotkey reload posted={}", posted.is_ok()));
    }
}

/// 解析 "Ctrl+Alt+T" / "Ctrl+Shift+F2" 等快捷键；留空表示禁用。
#[cfg(target_os = "windows")]
fn parse_hotkey(spec: &str) -> Option<(u32, u32)> {
    let spec = spec.trim();
    if spec.is_empty() {
        return None;
    }
    let parts: Vec<&str> = spec.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    let mut mods: u32 = 0;
    for part in &parts[..parts.len() - 1] {
        match part.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => mods |= 0x0002,
            "ALT" => mods |= 0x0001,
            "SHIFT" => mods |= 0x0004,
            "WIN" | "WINDOWS" | "META" => mods |= 0x0008,
            _ => return None,
        }
    }
    if mods == 0 {
        // 避免无修饰键的全局快捷键吞掉正常输入
        return None;
    }
    let key = parts[parts.len() - 1].to_ascii_uppercase();
    let vk: u32 = if key.len() == 1 {
        let c = key.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            c as u32
        } else {
            return None;
        }
    } else if let Some(rest) = key.strip_prefix('F') {
        let n: u32 = rest.parse().ok()?;
        if (1..=24).contains(&n) {
            0x70 + (n - 1)
        } else {
            return None;
        }
    } else {
        match key.as_str() {
            "SPACE" => 0x20,
            "TAB" => 0x09,
            "ENTER" | "RETURN" => 0x0D,
            "ESC" | "ESCAPE" => 0x1B,
            "BACKSPACE" => 0x08,
            "DELETE" | "DEL" => 0x2E,
            "INSERT" | "INS" => 0x2D,
            "HOME" => 0x24,
            "END" => 0x23,
            "PAGEUP" => 0x21,
            "PAGEDOWN" => 0x22,
            "UP" => 0x26,
            "DOWN" => 0x28,
            "LEFT" => 0x25,
            "RIGHT" => 0x27,
            _ => return None,
        }
    };
    Some((mods | 0x4000, vk)) // MOD_NOREPEAT
}

#[cfg(target_os = "windows")]
unsafe fn unregister_hotkeys() {
    use windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
    for id in [HOTKEY_ID_TRANSLATE, HOTKEY_ID_SPEAK, HOTKEY_ID_SETTINGS] {
        let _ = UnregisterHotKey(None, id);
    }
}

#[cfg(target_os = "windows")]
unsafe fn register_hotkeys() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, HOT_KEY_MODIFIERS};
    unregister_hotkeys();
    let strings = HOTKEY_STRINGS
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default();
    let entries = [
        (HOTKEY_ID_TRANSLATE, "translate", strings.0),
        (HOTKEY_ID_SPEAK, "speak", strings.1),
        (HOTKEY_ID_SETTINGS, "settings", strings.2),
    ];
    for (id, name, spec) in entries {
        if spec.trim().is_empty() {
            crate::debug_log(format!("hook: hotkey {name} disabled"));
            continue;
        }
        match parse_hotkey(&spec) {
            Some((mods, vk)) => match RegisterHotKey(None, id, HOT_KEY_MODIFIERS(mods), vk) {
                Ok(()) => crate::debug_log(format!("hook: hotkey {name} registered [{spec}]")),
                Err(e) => crate::debug_log(format!("hook: hotkey {name} [{spec}] register failed: {e}")),
            },
            None => crate::debug_log(format!("hook: hotkey {name} invalid [{spec}]")),
        }
    }
}

/// 判断物理屏幕坐标是否落在卡片窗口矩形内
fn inside_card(x: i32, y: i32) -> bool {
    if !crate::CARD_VISIBLE.load(Ordering::SeqCst) {
        return false;
    }
    let left = crate::CARD_RECT[0].load(Ordering::SeqCst);
    let top = crate::CARD_RECT[1].load(Ordering::SeqCst);
    let right = crate::CARD_RECT[2].load(Ordering::SeqCst);
    let bottom = crate::CARD_RECT[3].load(Ordering::SeqCst);
    x >= left && x <= right && y >= top && y <= bottom
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 {
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let (x, y) = (info.pt.x, info.pt.y);
        let msg = wparam.0 as u32;
        let tx = TX.get();
        let min_sq = MIN_DRAG_SQ.load(Ordering::Relaxed) as i64;
        match msg {
            WM_LBUTTONDOWN => {
                let inside = inside_card(x, y);
                DOWN_ON_CARD.store(inside, Ordering::SeqCst);
                DOWN_X.store(x, Ordering::SeqCst);
                DOWN_Y.store(y, Ordering::SeqCst);
                LEFT_DOWN.store(true, Ordering::SeqCst);
                DRAGGED.store(false, Ordering::SeqCst);
                if let Some(tx) = tx {
                    let _ = tx.send(HookEvent::Trace("hook: LBUTTONDOWN"));
                }
                if !inside && crate::CARD_VISIBLE.load(Ordering::SeqCst) {
                    if let Some(tx) = tx {
                        // 固定状态下由后台线程决定是否忽略
                        let _ = tx.send(HookEvent::Hide { force: false });
                    }
                }
            }
            WM_MOUSEMOVE => {
                if LEFT_DOWN.load(Ordering::Relaxed) && !DRAGGED.load(Ordering::Relaxed) {
                    let dx = (x - DOWN_X.load(Ordering::Relaxed)) as i64;
                    let dy = (y - DOWN_Y.load(Ordering::Relaxed)) as i64;
                    if dx * dx + dy * dy > min_sq {
                        DRAGGED.store(true, Ordering::Relaxed);
                    }
                }
            }
            WM_LBUTTONUP => {
                LEFT_DOWN.store(false, Ordering::SeqCst);
                let on_card = DOWN_ON_CARD.swap(false, Ordering::SeqCst);
                // 有些输入方式（例如程序设置光标位置）不会产生鼠标移动钩子事件，
                // 因此再按“按下点 → 抬起点”的位移兜底判断一次。
                let dx = (x - DOWN_X.load(Ordering::SeqCst)) as i64;
                let dy = (y - DOWN_Y.load(Ordering::SeqCst)) as i64;
                let dragged = DRAGGED.swap(false, Ordering::SeqCst) || dx * dx + dy * dy > min_sq;

                if let Some(tx) = tx {
                    let _ = tx.send(HookEvent::Trace(if dragged {
                        "hook: LBUTTONUP dragged"
                    } else {
                        "hook: LBUTTONUP not-dragged"
                    }));
                }

                if on_card {
                    LAST_CLICK_TICK.store(0, Ordering::Relaxed);
                } else if dragged {
                    LAST_CLICK_TICK.store(0, Ordering::Relaxed);
                    if TRIGGER_DRAG.load(Ordering::Relaxed) {
                        if let Some(tx) = tx {
                            let _ = tx.send(HookEvent::DragSelect { x, y });
                        }
                    }
                } else {
                    // 简单点击：判断是否构成双击
                    let now = GetTickCount64();
                    let prev = LAST_CLICK_TICK.load(Ordering::Relaxed);
                    let cdx = (x - LAST_CLICK_X.load(Ordering::Relaxed)) as i64;
                    let cdy = (y - LAST_CLICK_Y.load(Ordering::Relaxed)) as i64;
                    let is_double = prev != 0
                        && now.saturating_sub(prev) <= 420
                        && cdx * cdx + cdy * cdy <= 16;
                    if is_double && TRIGGER_DOUBLE_CLICK.load(Ordering::Relaxed) {
                        LAST_CLICK_TICK.store(0, Ordering::Relaxed);
                        if let Some(tx) = tx {
                            let _ = tx.send(HookEvent::DoubleClickSelect { x, y });
                        }
                    } else {
                        LAST_CLICK_TICK.store(now, Ordering::Relaxed);
                        LAST_CLICK_X.store(x, Ordering::Relaxed);
                        LAST_CLICK_Y.store(y, Ordering::Relaxed);
                    }
                }
            }
            WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
                if !inside_card(x, y) && crate::CARD_VISIBLE.load(Ordering::SeqCst) {
                    if let Some(tx) = tx {
                        let _ = tx.send(HookEvent::Hide { force: false });
                    }
                }
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// 键盘低级钩子：仅监听 Esc，用于关闭卡片（不拦截按键）
unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam.0 != 0 && crate::CARD_VISIBLE.load(Ordering::SeqCst) {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let msg = wparam.0 as u32;
        if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) && info.vkCode == 0x1B {
            if let Some(tx) = TX.get() {
                let _ = tx.send(HookEvent::Hide { force: true });
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// 在独立线程安装低级钩子并运行消息循环（低级钩子与 RegisterHotKey 都要求线程有消息循环）
pub fn spawn_mouse_hook(tx: Sender<HookEvent>) {
    let _ = TX.set(tx);
    std::thread::Builder::new()
        .name("input-hook".into())
        .spawn(|| unsafe {
            let hmod = match GetModuleHandleW(None) {
                Ok(h) => h,
                Err(e) => {
                    crate::debug_log(format!("hook: GetModuleHandleW failed: {e}"));
                    return;
                }
            };
            let mouse_hook = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), HINSTANCE(hmod.0), 0) {
                Ok(h) => h,
                Err(e) => {
                    crate::debug_log(format!("hook: SetWindowsHookExW(WH_MOUSE_LL) failed: {e}"));
                    return;
                }
            };
            crate::debug_log(format!("hook: installed WH_MOUSE_LL hhook={:?}", mouse_hook.0));

            let keyboard_hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), HINSTANCE(hmod.0), 0) {
                Ok(h) => {
                    crate::debug_log(format!("hook: installed WH_KEYBOARD_LL hhook={:?}", h.0));
                    Some(h)
                }
                Err(e) => {
                    crate::debug_log(format!("hook: SetWindowsHookExW(WH_KEYBOARD_LL) failed: {e}"));
                    None
                }
            };

            let tid = windows::Win32::System::Threading::GetCurrentThreadId();
            HOTKEY_THREAD_ID.store(tid, Ordering::SeqCst);
            register_hotkeys();

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                if msg.message == WM_RELOAD_HOTKEYS {
                    register_hotkeys();
                } else if msg.message == WM_HOTKEY {
                    let event = match msg.wParam.0 as i32 {
                        HOTKEY_ID_TRANSLATE => Some(HookEvent::HotkeyTranslate),
                        HOTKEY_ID_SPEAK => Some(HookEvent::HotkeySpeak),
                        HOTKEY_ID_SETTINGS => Some(HookEvent::HotkeySettings),
                        _ => None,
                    };
                    if let (Some(ev), Some(tx)) = (event, TX.get()) {
                        let _ = tx.send(ev);
                    }
                }
            }
            crate::debug_log("hook: message loop ended");
            unregister_hotkeys();
            let _ = UnhookWindowsHookEx(mouse_hook);
            if let Some(h) = keyboard_hook {
                let _ = UnhookWindowsHookEx(h);
            }
        })
        .expect("failed to spawn input-hook thread");
}
