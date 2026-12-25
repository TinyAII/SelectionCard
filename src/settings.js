/* 设置窗口逻辑：纯原生 JS + Tauri 全局 API */
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

const ACTION_META = {
  copy: {
    label: "复制",
    desc: "把选中的文字写回剪贴板，按钮上给出「已复制」反馈。",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2" /><path d="M5 15V5a2 2 0 0 1 2-2h10" /></svg>',
  },
  translate: {
    label: "翻译",
    desc: "把选中文字发送给「翻译」页当前选中的平台，在卡片内展开译文。",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 5h9M7.5 3v2M5 5c.6 3.2 2.6 6.2 5.5 8M10.5 5c-.7 3.4-2.8 6.6-5.6 8.8" /><path d="M13 20l4-9 4 9M14.6 17h4.8" /></svg>',
  },
  search: {
    label: "搜索",
    desc: "用默认搜索引擎在浏览器中搜索选中文字（搜索引擎在「常规」里设置）。",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5" /><path d="M16 16l4.5 4.5" /></svg>',
  },
  speak: {
    label: "朗读",
    desc: "用 Windows 自带语音合成（SAPI）朗读选中文字，最多 3000 字；再次点击会打断上一段。",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 9.5h3l4.5-4v13l-4.5-4H4z" /><path d="M15 9a4.2 4.2 0 0 1 0 6M17.8 6.4a8 8 0 0 1 0 11.2" /></svg>',
  },
};

let actionState = [];
let clearKeyPending = false;
let saving = false;
let historyData = { entries: [], total: 0, favorites: 0 };

const HOTKEY_DEFAULTS = {
  hotkey_translate: "Ctrl+Alt+F9",
  hotkey_speak: "Ctrl+Alt+F10",
  hotkey_settings: "Ctrl+Alt+F11",
};
const HOTKEY_LABELS = {
  hotkey_translate: "翻译当前选中文字",
  hotkey_speak: "朗读当前选中文字",
  hotkey_settings: "打开设置窗口",
};
let recordingHotkey = null;

const CARD_COLOR_SCHEMES = new Set(["mono", "blue"]);

function applyColorScheme(color) {
  // 设置中心统一使用新版蓝色卡片界面；卡片配色只作用于悬浮卡片本身
  const link = $("settings-theme-css");
  if (link && link.getAttribute("href") !== "settings-modern.css") link.setAttribute("href", "settings-modern.css");
}

// ── 卡片大小与显示长度 ──
const CARD_LAYOUT_DEFAULTS = { scale: 100, textScale: 100, width: 380, maxHeight: 200 };
const CARD_LAYOUT_PRESETS = {
  compact: { scale: 88, width: 320, maxHeight: 150 },
  standard: { scale: 100, width: 380, maxHeight: 200 },
  large: { scale: 110, width: 440, maxHeight: 280 },
};

function clampCardLayoutValue(value, min, max, fallback) {
  const n = Math.round(Number(value));
  return Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : fallback;
}

function normalizeCardLayout(layout) {
  const src = layout || {};
  return {
    scale: clampCardLayoutValue(src.scale, 85, 115, CARD_LAYOUT_DEFAULTS.scale),
    textScale: clampCardLayoutValue(src.textScale, 90, 160, CARD_LAYOUT_DEFAULTS.textScale),
    width: clampCardLayoutValue(src.width, 280, 520, CARD_LAYOUT_DEFAULTS.width),
    maxHeight: clampCardLayoutValue(src.maxHeight, 120, 420, CARD_LAYOUT_DEFAULTS.maxHeight),
  };
}

function readCardLayoutInputs() {
  return normalizeCardLayout({
    scale: $("card_scale").value,
    textScale: $("card_text_scale").value,
    width: $("card_width").value,
    maxHeight: $("card_max_height").value,
  });
}

function paintRangeFill(input) {
  const min = Number(input.min);
  const max = Number(input.max);
  const value = Number(input.value);
  const pct = max > min ? ((value - min) / (max - min)) * 100 : 0;
  input.style.setProperty("--fill", `${Math.min(100, Math.max(0, pct)).toFixed(2)}%`);
}

function renderCardLayoutUI() {
  const layout = readCardLayoutInputs();
  $("card_scale_val").textContent = `${layout.scale}%`;
  $("card_text_scale_val").textContent = `${layout.textScale}%`;
  $("card_width_val").textContent = `${layout.width} px`;
  $("card_max_height_val").textContent = `${layout.maxHeight} px`;
  paintRangeFill($("card_scale"));
  paintRangeFill($("card_text_scale"));
  paintRangeFill($("card_width"));
  paintRangeFill($("card_max_height"));
  const matched = Object.keys(CARD_LAYOUT_PRESETS).find((key) => {
    const preset = CARD_LAYOUT_PRESETS[key];
    return (
      preset.scale === layout.scale &&
      preset.width === layout.width &&
      preset.maxHeight === layout.maxHeight
    );
  });
  document.querySelectorAll("[data-card-preset]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.cardPreset === matched);
  });
  $("card-preset-custom").classList.toggle("hidden", !!matched);
}

function setCardLayoutControls(layout) {
  const next = normalizeCardLayout(layout);
  $("card_scale").value = next.scale;
  $("card_text_scale").value = next.textScale;
  $("card_width").value = next.width;
  $("card_max_height").value = next.maxHeight;
  renderCardLayoutUI();
}

