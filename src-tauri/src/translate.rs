//! 翻译：硅基流动（SiliconFlow）OpenAI 兼容接口，腾讯混元翻译模型 tencent/Hunyuan-MT-7B。
//! v2.1 增强：内存 LRU 缓存、术语表、长文自动分段（带进度回调）。
//! Prompt 基础模板来自 Hunyuan-MT 官方模型卡：含中文用中文模板，否则用英文模板。

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

const DEFAULT_BASE_URL: &str = "https://api.siliconflow.cn/v1";
const DEFAULT_MODEL: &str = "tencent/Hunyuan-MT-7B";
const DEFAULT_TIMEOUT_SECS: u64 = 30;
/// 预留的最小输出预算；实际请求会按输入长度动态提高，避免长译文被 2048 tokens 截断
const MIN_OUTPUT_TOKENS: u32 = 2048;
/// 混元翻译模型最大输出上限（32K 级别，留出余量）
const MAX_OUTPUT_TOKENS: u32 = 32768;
const TEMPERATURE: f64 = 0.7;
const TOP_P: f64 = 0.6;
const CACHE_CAPACITY: usize = 128;

/// 全局复用一个 HTTP 客户端，复用 TCP/TLS 连接
static HTTP_CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
/// 翻译结果内存缓存：队首为最近使用项
static CACHE: OnceLock<Mutex<Vec<(String, String)>>> = OnceLock::new();

pub type ProgressFn = dyn Fn(usize, usize) + Send + Sync;
/// 流式增量回调：每当模型返回一段新译文时调用（可能包含 1 个或多个字符）
pub type DeltaFn = dyn Fn(&str) + Send + Sync;

fn http_client() -> Result<reqwest::Client, String> {
    match HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .pool_idle_timeout(Duration::from_secs(120))
            .user_agent(format!("SelectionCard/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("初始化网络请求失败：{e}"))
    }) {
        Ok(client) => Ok(client.clone()),
        Err(e) => Err(e.clone()),
    }
}

fn cache() -> &'static Mutex<Vec<(String, String)>> {
    CACHE.get_or_init(|| Mutex::new(Vec::new()))
}

fn cache_get(key: &str) -> Option<String> {
    let mut guard = cache().lock().ok()?;
    let pos = guard.iter().position(|(k, _)| k == key)?;
    let item = guard.remove(pos);
    let value = item.1.clone();
    guard.insert(0, item);
    Some(value)
}

fn cache_put(key: String, value: String) {
    if let Ok(mut guard) = cache().lock() {
        if let Some(pos) = guard.iter().position(|(k, _)| k == &key) {
            guard.remove(pos);
        }
        guard.insert(0, (key, value));
        guard.truncate(CACHE_CAPACITY);
    }
}

/// 清除内存缓存，返回清除的条数
pub fn clear_cache() -> usize {
    if let Ok(mut guard) = cache().lock() {
        let n = guard.len();
        guard.clear();
        n
    } else {
        0
    }
}

fn is_cjk(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c) || ('\u{3400}'..='\u{4DBF}').contains(&c)
}

fn lang_zh(code: &str) -> &'static str {
    match code {
        "zh" => "中文",
        "en" => "英文",
        "ja" => "日文",
        "ko" => "韩文",
        "fr" => "法文",
        "de" => "德文",
        "es" => "西班牙文",
        "ru" => "俄文",
        _ => "中文",
    }
}

fn lang_en(code: &str) -> &'static str {
    match code {
        "zh" => "Chinese",
        "en" => "English",
        "ja" => "Japanese",
        "ko" => "Korean",
        "fr" => "French",
        "de" => "German",
        "es" => "Spanish",
        "ru" => "Russian",
        _ => "Chinese",
    }
}

fn normalize_glossary_line(line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    for sep in ["=>", "->", "=", "＝", "→", "\t"] {
        if let Some((src, dst)) = line.split_once(sep) {
            let src = src.trim();
            let dst = dst.trim();
            if !src.is_empty() && !dst.is_empty() {
                return Some(format!("{src} => {dst}"));
            }
        }
    }
    // 没有明确分隔符的行也原样附上，交由模型理解
    Some(line.to_string())
}

