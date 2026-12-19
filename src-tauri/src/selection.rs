//! 通过“模拟 Ctrl+C + 读取剪贴板 + 恢复原剪贴板”获取选中的文字。
//! 这是兼容性最好的方案，几乎对所有应用都有效。

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_C, VK_CONTROL,
};

/// 写入剪贴板（供“复制”按钮使用）
pub fn set_clipboard_text(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("访问剪贴板失败：{e}"))?;
    cb.set_text(text.to_string())
        .map_err(|e| format!("写入剪贴板失败：{e}"))
}

/// 读取当前选中的文字；没有选中或不是文本时返回 None。
/// 结束后会把剪贴板恢复为调用前的内容（文本或图片）。
pub fn read_selection() -> Option<String> {
    let mut cb = arboard::Clipboard::new().ok()?;

    // 1. 备份原剪贴板
    let saved_text = cb.get_text().ok();
    let saved_image = if saved_text.is_none() {
        cb.get_image().ok()
    } else {
        None
    };

    let before = unsafe { GetClipboardSequenceNumber() };

    crate::debug_log(format!(
        "selection: before={before} saved_text={}",
        saved_text.is_some()
    ));
    // 2. 模拟 Ctrl+C
    let sent = unsafe { send_ctrl_c() };
    crate::debug_log(format!("selection: SendInput sent {sent} events"));

    // 3. 最多等待 ~180ms，看剪贴板是否被目标程序更新
    let mut changed = false;
    let mut copied: Option<String> = None;
    for _ in 0..18 {
        sleep(Duration::from_millis(10));
        let now = unsafe { GetClipboardSequenceNumber() };
        if now != before {
            changed = true;
            copied = cb.get_text().ok();
            break;
        }
    }

    // 4. 恢复原剪贴板
    crate::debug_log(format!(
        "selection: changed={changed} copied_len={:?}",
        copied.as_ref().map(|s| s.chars().count())
    ));
    if changed {
        if let Some(text) = saved_text {
            let _ = cb.set_text(text);
        } else if let Some(image) = saved_image {
            let _ = cb.set_image(image);
        }
    }

    copied.filter(|s| !s.trim().is_empty())
}

fn key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

unsafe fn send_ctrl_c() -> u32 {
    let inputs = [
        key_input(VK_CONTROL, false),
        key_input(VK_C, false),
        key_input(VK_C, true),
        key_input(VK_CONTROL, true),
    ];
    SendInput(&inputs, std::mem::size_of::<INPUT>() as i32)
}
