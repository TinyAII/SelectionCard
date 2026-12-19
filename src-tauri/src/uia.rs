//! v2.1: UI Automation 取词（优先通道）。
//!
//! 在目标控件支持 UIA TextPattern 时，直接读取当前选区文字，完全不碰剪贴板；
//! 不支持（终端 / 部分自绘控件）或没有选中文字时返回 None，由调用方回退到 Ctrl+C。
//! 只做只读查询，不修改目标控件。

#[cfg(target_os = "windows")]
pub fn read_selection() -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationTextPattern, UIA_TextPatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    unsafe {
        // 已初始化过时返回 S_FALSE / RPC_E_CHANGED_MODE，忽略即可
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let automation: IUIAutomation =
            match CoCreateInstance(&CUIAutomation, None::<&windows::core::IUnknown>, CLSCTX_INPROC_SERVER) {
                Ok(a) => a,
                Err(e) => {
                    crate::debug_log(format!("uia: CoCreateInstance failed: {e}"));
                    return None;
                }
            };
        let mut candidates: Vec<IUIAutomationElement> = Vec::new();

        // 1. 当前焦点元素及其祖先（浏览器/Office 的 TextPattern 常在文档或上层容器上）
        if let Ok(focused) = automation.GetFocusedElement() {
            let walker = automation.ControlViewWalker().ok();
            let mut current = Some(focused);
            for _ in 0..10 {
                let Some(el) = current else { break };
                candidates.push(el.clone());
                current = walker.as_ref().and_then(|w| w.GetParentElement(&el).ok());
            }
        }

        // 2. 前台窗口根元素兜底
        let fg = GetForegroundWindow();
        if let Ok(root) = automation.ElementFromHandle(fg) {
            candidates.push(root);
        }

        for el in candidates {
            if let Ok(pattern) = el.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId) {
                if let Some(text) = selected_text(&pattern) {
                    return Some(text);
                }
            }
        }
        None
    }
}

#[cfg(target_os = "windows")]
unsafe fn selected_text(pattern: &windows::Win32::UI::Accessibility::IUIAutomationTextPattern) -> Option<String> {
    let ranges = pattern.GetSelection().ok()?;
    let count = ranges.Length().ok()?;
    if count <= 0 {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    for i in 0..count.min(32) {
        let Ok(range) = ranges.GetElement(i) else { continue };
        let text = match range.GetText(-1) {
            Ok(bstr) => bstr.to_string(),
            Err(_) => match range.GetText(8192) {
                Ok(bstr) => bstr.to_string(),
                Err(_) => continue,
            },
        };
        // UIA 用 \r 表示段内换行，统一成 \n
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if !text.trim().is_empty() {
            parts.push(text);
        }
    }
    let joined = parts.join("\n");
    let joined = joined.trim();
    if joined.is_empty() {
        None
    } else {
        Some(joined.to_string())
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_selection() -> Option<String> {
    None
}