/// 按 Hunyuan-MT 官方模板构造 Prompt；术语表非空时在末尾附加术语约束。
fn target_code<'a>(target_lang: &'a str, has_cjk: bool) -> &'a str {
    match target_lang {
        "" | "auto" => {
            if has_cjk {
                "en"
            } else {
                "zh"
            }
        }
        other => other,
    }
}

fn build_prompt(query: &str, target_lang: &str, glossary: &[String]) -> String {
    let has_cjk = query.chars().any(is_cjk);
    let target = target_code(target_lang, has_cjk);
    let terms: Vec<String> = glossary
        .iter()
        .filter_map(|l| normalize_glossary_line(l))
        .collect();
    if terms.is_empty() {
        // 无术语表时保持 Hunyuan-MT 官方 Prompt 原样
        return if has_cjk {
            format!("把下面的文本翻译成{}，不要额外解释。\n\n{query}", lang_zh(target))
        } else {
            format!(
                "Translate the following segment into {}, without additional explanation.\n\n{query}",
                lang_en(target)
            )
        };
    }
    let mut glossary_block = String::new();
    for term in terms {
        glossary_block.push_str("- ");
        glossary_block.push_str(&term);
        glossary_block.push('\n');
    }
    // 术语约束放在待翻译文本之前，避免模型把术语表当成正文一起翻译或回显
    if has_cjk {
        format!(
            "把下面的文本翻译成{}，不要额外解释。翻译时严格遵守下列术语的指定译法，只输出译文，不要输出术语表：\n{}\n待翻译文本：\n{query}",
            lang_zh(target),
            glossary_block
        )
    } else {
        format!(
            "Translate the following segment into {}, without additional explanation. Strictly follow the glossary below and output only the translation, never repeat the glossary:\n{}\nText to translate:\n{query}",
            lang_en(target),
            glossary_block
        )
    }
}

/// 短词/UI 标签专用判定：官方通用 Prompt 对孤立单词容易输出解释、例句或原样回显。
fn is_short_segment(query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.contains('\n') {
        return false;
    }
    let chars = trimmed.chars().count();
    if trimmed.chars().any(is_cjk) {
        chars <= 24
    } else {
        chars <= 60
    }
}

/// 短文本直译 Prompt。`retry=true` 使用更简短、更“命令式”的问法，处理模型偶尔回显原文/过度解释。
fn build_short_prompt(query: &str, target: &str, retry: bool) -> String {
    if target == "zh" {
        if retry {
            format!("请翻译成简体中文，仅输出译文：\n\n{query}")
        } else {
            format!(
                "请将下面的英文单词、短语或界面文字翻译成简体中文，只输出译文本身，不要解释、不要例句、不要列出多个义项、不要保留英文、不要加引号或 Markdown：\n\n{query}"
            )
        }
    } else if retry {
        format!("请翻译成英文，仅输出译文：\n\n{query}")
    } else {
        format!(
            "请将下面的中文单词、短语或界面文字翻译成英文，只输出英文译文本身，不要解释、不要例句、不要列出多个义项、不要保留中文、不要加引号或 Markdown：\n\n{query}"
        )
    }
}

/// 清理短文本译文：去掉包裹的引号/Markdown、只保留首行，中文短词多个义项时取第一个最贴切译法。
fn clean_short_translation(source: &str, output: &str, target: &str) -> String {
    let mut text = output.trim().to_string();
    if let Some(first) = text.lines().map(str::trim).find(|l| !l.is_empty()) {
        text = first.to_string();
    }
    let trim_chars = |s: &str| {
        s.trim()
            .trim_matches(|c: char| {
                matches!(
                    c,
                    '"' | '\'' | '“' | '”' | '‘' | '’' | '`' | '*' | '#' | '「' | '」' | '《' | '》'
                )
            })
            .trim()
            .to_string()
    };
    text = trim_chars(&text);
    // 单词/短标签的多个义项：中文只保留第一个最常见译法（原文本身含分号时不拆）
    if target == "zh" && !source.contains('；') && !source.contains(';') {
        if let Some(first) = text
            .split(|c| c == '；' || c == ';')
            .map(str::trim)
            .find(|s| !s.is_empty())
        {
            text = first.to_string();
        }
    }
    if target == "en" && !source.contains(':') && !source.contains('：') {
        text = text.trim_end_matches([':', '：']).trim().to_string();
    }
    trim_chars(&text)
}