// ── 翻译平台元数据与独立配置状态 ──
const PROVIDER_META = [
  {
    id: "siliconflow",
    name: "硅基流动",
    tag: "默认 · 免费混元",
    desc: "原版默认平台：通过 SiliconFlow 的 OpenAI 兼容接口调用腾讯混元翻译模型 tencent/Hunyuan-MT-7B，支持流式逐字、术语表和长文分段。",
    fields: ["key", "base_url", "model"],
    keyLabel: "API Key",
    keyPlaceholder: "sk-...（留空表示保持已保存的 Key 不变）",
    basePlaceholder: "https://api.siliconflow.cn/v1",
    modelPlaceholder: "tencent/Hunyuan-MT-7B",
    site: true,
  },
  {
    id: "mymemory",
    name: "MyMemory",
    tag: "免费 · 免 Key",
    desc: "MyMemory 免费在线翻译接口，无需注册或 API Key，适合不想配置密钥的轻量使用；每日有免费额度，长文会自动分段。",
    fields: [],
    site: true,
    note: "无需配置密钥，直接点击「测试翻译」即可使用。若提示今日免费额度已用完，请明天再试或切换其他平台。术语表仅对大模型平台生效。",
  },
  {
    id: "googlefree",
    name: "谷歌翻译",
    tag: "免费 · 免 Key",
    desc: "Google 翻译网页公共接口（client=gtx），无需 API Key；需要本机网络能够访问 translate.googleapis.com。",
    fields: [],
    site: true,
    warn: true,
    note: "国内网络环境可能无法连接 Google（会提示超时），此时请选择 MyMemory、硅基流动等其他平台。该公共接口不保证长期稳定，术语表不生效。",
  },
  {
    id: "deepl",
    name: "DeepL",
    tag: "高质量翻译 API",
    desc: "DeepL 官方文本翻译 API：免费版 Key（通常以 :fx 结尾）自动使用 api-free.deepl.com，专业版 Key 使用 api.deepl.com。",
    fields: ["key"],
    keyLabel: "DeepL Auth Key",
    keyPlaceholder: "免费版 Key 通常以 :fx 结尾",
    site: true,
    note: "在 DeepL 官网注册并登录后，可在账户页面查看或创建 Auth Key；DeepL API 不支持术语表与逐字流式输出。",
  },
  {
    id: "baidu",
    name: "百度翻译",
    tag: "通用文本翻译",
    desc: "百度翻译开放平台通用文本翻译标准版 API（MD5 签名），需要 AppID 与应用密钥，标准版提供免费额度。",
    fields: ["app_id", "key"],
    appIdLabel: "AppID（应用 ID）",
    appIdPlaceholder: "例如 20231221001912345",
    keyLabel: "应用密钥（App Secret）",
    keyPlaceholder: "填写百度翻译开放平台的应用密钥",
    site: true,
    note: "在百度翻译开放平台创建「通用文本翻译」应用后获取 AppID 与密钥；标准版每月有免费字符额度，超出后需在平台开通付费。术语表不生效。",
  },
  {
    id: "youdao",
    name: "有道翻译",
    tag: "智云文本翻译 v3",
    desc: "有道智云文本翻译 API v3（SHA-256 签名），需要应用 ID（appKey）与应用密钥（appSecret）。",
    fields: ["app_id", "key"],
    appIdLabel: "应用 ID（appKey）",
    appIdPlaceholder: "填写有道智云应用的 appKey",
    keyLabel: "应用密钥（appSecret）",
    keyPlaceholder: "填写有道智云应用的 appSecret",
    site: true,
    note: "在有道智云控制台创建文本翻译应用后获取应用 ID 与应用密钥；新用户通常有免费体验额度，超出后按平台计费。术语表不生效。",
  },
  {
    id: "azure",
    name: "微软翻译",
    tag: "Azure AI Translator",
    desc: "Microsoft Azure AI Translator 文本翻译 v3，需要订阅密钥与资源区域（Region）。",
    fields: ["app_id", "key"],
    appIdLabel: "区域（Region，例如 eastasia）",
    appIdPlaceholder: "eastasia",
    keyLabel: "订阅密钥（Ocp-Apim-Subscription-Key）",
    keyPlaceholder: "填写 Translator 资源的订阅密钥",
    site: true,
    note: "在 Azure 门户创建 Translator 资源，从「密钥和终结点」获取密钥与区域。Azure 按翻译字符数计费（有免费层额度），术语表不生效。",
  },
  {
    id: "deepseek",
    name: "DeepSeek",
    tag: "OpenAI 兼容",
    desc: "DeepSeek 官方 API，使用 OpenAI 兼容的 chat/completions 流式输出，支持术语表与长文分段。",
    fields: ["key", "base_url", "model"],
    keyLabel: "DeepSeek API Key",
    basePlaceholder: "https://api.deepseek.com/v1",
    modelPlaceholder: "deepseek-chat",
    site: true,
  },
  {
    id: "moonshot",
    name: "Kimi (Moonshot)",
    tag: "OpenAI 兼容",
    desc: "Moonshot AI（Kimi）官方 API，OpenAI 兼容 chat/completions 流式输出，支持术语表与长文分段。",
    fields: ["key", "base_url", "model"],
    keyLabel: "Moonshot API Key",
    basePlaceholder: "https://api.moonshot.cn/v1",
    modelPlaceholder: "moonshot-v1-8k",
    site: true,
  },
  {
    id: "openai",
    name: "OpenAI",
    tag: "OpenAI 兼容",
    desc: "OpenAI 官方 API（默认 gpt-4o-mini），使用 chat/completions 流式输出，支持术语表与长文分段。",
    fields: ["key", "base_url", "model"],
    keyLabel: "OpenAI API Key",
    basePlaceholder: "https://api.openai.com/v1",
    modelPlaceholder: "gpt-4o-mini",
    site: true,
  },
  {
    id: "custom",
    name: "自定义",
    tag: "OpenAI 兼容",
    desc: "接入任意 OpenAI 兼容接口（自建 One API、vLLM、Ollama 网关等），支持自定义 Base URL、模型与可选密钥。",
    fields: ["key", "base_url", "model"],
    keyLabel: "API Key（可选）",
    keyPlaceholder: "自建无鉴权服务可留空",
    basePlaceholder: "http://127.0.0.1:3000/v1",
    modelPlaceholder: "gpt-4o-mini",
    keyOptional: true,
    site: false,
    note: "Base URL 填写到 /v1 层级（例如 http://127.0.0.1:3000/v1），程序会请求 {Base URL}/chat/completions；术语表与分段规则与硅基流动相同。",
  },
];
const PROVIDER_BY_ID = Object.fromEntries(PROVIDER_META.map((p) => [p.id, p]));
let activeProvider = "siliconflow";
let providerState = {};

function ensureProviderState(id) {
  if (!providerState[id]) {
    providerState[id] = {
      base_url: "",
      model: "",
      app_id: "",
      api_key_configured: false,
      api_key_hint: "",
      draftKey: "",
      clearPending: false,
    };
  }
  return providerState[id];
}

function syncActiveProviderForm() {
  const st = ensureProviderState(activeProvider);
  st.base_url = $("base_url").value.trim();
  st.model = $("model").value.trim();
  st.app_id = $("app_id").value.trim();
  st.draftKey = $("api_key").value.trim();
  st.clearPending = !!clearKeyPending;
}

function updateKeyUi() {
  const meta = PROVIDER_BY_ID[activeProvider];
  const st = ensureProviderState(activeProvider);
  const hasSaved = !!st.api_key_configured;
  $("btn-clear-key").disabled = !hasSaved || !!st.draftKey || !!st.clearPending;
  $("btn-clear-key").textContent = "清除已保存的 Key";
  let hint;
  if (st.clearPending) {
    hint = "点击「保存并应用」后将清除该平台已保存的 Key";
  } else if (st.draftKey) {
    hint = "保存后会用这里的新 Key 替换该平台旧 Key";
  } else if (hasSaved) {
    hint = `${st.api_key_hint || "已保存"}；留空表示不修改，输入新 Key 可替换`;
  } else if (meta && meta.keyOptional) {
    hint = "未配置（可选）";
  } else if (meta && !meta.fields.includes("key")) {
    hint = "该平台无需 API Key";
  } else {
    hint = "尚未配置 API Key";
  }
  $("key-hint").textContent = hint;
}

function renderProviderList() {
  const list = $("provider-list");
  list.innerHTML = "";
  for (const meta of PROVIDER_META) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "provider-chip" + (meta.id === activeProvider ? " active" : "");
    btn.dataset.provider = meta.id;
    const configured = !!(providerState[meta.id] && providerState[meta.id].api_key_configured);
    btn.title = meta.desc;
    btn.innerHTML =
      `<span class="provider-name">${escapeHtml(meta.name)}${configured ? " ✓" : ""}</span>` +
      `<span class="provider-tag">${escapeHtml(meta.tag)}</span>`;
    list.appendChild(btn);
  }
}

function renderProviderPanel() {
  const meta = PROVIDER_BY_ID[activeProvider] || PROVIDER_META[0];
  const st = ensureProviderState(meta.id);
  $("provider-title").textContent = meta.name;
  $("provider-badge").textContent = meta.tag;
  $("provider-desc").textContent = meta.desc;
  $("btn-provider-site").classList.toggle("hidden", meta.site === false);
  $("field-key").classList.toggle("hidden", !meta.fields.includes("key"));
  $("field-app-id").classList.toggle("hidden", !meta.fields.includes("app_id"));
  $("field-base-url").classList.toggle("hidden", !meta.fields.includes("base_url"));
  $("field-model").classList.toggle("hidden", !meta.fields.includes("model"));
  $("key-label").textContent = meta.keyLabel || "API Key";
  $("api_key").placeholder = meta.keyPlaceholder || "留空表示保持已保存的 Key 不变";
  $("app-id-label").textContent = meta.appIdLabel || "AppID（应用 ID）";
  $("app_id").placeholder = meta.appIdPlaceholder || "填写平台控制台的 AppID / 区域";
  $("base_url").placeholder = meta.basePlaceholder || "https://.../v1";
  $("model").placeholder = meta.modelPlaceholder || "";
  $("api_key").value = st.draftKey || "";
  $("base_url").value = st.base_url || "";
  $("model").value = st.model || "";
  $("app_id").value = st.app_id || "";
  clearKeyPending = !!st.clearPending;
  updateKeyUi();
  const note = $("provider-note");
  note.textContent = meta.note || "";
  note.className = "hint provider-note" + (meta.warn ? " provider-warn" : "") + (meta.note ? "" : " hidden");
  $("test-status").className = "test-status";
  $("test-status").textContent = `使用当前「${meta.name}」表单里的参数发起一次真实请求。`;
}

function selectProvider(id) {
  if (!PROVIDER_BY_ID[id] || id === activeProvider) return;
  syncActiveProviderForm();
  activeProvider = id;
  renderProviderList();
  renderProviderPanel();
  markDirty();
}

$("provider-list").addEventListener("click", (e) => {
  const btn = e.target.closest ? e.target.closest("button[data-provider]") : null;
  if (btn) selectProvider(btn.dataset.provider);
});

$("btn-provider-site").addEventListener("click", async () => {
  try {
    await invoke("open_provider_url", { provider: activeProvider });
  } catch (e) {
    $("test-status").className = "test-status err";
    $("test-status").textContent = String(e);
  }
});

// ── 快捷键录制 ──
function setHotkeyFeedback(text, isError = false) {
  const box = $("hotkey-feedback");
  if (!box) return;
  box.textContent = text || "";
  box.className = "hotkey-feedback" + (isError ? " error" : "") + (text ? "" : " hidden");
}

function renderHotkeyChord(id) {
  const btn = document.querySelector(`[data-record-hotkey="${id}"]`);
  if (!btn) return;
  btn.innerHTML = "";
  if (recordingHotkey === id) {
    btn.classList.add("recording");
    const state = document.createElement("span");
    state.className = "rec-state";
    state.textContent = "按下组合键…（Esc 取消）";
    btn.appendChild(state);
    return;
  }
  btn.classList.remove("recording");
  const value = ($(id)?.value || "").trim();
  if (!value) {
    const state = document.createElement("span");
    state.className = "rec-state empty";
    state.textContent = "点击设置快捷键";
    btn.appendChild(state);
    return;
  }
  const chord = document.createElement("span");
  chord.className = "chord";
  value.split("+").forEach((part, index) => {
    if (index > 0) {
      const plus = document.createElement("i");
      plus.textContent = "+";
      chord.appendChild(plus);
    }
    const k = document.createElement("kbd");
    k.textContent = part.trim();
    chord.appendChild(k);
  });
  btn.appendChild(chord);
}