fn short_output_bad(source: &str, cleaned: &str) -> bool {
    let c = cleaned.trim();
    if c.is_empty() {
        return true;
    }
    let norm = |s: &str| {
        s.chars()
            .filter(|ch| !ch.is_whitespace() && !matches!(ch, '"' | '\'' | '“' | '”' | '`' | '*'))
            .flat_map(|ch| ch.to_lowercase())
            .collect::<String>()
    };
    if norm(source) == norm(c) {
        return true;
    }
    let source_len = source.trim().chars().count().max(1);
    let output_len = c.chars().count();
    let contains_source = source_len >= 3
        && output_len > source_len
        && c.to_lowercase().contains(&source.trim().to_lowercase());
    c.contains("**")
        || c.contains("```")
        || c.contains("例如")
        || c.contains("意思是")
        || c.contains("详细说明")
        || contains_source
        || output_len > source_len.saturating_mul(4).saturating_add(24)
}

/// 按用户设置的最大字数分段：`max_chars == 0` 表示不限制（整篇一次提交）；
/// 大于 0 时每段不超过 `max_chars`，优先在换行或句末标点处切开，总字数不设上限。
fn split_text(text: &str, max_chars: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    if n == 0 {
        return Vec::new();
    }
    if max_chars == 0 || n <= max_chars {
        let trimmed = text.trim();
        return if trimmed.is_empty() {
            Vec::new()
        } else {
            vec![trimmed.to_string()]
        };
    }
    let mut chunks: Vec<String> = Vec::new();
    let mut start = 0usize;
    while start < n {
        if n - start <= max_chars {
            let piece: String = chars[start..].iter().collect();
            let trimmed = piece.trim();
            if !trimmed.is_empty() {
                chunks.push(trimmed.to_string());
            }
            break;
        }
        let hard_end = start.saturating_add(max_chars).min(n);
        // 在每段最后约 1/3 的窗口内寻找句末标点/换行，避免产生过短的前一段
        let min_len = ((max_chars as u64 * 2 + 2) / 3).max(1) as usize;
        let min_end = start.saturating_add(min_len).min(hard_end);
        let mut end = 0usize;
        // 优先在句末标点或换行处切开
        for i in (min_end..=hard_end).rev() {
            if i <= start || i > n {
                continue;
            }
            let prev = chars[i - 1];
            if prev == '\n' || matches!(prev, '。' | '！' | '？' | '；' | '.' | '!' | '?' | ';') {
                end = i;
                break;
            }
        }
        if end == 0 {
            end = hard_end;
        }
        let piece: String = chars[start..end].iter().collect();
        let trimmed = piece.trim();
        if !trimmed.is_empty() {
            chunks.push(trimmed.to_string());
        }
        start = end;
        while start < n && chars[start].is_whitespace() {
            start += 1;
        }
    }
    if chunks.is_empty() {
        vec![text.to_string()]
    } else {
        chunks
    }
}

fn append_notes(mut text: String, hit_length_limit: bool) -> String {
    if hit_length_limit {
        text.push_str("\n\n（译文达到长度上限，可能未翻译完整）");
    }
    text
}

struct Params {
    api_key: String,
    base_url: String,
    model: String,
    target_lang: String,
    timeout_secs: u64,
    glossary: Vec<String>,
    chunk_chars: usize,
}