function renderSideHotkey() {
  const box = $("side-hotkey-chips");
  if (!box) return;
  box.innerHTML = "";
  const value = ($("hotkey_translate")?.value || "").trim();
  if (!value) {
    const none = document.createElement("span");
    none.className = "side-disabled";
    none.textContent = "未设置";
    box.appendChild(none);
    return;
  }
  value.split("+").forEach((part, index) => {
    if (index > 0) {
      const plus = document.createElement("i");
      plus.textContent = "+";
      box.appendChild(plus);
    }
    const k = document.createElement("kbd");
    k.textContent = part.trim();
    box.appendChild(k);
  });
}

function renderAllHotkeyUI() {
  for (const id of Object.keys(HOTKEY_DEFAULTS)) renderHotkeyChord(id);
  renderSideHotkey();
}

function stopHotkeyRecording() {
  if (!recordingHotkey) return;
  const id = recordingHotkey;
  recordingHotkey = null;
  const input = $(id);
  if (input) {
    input.classList.remove("recording");
    input.placeholder = "未设置";
  }
  const btn = document.querySelector(`[data-record-hotkey="${id}"]`);
  if (btn) btn.classList.remove("recording");
  document.querySelectorAll(".hotkey-item.recording").forEach((item) => item.classList.remove("recording"));
  renderHotkeyChord(id);
}

function normalizeHotkeyMainKey(e) {
  const code = e.code || "";
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^Numpad[0-9]$/.test(code)) return code.slice(-1);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code;
  const map = {
    Space: "Space",
    Tab: "Tab",
    Enter: "Enter",
    NumpadEnter: "Enter",
    Backspace: "Backspace",
    Delete: "Delete",
    Insert: "Insert",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
  };
  if (code && map[code]) return map[code];
  const key = e.key || "";
  if (key === " " || key === "Spacebar") return "Space";
  if (key === "Esc") return "Esc";
  if (key === "Enter") return "Enter";
  if (key === "Tab") return "Tab";
  if (key === "Backspace") return "Backspace";
  if (key === "Delete") return "Delete";
  if (key === "Insert") return "Insert";
  if (key === "Home") return "Home";
  if (key === "End") return "End";
  if (key === "PageUp") return "PageUp";
  if (key === "PageDown") return "PageDown";
  if (key === "ArrowUp") return "Up";
  if (key === "ArrowDown") return "Down";
  if (key === "ArrowLeft") return "Left";
  if (key === "ArrowRight") return "Right";
  if (/^F([1-9]|1[0-9]|2[0-4])$/i.test(key)) return key.toUpperCase();
  if (key.length === 1 && /[a-z0-9]/i.test(key)) return key.toUpperCase();
  return null;
}

function startHotkeyRecording(id, toggle = false) {
  if (!HOTKEY_LABELS[id]) return;
  if (recordingHotkey === id) {
    if (toggle) {
      stopHotkeyRecording();
      setHotkeyFeedback("已取消录制。");
    }
    return;
  }
  stopHotkeyRecording();
  recordingHotkey = id;
  const input = $(id);
  const btn = document.querySelector(`[data-record-hotkey="${id}"]`);
  input.classList.add("recording");
  input.placeholder = "请按下组合键…";
  input.blur();
  if (btn) btn.classList.add("recording");
  const row = input.closest(".hotkey-item");
  if (row) row.classList.add("recording");
  renderHotkeyChord(id);
  setHotkeyFeedback(`正在为「${HOTKEY_LABELS[id]}」录制快捷键：请同时按下至少一个修饰键（Ctrl / Alt / Shift / Win）和一个主键；按 Esc 取消。`);
}

function onHotkeyKeyDown(e) {
  if (!recordingHotkey) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.repeat) return;
  const id = recordingHotkey;
  const mods = [];
  if (e.ctrlKey) mods.push("Ctrl");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Win");
  const modifierKeys = new Set(["Control", "Shift", "Alt", "Meta", "AltGraph", "OS", "Win"]);
  if (modifierKeys.has(e.key)) {
    const state = document.querySelector(`[data-record-hotkey="${id}"] .rec-state`);
    if (state) state.textContent = mods.length ? `${mods.join(" + ")} + …` : "请按下组合键…（Esc 取消）";
    return;
  }
  if (e.key === "Escape" && !mods.length) {
    stopHotkeyRecording();
    setHotkeyFeedback("已取消录制。");
    return;
  }
  const main = normalizeHotkeyMainKey(e);
  if (!main) {
    setHotkeyFeedback("不支持的按键：请使用字母、数字、F1–F24、空格、方向键、Tab、Enter、Esc 等主键。", true);
    return;
  }
  if (!mods.length) {
    setHotkeyFeedback("至少需要按住一个修饰键：Ctrl / Alt / Shift / Win。", true);
    return;
  }
  const combo = [...mods, main].join("+");
  const conflictId = Object.keys(HOTKEY_DEFAULTS).find(
    (other) => other !== id && $(other).value.trim().toUpperCase() === combo.toUpperCase()
  );
  if (conflictId) {
    setHotkeyFeedback(`「${combo}」已被「${HOTKEY_LABELS[conflictId]}」使用，请换一个组合键。`, true);
    return;
  }
  $(id).value = combo;
  stopHotkeyRecording();
  if (id === "hotkey_translate") renderSideHotkey();
  markDirty();
  setHotkeyFeedback(`已记录「${HOTKEY_LABELS[id]}」：${combo}。点击右下角「保存并应用」后生效；如被其他软件占用会注册失败并写入调试日志。`);
}