fn resolve_params(
    api_key_override: Option<&str>,
    base_url_override: Option<&str>,
    model_override: Option<&str>,
    target_override: Option<&str>,
) -> Result<Params, String> {
    let saved = crate::settings::get();
    let pick = |over: Option<&str>, fallback: &str| -> String {
        match over {
            Some(v) if !v.trim().is_empty() => v.trim().to_string(),
            _ => fallback.trim().to_string(),
        }
    };
    let api_key = pick(api_key_override, &saved.api_key);
    if api_key.is_empty() {
        return Err(
            "未配置翻译 API Key：请在「设置 → 翻译」中填写，或设置环境变量 SILICONFLOW_API_KEY"
                .into(),
        );
    }
    let base_url = pick(base_url_override, &saved.base_url);
    let base_url = if base_url.is_empty() {
        DEFAULT_BASE_URL.to_string()
    } else {
        base_url.trim_end_matches('/').to_string()
    };
    let model = pick(model_override, &saved.model);
    let model = if model.is_empty() { DEFAULT_MODEL.to_string() } else { model };
    let target_lang = match target_override {
        Some(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => saved.target_lang.clone(),
    };
    let timeout_secs = if saved.timeout_secs == 0 {
        DEFAULT_TIMEOUT_SECS
    } else {
        saved.timeout_secs.clamp(5, 180)
    };
    Ok(Params {
        api_key,
        base_url,
        model,
        target_lang,
        timeout_secs,
        glossary: saved.glossary.clone(),
        chunk_chars: saved.translate_chunk_chars as usize,
    })
}

/// 带进度回调（done, total）与流式增量回调，供卡片面板逐字显示译文
pub async fn translate_with_progress(
    text: &str,
    progress: &ProgressFn,
    delta: &DeltaFn,
) -> Result<String, String> {
    translate_full(text, None, None, None, None, Some(progress), Some(delta)).await
}

/// 可临时覆盖部分参数（“测试翻译”按钮使用，不会写入设置）
pub async fn translate_with(
    text: &str,
    api_key_override: Option<&str>,
    base_url_override: Option<&str>,
    model_override: Option<&str>,
    target_override: Option<&str>,
) -> Result<String, String> {
    translate_full(
        text,
        api_key_override,
        base_url_override,
        model_override,
        target_override,
        None,
        None,
    )
    .await
}

async fn translate_full(
    text: &str,
    api_key_override: Option<&str>,
    base_url_override: Option<&str>,
    model_override: Option<&str>,
    target_override: Option<&str>,
    progress: Option<&ProgressFn>,
    delta: Option<&DeltaFn>,
) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("没有可翻译的文本".into());
    }
    let total_chars = text.chars().count();
    let p = resolve_params(api_key_override, base_url_override, model_override, target_override)?;
    let terms: Vec<String> = p.glossary.iter().filter_map(|l| normalize_glossary_line(l)).collect();

    let cache_key = format!(
        "{}\n{}\n{}\n{}\n{}\nchunk={}",
        p.base_url,
        p.model,
        p.target_lang,
        terms.join("\n"),
        text,
        p.chunk_chars
    );
    if let Some(hit) = cache_get(&cache_key) {
        crate::debug_log(format!(
            "translate: cache hit chars={total_chars} target={}",
            p.target_lang
        ));
        if let Some(cb) = progress {
            cb(1, 1);
        }
        return Ok(hit);
    }

    let chunks = split_text(text, p.chunk_chars);
    let total = chunks.len();
    if let Some(cb) = progress {
        cb(0, total);
    }
    let started = Instant::now();
    let mut outputs: Vec<String> = Vec::with_capacity(total);
    let mut any_length_limit = false;
    for (i, chunk) in chunks.iter().enumerate() {
        if i > 0 {
            if let Some(cb) = delta {
                cb("\n\n");
            }
        }
        let result = match translate_once(chunk, &p, &terms, delta).await {
            Ok(v) => v,
            Err(e) => {
                return Err(if total > 1 {
                    format!("第 {}/{} 段翻译失败：{e}", i + 1, total)
                } else {
                    e
                })
            }
        };
        any_length_limit |= result.1;
        outputs.push(result.0);
        if let Some(cb) = progress {
            cb(i + 1, total);
        }
    }
    let joined = outputs.join("\n\n");
    let final_text = append_notes(joined, any_length_limit);
    crate::debug_log(format!(
        "translate: finished chars={total_chars} chunks={total} output={} in {} ms",
        final_text.chars().count(),
        started.elapsed().as_millis()
    ));
    cache_put(cache_key, final_text.clone());
    Ok(final_text)
}

async fn translate_once(
    query: &str,
    p: &Params,
    terms: &[String],
    delta: Option<&DeltaFn>,
) -> Result<(String, bool), String> {
    let has_cjk = query.chars().any(is_cjk);
    let target = target_code(&p.target_lang, has_cjk).to_string();
    let short_mode = terms.is_empty()
        && is_short_segment(query)
        && ((target == "zh" && !has_cjk) || (target == "en" && has_cjk));
    let input_chars = query.chars().count();
    let output_budget = ((input_chars as u64)
        .saturating_mul(2)
        .saturating_add(1024))
    .clamp(MIN_OUTPUT_TOKENS as u64, MAX_OUTPUT_TOKENS as u64) as u32;
    if short_mode {
        // 短词/UI 标签：不走流式，先直译并在必要时自动重试，避免原样回显或长篇解释。
        let primary = build_short_prompt(query, &target, false);
        let (first, hit_first) =
            request_model(query, &primary, p, output_budget, 0.1, None).await?;
        let cleaned = clean_short_translation(query, &first, &target);
        if !short_output_bad(query, &cleaned) {
            crate::debug_log(format!("translate: short text cleaned => {cleaned:?}"));
            return Ok((cleaned, hit_first));
        }
        crate::debug_log(format!(
            "translate: short text retry (first output rejected) => {first:?}"
        ));
        let retry_prompt = build_short_prompt(query, &target, true);
        let (second, hit_second) =
            request_model(query, &retry_prompt, p, output_budget, 0.1, None).await?;
        let mut final_text = clean_short_translation(query, &second, &target);
        if short_output_bad(query, &final_text) && !short_output_bad(query, &cleaned) {
            final_text = cleaned;
        }
        crate::debug_log(format!("translate: short text final => {final_text:?}"));
        return Ok((final_text, hit_first || hit_second));
    }

    let prompt = build_prompt(query, &p.target_lang, terms);
    let (content, hit_length_limit) =
        request_model(query, &prompt, p, output_budget, TEMPERATURE, delta).await?;
    Ok((content, hit_length_limit))
}