document.addEventListener("keydown", onHotkeyKeyDown, true);

document.querySelectorAll("[data-record-hotkey]").forEach((btn) => {
  btn.addEventListener("click", () => startHotkeyRecording(btn.dataset.recordHotkey, true));
});

document.querySelectorAll("[data-clear-hotkey]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const id = btn.dataset.clearHotkey;
    if (recordingHotkey === id) stopHotkeyRecording();
    $(id).value = "";
    renderHotkeyChord(id);
    if (id === "hotkey_translate") renderSideHotkey();
    markDirty();
    setHotkeyFeedback(`已清除「${HOTKEY_LABELS[id]}」的快捷键，点击「保存并应用」后禁用。`);
  });
});

$("btn-reset-hotkeys").addEventListener("click", () => {
  stopHotkeyRecording();
  for (const [id, combo] of Object.entries(HOTKEY_DEFAULTS)) {
    $(id).value = combo;
  }
  renderAllHotkeyUI();
  markDirty();
  setHotkeyFeedback("已恢复默认快捷键，点击「保存并应用」后生效。");
});

function setSaveStatus(text, cls = "") {
  const el = $("save-status");
  const label = $("save-status-text");
  let state = "idle";
  if (cls === "err" || text.includes("失败")) state = "err";
  else if (cls === "ok") state = "ok";
  else if (text.includes("正在")) state = "busy";
  else if (text.includes("未保存")) state = "dirty";
  else if (text) state = "ok";
  el.className = "save-status " + state;
  if (label) label.textContent = text || "已保存";
  else el.textContent = text || "已保存";
}

function setAboutStatus(text, cls = "") {
  const el = $("about-status");
  el.textContent = text;
  el.className = "hint" + (cls ? " " + cls : "");
}

const TARGET_LABELS = {
  auto: "自动",
  zh: "中文",
  en: "英文",
  ja: "日文",
  ko: "韩文",
  fr: "法文",
  de: "德文",
  es: "西班牙文",
  ru: "俄文",
};

function escapeHtml(value) {
  return String(value)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

// ── 顶部标题与页签切换 ──
const PAGE_META = {
  general: { title: "通用", subtitle: "控制触发方式、外观、搜索与启动行为" },
  actions: { title: "动作", subtitle: "选择卡片动作并调整显示顺序" },
  hotkeys: { title: "快捷键", subtitle: "全局快捷键与录制组合键" },
  translate: { title: "翻译", subtitle: "多平台翻译、密钥与长文设置" },
  history: { title: "记录", subtitle: "翻译历史与收藏" },
  about: { title: "关于", subtitle: "版本信息、数据目录与自动更新" },
};

function setPageHeader(name) {
  const meta = PAGE_META[name] || PAGE_META.general;
  const title = $("page-title");
  const subtitle = $("page-subtitle");
  if (title) title.textContent = meta.title;
  if (subtitle) subtitle.textContent = meta.subtitle;
}

document.querySelectorAll(".tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    stopHotkeyRecording();
    document.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
    document.querySelectorAll(".pane").forEach((p) => p.classList.remove("active"));
    tab.classList.add("active");
    $("pane-" + tab.dataset.tab).classList.add("active");
    $("content").scrollTop = 0;
    setPageHeader(tab.dataset.tab);
    if (tab.dataset.tab === "history") loadHistory();
    if (tab.dataset.tab === "about") loadUpdateStatus();
  });
});

// ── 动作列表 ──
function renderActions() {
  const list = $("actions-list");
  list.innerHTML = "";
  actionState.forEach((item, index) => {
    const meta = ACTION_META[item.id] || { label: item.id, desc: "", icon: "" };
    const row = document.createElement("div");
    row.className = "action-row";
    row.innerHTML =
      `<label class="action-check"><input type="checkbox" data-id="${item.id}" ${item.enabled ? "checked" : ""} /></label>` +
      `<span class="action-icon">${meta.icon}</span>` +
      `<div class="action-text"><div class="row-title">${meta.label}</div><div class="row-desc">${meta.desc}</div></div>` +
      `<div class="action-order">` +
      `<button type="button" class="btn ghost small" data-move="${index}" data-dir="-1" ${index === 0 ? "disabled" : ""} title="上移">↑</button>` +
      `<button type="button" class="btn ghost small" data-move="${index}" data-dir="1" ${index === actionState.length - 1 ? "disabled" : ""} title="下移">↓</button>` +
      `</div>`;
    list.appendChild(row);
  });
}

$("actions-list").addEventListener("change", (e) => {
  const id = e.target && e.target.dataset ? e.target.dataset.id : null;
  if (!id) return;
  const item = actionState.find((a) => a.id === id);
  if (item) item.enabled = !!e.target.checked;
  markDirty();
});

$("actions-list").addEventListener("click", (e) => {
  const btn = e.target.closest ? e.target.closest("button[data-move]") : null;
  if (!btn || btn.disabled) return;
  const index = Number(btn.dataset.move);
  const dir = Number(btn.dataset.dir);
  const target = index + dir;
  if (target < 0 || target >= actionState.length) return;
  const tmp = actionState[index];
  actionState[index] = actionState[target];
  actionState[target] = tmp;
  renderActions();
  markDirty();
});