async fn request_model(
    query: &str,
    prompt: &str,
    p: &Params,
    output_budget: u32,
    temperature: f64,
    delta: Option<&DeltaFn>,
) -> Result<(String, bool), String> {
    let client = http_client()?;
    let url = format!("{}/chat/completions", p.base_url);
    let input_chars = query.chars().count();
    crate::debug_log(format!(
        "translate: start model={} url={} chars={} target={} max_tokens={} temp={} stream={}",
        p.model,
        url,
        input_chars,
        p.target_lang,
        output_budget,
        temperature,
        delta.is_some()
    ));
    let started = Instant::now();
    let body = json!({
        "model": p.model,
        "messages": [{ "role": "user", "content": prompt }],
        "temperature": temperature,
        "top_p": TOP_P,
        "max_tokens": output_budget,
        "stream": delta.is_some()
    });

    let resp = match client
        .post(&url)
        .timeout(Duration::from_secs(p.timeout_secs))
        .bearer_auth(&p.api_key)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .send()
        .await
    {
        Ok(resp) => {
            crate::debug_log(format!(
                "translate: response status={} in {} ms",
                resp.status().as_u16(),
                started.elapsed().as_millis()
            ));
            resp
        }
        Err(e) => {
            crate::debug_log(format!(
                "translate: request error after {} ms: {e}",
                started.elapsed().as_millis()
            ));
            if e.is_timeout() {
                return Err(format!(
                    "请求硅基流动超时（{} 秒），请检查网络后重试",
                    p.timeout_secs
                ));
            } else if e.is_connect() {
                return Err("无法连接硅基流动（api.siliconflow.cn），请检查网络或代理设置".to_string());
            } else {
                return Err(format!("请求硅基流动失败：{e}"));
            }
        }
    };

    let status = resp.status();
    if !status.is_success() {
        let raw = resp
            .text()
            .await
            .map_err(|e| format!("读取硅基流动响应失败：{e}"))?;
        return Err(http_error_message(
            status.as_u16(),
            &extract_error(&raw),
            &p.model,
        ));
    }

    if let Some(cb) = delta {
        return read_stream(resp, cb, started).await;
    }
    let raw = resp
        .text()
        .await
        .map_err(|e| format!("读取硅基流动响应失败：{e}"))?;

    let value: Value = serde_json::from_str(&raw)
        .map_err(|_| "硅基流动返回了无法解析的数据".to_string())?;
    let choice = value
        .pointer("/choices/0")
        .ok_or_else(|| "硅基流动响应中没有 choices".to_string())?;
    let content = choice
        .pointer("/message/content")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if content.is_empty() {
        return Err("模型没有返回译文".into());
    }
    let hit_length_limit = choice.get("finish_reason").and_then(|x| x.as_str()) == Some("length");
    crate::debug_log(format!(
        "translate: done in {} ms, output {} chars, finish_reason={:?}",
        started.elapsed().as_millis(),
        content.chars().count(),
        choice.get("finish_reason").and_then(|x| x.as_str())
    ));
    Ok((content, hit_length_limit))
}

/// 解析硅基流动的 SSE 流（OpenAI chat.completions stream 格式）：
/// 每行 `data: {json}`，delta.content 为新增译文，`data: [DONE]` 结束。
async fn read_stream(
    mut resp: reqwest::Response,
    cb: &DeltaFn,
    started: Instant,
) -> Result<(String, bool), String> {
    let mut buffer = String::new();
    let mut content = String::new();
    let mut finish_reason: Option<String> = None;
    let mut done = false;

    while !done {
        let chunk = match resp.chunk().await {
            Ok(Some(bytes)) => bytes,
            Ok(None) => break,
            Err(e) => {
                crate::debug_log(format!(
                    "translate: stream read error after {} ms: {e}",
                    started.elapsed().as_millis()
                ));
                if e.is_timeout() {
                    return Err("流式读取译文超时，请重试或增大超时时间".into());
                }
                return Err(format!("流式读取译文失败：{e}"));
            }
        };
        buffer.push_str(&String::from_utf8_lossy(&chunk));

        while let Some(pos) = buffer.find('\n') {
            let line: String = buffer.drain(..=pos).collect();
            let line = line.trim();
            if line.is_empty() || line.starts_with(':') {
                continue;
            }
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                done = true;
                break;
            }
            let Ok(value) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            if let Some(err) = value.get("error") {
                let msg = err
                    .get("message")
                    .and_then(|x| x.as_str())
                    .unwrap_or("流式响应返回错误");
                return Err(format!("硅基流动流式响应错误：{msg}"));
            }
            if let Some(choice) = value.pointer("/choices/0") {
                if let Some(part) = choice
                    .pointer("/delta/content")
                    .and_then(|x| x.as_str())
                {
                    if !part.is_empty() {
                        content.push_str(part);
                        cb(part);
                    }
                }
                if let Some(reason) = choice.get("finish_reason").and_then(|x| x.as_str()) {
                    finish_reason = Some(reason.to_string());
                }
            }
        }
    }

    let trimmed = content.trim().to_string();
    if trimmed.is_empty() {
        return Err("模型没有返回译文".into());
    }
    let hit_length_limit = finish_reason.as_deref() == Some("length");
    crate::debug_log(format!(
        "translate: stream done in {} ms, output {} chars, finish_reason={:?}",
        started.elapsed().as_millis(),
        trimmed.chars().count(),
        finish_reason
    ));
    Ok((trimmed, hit_length_limit))
}