// ── 填充表单 ──
function populate(view) {
  stopHotkeyRecording();
  setHotkeyFeedback("");
  $("trigger_drag").checked = !!view.trigger_drag;
  $("trigger_double_click").checked = !!view.trigger_double_click;
  $("min_drag_px").value = view.min_drag_px;
  $("theme").value = view.theme;
  const cardColor = view.card_color === "blue" ? "blue" : "mono";
  $("card_color").value = cardColor;
  applyColorScheme(cardColor);
  setCardLayoutControls({
    scale: view.card_scale,
    textScale: view.card_text_scale,
    width: view.card_width,
    maxHeight: view.card_max_height,
  });
  $("search_engine").value = view.search_engine;
  $("autostart").checked = !!view.autostart;
  $("blacklist").value = (view.blacklist || []).join("\n");
  $("prefer_uia").checked = view.prefer_uia !== false;

  $("target_lang").value = view.target_lang || "auto";
  $("timeout_secs").value = view.timeout_secs;
  $("glossary").value = (view.glossary || []).join("\n");
  $("translate_chunk_chars").value = view.translate_chunk_chars ?? 0;
  $("save_history").checked = view.save_history !== false;
  $("hotkey_translate").value = view.hotkey_translate || "";
  $("hotkey_speak").value = view.hotkey_speak || "";
  $("hotkey_settings").value = view.hotkey_settings || "";
  renderAllHotkeyUI();
  $("auto_check_update").checked = view.auto_check_update !== false;

  providerState = {};
  const providers = view.providers || {};
  for (const meta of PROVIDER_META) {
    const p = providers[meta.id] || {};
    providerState[meta.id] = {
      base_url: p.base_url || "",
      model: p.model || "",
      app_id: p.app_id || "",
      api_key_configured: !!p.api_key_configured,
      api_key_hint: p.api_key_hint || "",
      draftKey: "",
      clearPending: false,
    };
  }
  activeProvider = PROVIDER_BY_ID[view.translate_provider] ? view.translate_provider : "siliconflow";
  clearKeyPending = false;
  renderProviderList();
  renderProviderPanel();

  actionState = (view.actions || []).map((a) => ({ id: a.id, enabled: !!a.enabled }));
  renderActions();
}

function markDirty() {
  if (!saving) setSaveStatus("有未保存的修改");
}

// ── 收集表单 ──
function collectUpdate() {
  syncActiveProviderForm();
  const providerConfigs = {};
  const providerKeys = {};
  const clearProviderKeys = [];
  for (const meta of PROVIDER_META) {
    const st = ensureProviderState(meta.id);
    providerConfigs[meta.id] = {
      base_url: st.base_url || "",
      model: st.model || "",
      app_id: st.app_id || "",
    };
    if (st.draftKey) providerKeys[meta.id] = st.draftKey;
    if (st.clearPending) clearProviderKeys.push(meta.id);
  }
  const update = {
    translate_provider: activeProvider,
    provider_configs: providerConfigs,
    timeout_secs: Number($("timeout_secs").value) || 30,
    trigger_drag: $("trigger_drag").checked,
    trigger_double_click: $("trigger_double_click").checked,
    min_drag_px: Number($("min_drag_px").value) || 5,
    blacklist: $("blacklist")
      .value.split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean),
    prefer_uia: $("prefer_uia").checked,
    theme: $("theme").value,
    card_color: $("card_color").value,
    card_scale: readCardLayoutInputs().scale,
    card_text_scale: readCardLayoutInputs().textScale,
    card_width: readCardLayoutInputs().width,
    card_max_height: readCardLayoutInputs().maxHeight,
    target_lang: $("target_lang").value,
    search_engine: $("search_engine").value,
    glossary: $("glossary")
      .value.split(/\r?\n/)
      .map((s) => s.trim())
      .filter(Boolean),
    translate_chunk_chars: Math.max(0, Math.floor(Number($("translate_chunk_chars").value) || 0)),
    save_history: $("save_history").checked,
    hotkey_translate: $("hotkey_translate").value.trim(),
    hotkey_speak: $("hotkey_speak").value.trim(),
    hotkey_settings: $("hotkey_settings").value.trim(),
    auto_check_update: $("auto_check_update").checked,
    actions: actionState.map((a) => ({ id: a.id, enabled: !!a.enabled })),
    autostart: $("autostart").checked,
  };
  if (Object.keys(providerKeys).length) update.provider_keys = providerKeys;
  if (clearProviderKeys.length) update.clear_provider_keys = clearProviderKeys;
  return update;
}

// ── 保存 ──
async function save() {
  if (saving) return;
  saving = true;
  const btn = $("btn-save");
  btn.disabled = true;
  setSaveStatus("正在保存…");
  try {
    const view = await invoke("save_settings", { update: collectUpdate() });
    populate(view);
    setSaveStatus("已保存并应用", "ok");
  } catch (e) {
    setSaveStatus("保存失败：" + String(e), "err");
  } finally {
    saving = false;
    btn.disabled = false;
  }
}

$("btn-save").addEventListener("click", save);
$("content").addEventListener("input", markDirty);
$("content").addEventListener("change", markDirty);

$("card_color").addEventListener("change", () => {
  applyColorScheme($("card_color").value);
  markDirty();
});

["card_scale", "card_text_scale", "card_width", "card_max_height"].forEach((id) => {
  $(id).addEventListener("input", () => {
    renderCardLayoutUI();
    markDirty();
  });
});

document.querySelectorAll("[data-card-preset]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const preset = CARD_LAYOUT_PRESETS[btn.dataset.cardPreset];
    if (!preset) return;
    setCardLayoutControls({ ...readCardLayoutInputs(), ...preset });
    markDirty();
  });
});

$("btn-reset-card-layout").addEventListener("click", () => {
  setCardLayoutControls(CARD_LAYOUT_DEFAULTS);
  markDirty();
});

$("api_key").addEventListener("input", () => {
  const st = ensureProviderState(activeProvider);
  st.draftKey = $("api_key").value.trim();
  if (st.draftKey) st.clearPending = false;
  clearKeyPending = !!st.clearPending;
  updateKeyUi();
  markDirty();
});

$("btn-clear-key").addEventListener("click", () => {
  if ($("btn-clear-key").disabled) return;
  const st = ensureProviderState(activeProvider);
  st.draftKey = "";
  st.clearPending = true;
  clearKeyPending = true;
  $("api_key").value = "";
  updateKeyUi();
  markDirty();
});

$("base_url").addEventListener("input", () => {
  const st = ensureProviderState(activeProvider);
  st.base_url = $("base_url").value.trim();
});

$("model").addEventListener("input", () => {
  const st = ensureProviderState(activeProvider);
  st.model = $("model").value.trim();
});

$("app_id").addEventListener("input", () => {
  const st = ensureProviderState(activeProvider);
  st.app_id = $("app_id").value.trim();
});

// ── 测试翻译 ──
$("btn-test").addEventListener("click", async () => {
  const btn = $("btn-test");
  const status = $("test-status");
  btn.disabled = true;
  status.className = "test-status";
  status.textContent = "请求中，请稍候…";
  try {
    syncActiveProviderForm();
    const meta = PROVIDER_BY_ID[activeProvider] || PROVIDER_META[0];
    const req = {
      provider: activeProvider,
      api_key: $("api_key").value.trim() || null,
      app_id: meta.fields.includes("app_id") ? $("app_id").value.trim() || null : null,
      base_url: meta.fields.includes("base_url") ? $("base_url").value.trim() || null : null,
      model: meta.fields.includes("model") ? $("model").value.trim() || null : null,
      target_lang: $("target_lang").value,
      text: $("test_text").value,
    };
    const out = await invoke("test_translation", { req });
    status.className = "test-status ok";
    status.textContent = "译文：" + out;
  } catch (e) {
    status.className = "test-status err";
    status.textContent = "失败：" + String(e);
  } finally {
    btn.disabled = false;
  }
});

$("btn-clear-cache").addEventListener("click", async () => {
  const status = $("test-status");
  status.className = "test-status";
  status.textContent = "正在清除…";
  try {
    const n = await invoke("clear_translate_cache");
    status.className = "test-status ok";
    status.textContent = `已清除内存翻译缓存（${n} 条）。下次相同文本会重新请求模型。`;
  } catch (e) {
    status.className = "test-status err";
    status.textContent = "清除失败：" + String(e);
  }
});

// ── 记录页 ──
function formatTime(ms) {
  try {
    const d = new Date(ms);
    const pad = (n) => String(n).padStart(2, "0");
    return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
  } catch (e) {
    return "";
  }
}

function renderHistory() {
  const list = $("history-list");
  const summary = $("history-summary");
  const entries = historyData.entries || [];
  summary.textContent = `共 ${historyData.total || 0} 条 · 收藏 ${historyData.favorites || 0} 条`;
  list.innerHTML = "";
  if (!entries.length) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.textContent = "还没有翻译记录。选中文字并点击卡片上的「翻译」，成功的译文会出现在这里。";
    list.appendChild(empty);
    return;
  }
  for (const entry of entries) {
    const item = document.createElement("div");
    item.className = "history-item" + (entry.favorite ? " fav" : "");
    item.dataset.id = entry.id;

    const top = document.createElement("div");
    top.className = "history-top";
    const meta = document.createElement("span");
    meta.className = "history-meta";
    meta.textContent = `${formatTime(entry.created_at)} · ${TARGET_LABELS[entry.target_lang] || entry.target_lang} · ${entry.model}`;
    const actions = document.createElement("div");
    actions.className = "history-actions";

    const favBtn = document.createElement("button");
    favBtn.type = "button";
    favBtn.className = "btn ghost small fav-btn" + (entry.favorite ? " active" : "");
    favBtn.dataset.action = "fav";
    favBtn.textContent = entry.favorite ? "★ 已收藏" : "☆ 收藏";
    const copyBtn = document.createElement("button");
    copyBtn.type = "button";
    copyBtn.className = "btn ghost small";
    copyBtn.dataset.action = "copy";
    copyBtn.textContent = "复制译文";
    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "btn ghost small";
    delBtn.dataset.action = "delete";
    delBtn.textContent = "删除";
    actions.append(favBtn, copyBtn, delBtn);
    top.append(meta, actions);

    const source = document.createElement("div");
    source.className = "history-source";
    source.textContent = entry.source;
    const translation = document.createElement("div");
    translation.className = "history-translation";
    translation.textContent = entry.translation;

    item.append(top, source, translation);
    list.appendChild(item);
  }
}

async function loadHistory() {
  try {
    historyData = await invoke("get_history");
    renderHistory();
  } catch (e) {
    $("history-summary").textContent = "加载历史失败：" + String(e);
  }
}

$("history-list").addEventListener("click", async (e) => {
  const btn = e.target.closest ? e.target.closest("button[data-action]") : null;
  if (!btn) return;
  const item = btn.closest(".history-item");
  if (!item) return;
  const id = item.dataset.id;
  const action = btn.dataset.action;
  try {
    if (action === "fav") {
      await invoke("set_history_favorite", { req: { id } });
      await loadHistory();
    } else if (action === "copy") {
      const entry = (historyData.entries || []).find((x) => x.id === id);
      if (!entry) return;
      await invoke("copy_text", { text: entry.translation });
      btn.textContent = "已复制";
      btn.disabled = true;
      setTimeout(() => {
        btn.textContent = "复制译文";
        btn.disabled = false;
      }, 1300);
    } else if (action === "delete") {
      await invoke("delete_history", { id });
      await loadHistory();
    }
  } catch (err) {
    $("history-summary").textContent = "操作失败：" + String(err);
  }
});

$("btn-clear-history").addEventListener("click", async () => {
  try {
    const n = await invoke("clear_history");
    await loadHistory();
    $("history-summary").textContent = `已清除 ${n} 条非收藏记录 · 保留 ${historyData.favorites || 0} 条收藏`;
  } catch (e) {
    $("history-summary").textContent = "清空失败：" + String(e);
  }
});

// ── 自动更新 ──
let currentUpdateStatus = null;
let updateBusy = false;