/// 从硅基流动 / OpenAI 风格的错误响应中提取可读信息
fn extract_error(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(body) {
        if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
            return m.trim().to_string();
        }
        if let Some(m) = v.pointer("/error/message").and_then(|x| x.as_str()) {
            return m.trim().to_string();
        }
        if let Some(m) = v.get("error").and_then(|x| x.as_str()) {
            return m.trim().to_string();
        }
    }
    let short: String = body.trim().chars().take(200).collect();
    if short.is_empty() {
        "无详细信息".to_string()
    } else {
        short
    }
}

fn http_error_message(code: u16, detail: &str, model: &str) -> String {
    let suffix = if detail.is_empty() || detail == "无详细信息" {
        String::new()
    } else {
        format!("：{detail}")
    };
    match code {
        400 => format!("硅基流动拒绝了请求（HTTP 400）{suffix}"),
        401 => "硅基流动 API Key 无效或已失效（HTTP 401），请到「设置 → 翻译」检查 api_key".to_string(),
        402 => format!("硅基流动账户余额不足（HTTP 402）{suffix}"),
        403 => format!("硅基流动拒绝访问（HTTP 403）{suffix}"),
        404 => format!("接口地址或模型不可用（HTTP 404，模型 {model}）{suffix}"),
        429 => format!("请求过于频繁或额度受限（HTTP 429）{suffix}"),
        500..=599 => format!("硅基流动服务暂时不可用（HTTP {code}）{suffix}"),
        _ => format!("硅基流动返回错误（HTTP {code}）{suffix}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{clean_short_translation, is_short_segment, short_output_bad, split_text};

    #[test]
    fn unlimited_keeps_whole_text_in_one_request() {
        let text = "无".repeat(5000);
        let chunks = split_text(&text, 0);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].chars().count(), 5000);
    }

    #[test]
    fn user_limit_splits_without_total_cap() {
        let text = "测".repeat(4321);
        let chunks = split_text(&text, 700);
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| c.chars().count() <= 700));
        let total: usize = chunks.iter().map(|c| c.chars().count()).sum();
        assert_eq!(total, 4321);
    }

    #[test]
    fn prefers_sentence_boundary_within_user_limit() {
        let text = format!("{}{}{}", "甲".repeat(59), "。", "乙".repeat(80));
        let chunks = split_text(&text, 80);
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].ends_with('。'));
        assert!(chunks.iter().all(|c| c.chars().count() <= 80));
        let total: usize = chunks.iter().map(|c| c.chars().count()).sum();
        assert_eq!(total, text.chars().count());
    }

    #[test]
    fn short_labels_are_detected() {
        assert!(is_short_segment("Expand"));
        assert!(is_short_segment("Translation history"));
        assert!(is_short_segment("Click to expand"));
        assert!(is_short_segment("复制译文"));
        assert!(!is_short_segment(
            "Design is not just what it looks like and feels like. Design is how it works."
        ));
        assert!(!is_short_segment("第一行\n第二行"));
    }

    #[test]
    fn short_translation_cleanup_and_echo_detection() {
        assert_eq!(
            clean_short_translation("Expand", "展开；扩展；扩大", "zh"),
            "展开"
        );
        assert_eq!(
            clean_short_translation("SelectionCard", "**选择卡**", "zh"),
            "选择卡"
        );
        assert_eq!(
            clean_short_translation("复制译文", "Copy the translation:", "en"),
            "Copy the translation"
        );
        assert!(short_output_bad("Expand", "Expand"));
        assert!(short_output_bad("Expand", "**Expand**"));
        assert!(short_output_bad(
            "Expand",
            "“Expand” 的意思是“扩展”或“详细说明”。"
        ));
        assert!(short_output_bad("SelectionCard", "SelectionCard（选择卡）"));
        assert!(!short_output_bad("Expand", "展开"));
        assert!(!short_output_bad("SelectionCard", "选择卡"));
        assert!(!short_output_bad("WoodEarth Downloader", "WoodEarth 下载器"));
    }
}