function renderUpdateStatus(st) {
  const status = $("update-status");
  const meta = $("update-meta");
  const notes = $("update-notes");
  const btnDownload = $("btn-download-update");
  const btnInstall = $("btn-install-update");
  const btnCheck = $("btn-check-update");
  if (!st) {
    status.className = "update-status";
    status.textContent = "尚未检查更新";
    meta.textContent = "";
    notes.classList.add("hidden");
    btnDownload.classList.add("hidden");
    btnInstall.classList.add("hidden");
    return;
  }
  currentUpdateStatus = st;
  const cur = st.current_version || "";
  if (st.error && !st.latest_version) {
    status.className = "update-status error";
    status.textContent = st.error;
  } else if (st.available) {
    status.className = "update-status available";
    status.textContent = `发现新版本 v${st.latest_version}（当前 v${cur}）${st.force_update ? " · 强制更新" : ""}`;
  } else {
    status.className = "update-status";
    status.textContent = `已是最新版本 v${cur}`;
  }
  const lines = [];
  if (st.latest_version) lines.push(`最新版本：v${st.latest_version} · 当前版本：v${cur}`);
  if (st.published_at) lines.push(`发布时间：${st.published_at}`);
  if (st.asset_name) {
    const size = st.asset_size ? `（${(Number(st.asset_size) / 1048576).toFixed(2)} MB）` : "";
    lines.push(`安装包：${st.asset_name}${size}`);
  }
  if (st.download_ready) lines.push(`已下载完成：${st.downloaded_path || ""}`);
  if (st.error && st.latest_version) lines.push(`最近错误：${st.error}`);
  if (st.checked_at) lines.push(`检查时间：${formatTime(st.checked_at)}${st.source ? " · 来源 " + st.source : ""}`);
  meta.textContent = lines.join("\n");
  if (st.notes) {
    notes.textContent = st.notes;
    notes.classList.remove("hidden");
  } else {
    notes.classList.add("hidden");
  }
  btnDownload.classList.toggle("hidden", !(st.available && !st.download_ready));
  btnInstall.classList.toggle("hidden", !st.download_ready);
  btnDownload.disabled = updateBusy;
  btnInstall.disabled = updateBusy;
  btnCheck.disabled = updateBusy;
}

async function loadUpdateStatus() {
  try {
    const st = await invoke("get_update_status");
    renderUpdateStatus(st);
  } catch (e) {
    $("update-status").textContent = "读取更新状态失败：" + String(e);
    $("update-status").className = "update-status error";
  }
}

async function checkForUpdate() {
  if (updateBusy) return;
  updateBusy = true;
  $("btn-check-update").disabled = true;
  $("update-status").className = "update-status";
  $("update-status").textContent = "正在检查更新…";
  $("update-meta").textContent = "正在访问 BumpAPI 版本服务并校验 ECDSA P-256 签名…";
  try {
    const st = await invoke("check_for_update");
    updateBusy = false;
    renderUpdateStatus(st);
  } catch (e) {
    updateBusy = false;
    renderUpdateStatus({ current_version: "", error: String(e) });
  }
}

$("btn-check-update").addEventListener("click", checkForUpdate);

$("btn-download-update").addEventListener("click", async () => {
  if (updateBusy) return;
  updateBusy = true;
  renderUpdateStatus(currentUpdateStatus);
  $("update-status").className = "update-status";
  $("update-status").textContent = "正在下载更新安装包…";
  try {
    const st = await invoke("download_update");
    updateBusy = false;
    renderUpdateStatus(st);
    if (st && st.download_ready) {
      $("update-status").textContent = `更新 v${st.latest_version} 已下载并通过校验，可点击「重启并安装」`;
      $("update-status").className = "update-status available";
    }
  } catch (e) {
    updateBusy = false;
    if (currentUpdateStatus) {
      currentUpdateStatus.error = String(e);
      renderUpdateStatus(currentUpdateStatus);
    } else {
      renderUpdateStatus({ current_version: "", error: String(e) });
    }
  }
});

$("btn-install-update").addEventListener("click", async () => {
  if (updateBusy) return;
  updateBusy = true;
  renderUpdateStatus(currentUpdateStatus);
  $("update-status").className = "update-status available";
  $("update-status").textContent = "即将退出并在后台安装更新，完成后会自动重启…";
  try {
    await invoke("install_downloaded_update");
  } catch (e) {
    updateBusy = false;
    $("update-status").className = "update-status error";
    $("update-status").textContent = "启动安装失败：" + String(e);
  }
});

$("btn-release-page").addEventListener("click", async () => {
  try {
    await invoke("open_release_page");
  } catch (e) {
    $("update-status").className = "update-status error";
    $("update-status").textContent = String(e);
  }
});

listen("update-status", (event) => {
  updateBusy = false;
  renderUpdateStatus(event.payload);
});

listen("open-settings-tab", (event) => {
  const name = event.payload;
  const tab = document.querySelector(`.tab[data-tab="${name}"]`);
  if (tab) tab.click();
});

// ── 关于页操作 ──
$("btn-open-data").addEventListener("click", async () => {
  try {
    await invoke("open_data_dir");
    setAboutStatus("已打开数据目录");
  } catch (e) {
    setAboutStatus(String(e), "err");
  }
});

$("btn-admin").addEventListener("click", async () => {
  setAboutStatus("正在请求管理员权限…");
  try {
    await invoke("restart_as_admin");
    setAboutStatus("已请求管理员权限，旧实例即将退出。");
  } catch (e) {
    setAboutStatus(String(e), "err");
  }
});

$("btn-quit").addEventListener("click", () => {
  invoke("quit_app").catch(() => {});
});

document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
    e.preventDefault();
    save();
  }
});

// ── 初始化 ──
async function init() {
  try {
    const [view, info] = await Promise.all([invoke("get_settings"), invoke("get_app_info")]);
    populate(view);
    $("brand-version").textContent = "v" + info.version;
    $("about-version").textContent = "v" + info.version;
    $("about-exe").textContent = info.exe_path;
    $("about-data").textContent = info.data_dir;
    setSaveStatus("");
    loadUpdateStatus();
  } catch (e) {
    setSaveStatus("加载设置失败：" + String(e), "err");
  }
}

init();
