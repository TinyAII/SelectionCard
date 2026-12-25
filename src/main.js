/* 划词卡片前端逻辑（v2）：动态动作条、固定、翻译结果操作、主题 */
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const wrap = document.getElementById("wrap");
const panel = document.getElementById("panel");
const panelTitle = document.getElementById("panel-title");
const panelBody = document.getElementById("panel-body");
const actionsEl = document.getElementById("actions");
const btnPin = document.getElementById("btn-pin");
const btnCopyResult = document.getElementById("btn-copy-result");
const btnRetry = document.getElementById("btn-retry");
const btnDrag = document.getElementById("btn-drag");

const ACTION_DEFS = {
  copy: {
    label: "复制",
    title: "复制选中文字",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2" /><path d="M5 15V5a2 2 0 0 1 2-2h10" /></svg>',
  },
  translate: {
    label: "翻译",
    title: "翻译选中文字",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 5h9M7.5 3v2M5 5c.6 3.2 2.6 6.2 5.5 8M10.5 5c-.7 3.4-2.8 6.6-5.6 8.8" /><path d="M13 20l4-9 4 9M14.6 17h4.8" /></svg>',
  },
  search: {
    label: "搜索",
    title: "用默认搜索引擎搜索选中文字",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5" /><path d="M16 16l4.5 4.5" /></svg>',
  },
  speak: {
    label: "朗读",
    title: "用系统语音朗读选中文字",
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 9.5h3l4.5-4v13l-4.5-4H4z" /><path d="M15 9a4.2 4.2 0 0 1 0 6M17.8 6.4a8 8 0 0 1 0 11.2" /></svg>',
  },
};

let settings = {
  theme: "system",
  actions: [
    { id: "copy", enabled: true },
    { id: "translate", enabled: true },
    { id: "search", enabled: true },
    { id: "speak", enabled: true },
  ],
};

let currentText = "";
let currentTranslation = "";
let version = -1;
let panelOpen = false;
let translating = false;
let resultState = "idle"; // idle | loading | success | error
let pinned = false;
let copyTimer = null;
let copyResultTimer = null;
let searchTimer = null;
let speakTimer = null;
let lastReportedSize = "";
let requestSeq = 0;
let activeRequestId = null;
let streamQueue = [];
let streamTimer = null;
let streamShownText = "";
let streamFinalResult = null;
let streamFinalizePending = false;
let streamGotDelta = false;
let dragging = false;
let dragPointerId = null;
let dragMoveQueued = false;

// ── 流式逐字打字机 ──
function clearTypewriter() {
  if (streamTimer) {
    clearInterval(streamTimer);
    streamTimer = null;
  }
  streamQueue = [];
  streamShownText = "";
  streamFinalResult = null;
  streamFinalizePending = false;
  streamGotDelta = false;
}

function finalizeSuccess(result) {
  clearTypewriter();
  translating = false;
  resultState = "success";
  currentTranslation = result;
  panelTitle.textContent = "翻译";
  panelBody.className = "";
  panelBody.textContent = result;
  btnCopyResult.classList.remove("ok");
  btnCopyResult.textContent = "复制译文";
  btnCopyResult.classList.remove("hidden");
  btnRetry.classList.add("hidden");
  requestAnimationFrame(reportSize);
}

function typewriterTick() {
  if (!panelOpen || !translating || !["streaming", "finalizing"].includes(resultState)) {
    if (!translating || !panelOpen) clearTypewriter();
    return;
  }
  if (streamQueue.length) {
    // 队列短时逐字吐出；长译文自动加速，避免动画拖慢阅读
    const perTick = Math.max(1, Math.min(6, Math.ceil(streamQueue.length / 55)));
    let piece = "";
    for (let i = 0; i < perTick && streamQueue.length; i++) piece += streamQueue.shift();
    streamShownText += piece;
    panelBody.className = "";
    panelBody.textContent = streamShownText;
    panelBody.scrollTop = panelBody.scrollHeight;
    requestAnimationFrame(reportSize);
  }
  if (!streamQueue.length && streamFinalizePending && streamFinalResult !== null) {
    const result = streamFinalResult;
    streamFinalizePending = false;
    finalizeSuccess(result);
  }
}

function ensureTypewriter() {
  if (!streamTimer) streamTimer = setInterval(typewriterTick, 14);
}

function enqueueStreamText(text) {
  if (!text) return;
  streamGotDelta = true;
  for (const ch of Array.from(text)) streamQueue.push(ch);
  ensureTypewriter();
}

// 调试日志（仅当后端设置了 SELECTION_CARD_DEBUG_LOG 时才真正写文件）
const logUi = (message) => invoke("frontend_log", { message: String(message) }).catch(() => {});
document.addEventListener(
  "mousedown",
  (e) => logUi(`mousedown (${e.clientX},${e.clientY}) target=${e.target.id || e.target.tagName}`),
  true
);
document.addEventListener(
  "click",
  (e) => {
    const btn = e.target.closest ? e.target.closest("button") : null;
    logUi(`click (${e.clientX},${e.clientY}) target=${btn ? btn.id || btn.dataset.action : e.target.tagName}`);
  },
  true
);
window.addEventListener("error", (e) => logUi(`error ${e.message}`));

// ── 尺寸上报：布局一变就通知后端调整窗口大小并重新定位 ──
function reportSize() {
  const rect = wrap.getBoundingClientRect();
  const width = Math.ceil(rect.width);
  const height = Math.ceil(rect.height);
  const key = width + "x" + height;
  if (key === lastReportedSize) return;
  lastReportedSize = key;
  invoke("resize_card", { width, height }).catch(() => {});
}

new ResizeObserver(reportSize).observe(wrap);

// ── 动态动作条 ──
function actionButton(id) {
  return actionsEl.querySelector(`button[data-action="${id}"]`);
}

function renderActions() {
  actionsEl.innerHTML = "";
  for (const item of settings.actions || []) {
    if (!item.enabled) continue;
    const def = ACTION_DEFS[item.id];
    if (!def) continue;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "tool";
    btn.dataset.action = item.id;
    btn.title = def.title;
    btn.innerHTML = def.icon + `<span class="label">${def.label}</span>`;
    actionsEl.appendChild(btn);
  }
  if (!actionButton("translate")) {
    collapsePanel();
  }
}

const CARD_COLOR_SCHEMES = new Set(["mono", "blue"]);

function applyColorScheme(color) {
  const scheme = CARD_COLOR_SCHEMES.has(color) ? color : "mono";
  const link = document.getElementById("card-theme-css");
  if (link) {
    const href = scheme === "blue" ? "style.css" : "style-mono.css";
    if (link.getAttribute("href") !== href) {
      link.setAttribute("href", href);
      link.addEventListener("load", () => requestAnimationFrame(reportSize), { once: true });
    }
  }
  if (scheme === "blue") document.documentElement.dataset.color = "blue";
  else delete document.documentElement.dataset.color;
}

const CARD_LAYOUT_DEFAULTS = { scale: 100, textScale: 100, width: 380, maxHeight: 200 };

function clampCardLayoutNumber(value, min, max, fallback) {
  const n = Math.round(Number(value));
  return Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : fallback;
}

function applyCardLayout(next) {
  const scale = clampCardLayoutNumber(next.card_scale, 85, 115, CARD_LAYOUT_DEFAULTS.scale);
  const textScale = clampCardLayoutNumber(
    next.card_text_scale,
    90,
    160,
    CARD_LAYOUT_DEFAULTS.textScale
  );
  const width = clampCardLayoutNumber(next.card_width, 280, 520, CARD_LAYOUT_DEFAULTS.width);
  const maxHeight = clampCardLayoutNumber(
    next.card_max_height,
    120,
    420,
    CARD_LAYOUT_DEFAULTS.maxHeight
  );
  const style = document.documentElement.style;
  style.setProperty("--card-scale", String(scale / 100));
  style.setProperty("--card-text-scale", String(textScale / 100));
  style.setProperty("--card-font-scale", ((scale / 100) * (textScale / 100)).toFixed(4));
  style.setProperty("--card-width", `${width}px`);
  style.setProperty("--card-max-height", `${maxHeight}px`);
}

function applySettings(next) {
  if (!next) return;
  settings = next;
  applyColorScheme(settings.card_color || "mono");
  applyCardLayout(settings);
  if (settings.theme === "dark" || settings.theme === "light") {
    document.documentElement.dataset.theme = settings.theme;
  } else {
    delete document.documentElement.dataset.theme;
  }
  renderActions();
  requestAnimationFrame(reportSize);
}

// ── 卡片状态重置 ──
function collapsePanel() {
  panelOpen = false;
  translating = false;
  activeRequestId = null;
  clearTypewriter();
  resultState = "idle";
  currentTranslation = "";
  panel.classList.add("hidden");
  panelBody.className = "";
  panelBody.textContent = "";
  panelTitle.textContent = "翻译";
  btnCopyResult.classList.add("hidden");
  btnCopyResult.classList.remove("ok");
  btnCopyResult.textContent = "复制译文";
  btnRetry.classList.add("hidden");
  if (copyResultTimer) {
    clearTimeout(copyResultTimer);
    copyResultTimer = null;
  }
  const btnTranslate = actionButton("translate");
  if (btnTranslate) btnTranslate.classList.remove("ok");
}

function resetCopy() {
  if (copyTimer) {
    clearTimeout(copyTimer);
    copyTimer = null;
  }
  const btnCopy = actionButton("copy");
  if (!btnCopy) return;
  btnCopy.classList.remove("ok", "err");
  btnCopy.querySelector(".label").textContent = "复制";
}

function setPinnedUI(value) {
  pinned = value;
  btnPin.classList.toggle("active", value);
  btnPin.setAttribute("aria-pressed", String(value));
  btnPin.title = value ? "取消固定（点击外部将隐藏卡片）" : "固定卡片（点击外部不隐藏）";
}

function setText(text) {
  currentText = text;
  resetCopy();
  collapsePanel();
  // 后端在取到新文本时会自动取消固定
  setPinnedUI(false);
  requestAnimationFrame(reportSize);
}

// ── 动作实现 ──
async function onCopy() {
  if (!currentText) return;
  resetCopy();
  const btn = actionButton("copy");
  if (!btn) return;
  const myVersion = version;
  const text = currentText;
  try {
    await invoke("copy_text", { text });
    if (myVersion !== version) return;
    btn.classList.add("ok");
    btn.querySelector(".label").textContent = "已复制";
    // 复制成功后立即收起弹窗，不需要用户再点一下外部关闭
    await invoke("hide_card");
  } catch (e) {
    btn.classList.add("err");
    btn.querySelector(".label").textContent = "复制失败";
    copyTimer = setTimeout(resetCopy, 1400);
  }
}

async function doTranslate() {
  if (!currentText || translating) return;
  const btnTranslate = actionButton("translate");
  clearTypewriter();
  const requestId = `${Date.now()}-${++requestSeq}`;
  activeRequestId = requestId;
  panelOpen = true;
  translating = true;
  resultState = "loading";
  currentTranslation = "";
  panel.classList.remove("hidden");
  if (btnTranslate) btnTranslate.classList.add("ok");
  panelTitle.textContent = "翻译中…";
  panelBody.className = "loading";
  panelBody.textContent = "正在翻译，请稍候";
  btnCopyResult.classList.add("hidden");
  btnRetry.classList.add("hidden");
  requestAnimationFrame(reportSize);

  const myVersion = version;
  try {
    const result = await invoke("translate_text", { text: currentText, requestId });
    if (myVersion !== version || activeRequestId !== requestId) return; // 已切换文本或收起面板
    currentTranslation = result;
    if (streamGotDelta) {
      // 等打字机把缓冲区剩余字符吐完，再以最终完整译文对齐（包括长度提示等）
      streamFinalResult = result;
      streamFinalizePending = true;
      resultState = "finalizing";
      ensureTypewriter();
      typewriterTick();
    } else {
      // 缓存命中或没有收到增量：直接显示最终结果
      finalizeSuccess(result);
    }
  } catch (e) {
    if (myVersion !== version || activeRequestId !== requestId) return;
    clearTypewriter();
    translating = false;
    resultState = "error";
    panelTitle.textContent = "翻译失败";
    panelBody.className = "error";
    panelBody.textContent = String(e);
    btnRetry.classList.remove("hidden");
  }
  requestAnimationFrame(reportSize);
}

async function onSearch() {
  if (!currentText) return;
  const btn = actionButton("search");
  if (!btn) return;
  btn.classList.remove("ok", "err");
  try {
    await invoke("open_search", { text: currentText });
    btn.classList.add("ok");
  } catch (e) {
    btn.classList.add("err");
  }
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    const current = actionButton("search");
    if (current) current.classList.remove("ok", "err");
  }, 1200);
}

async function onSpeak() {
  if (!currentText) return;
  const btn = actionButton("speak");
  if (!btn) return;
  btn.classList.remove("ok", "err");
  try {
    await invoke("speak_text", { text: currentText });
    btn.classList.add("ok");
  } catch (e) {
    btn.classList.add("err");
  }
  if (speakTimer) clearTimeout(speakTimer);
  speakTimer = setTimeout(() => {
    const current = actionButton("speak");
    if (current) current.classList.remove("ok", "err");
  }, 1000);
}

actionsEl.addEventListener("click", (e) => {
  const btn = e.target.closest ? e.target.closest("button[data-action]") : null;
  if (!btn) return;
  switch (btn.dataset.action) {
    case "copy":
      onCopy();
      break;
    case "translate":
      if (!currentText || translating) return;
      if (panelOpen) {
        collapsePanel();
        requestAnimationFrame(reportSize);
        return;
      }
      doTranslate();
      break;
    case "search":
      onSearch();
      break;
    case "speak":
      onSpeak();
      break;
  }
});

btnRetry.addEventListener("click", () => {
  if (resultState === "error" && currentText && !translating) doTranslate();
});

btnCopyResult.addEventListener("click", async () => {
  if (!currentTranslation) return;
  const myVersion = version;
  try {
    await invoke("copy_text", { text: currentTranslation });
    if (myVersion !== version) return;
    // 点击「复制译文」后同样直接收起卡片
    await invoke("hide_card");
  } catch (e) {
    btnCopyResult.textContent = "复制失败";
    if (copyResultTimer) clearTimeout(copyResultTimer);
    copyResultTimer = setTimeout(() => {
      btnCopyResult.textContent = "复制译文";
      copyResultTimer = null;
    }, 1400);
  }
});

btnPin.addEventListener("click", () => {
  setPinnedUI(!pinned);
  invoke("set_pinned", { pinned }).catch(() => {});
});

// ── 卡片拖动（按住右侧 grip 手柄 / 图钉右侧） ──
if (btnDrag) {
  btnDrag.addEventListener("pointerdown", async (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    dragging = true;
    dragPointerId = e.pointerId;
    try {
      btnDrag.setPointerCapture(e.pointerId);
    } catch (_) {}
    try {
      await invoke("begin_card_drag");
    } catch (_) {
      dragging = false;
      dragPointerId = null;
    }
  });
  btnDrag.addEventListener("pointermove", (e) => {
    if (!dragging || e.pointerId !== dragPointerId) return;
    if (dragMoveQueued) return;
    dragMoveQueued = true;
    requestAnimationFrame(() => {
      dragMoveQueued = false;
      if (dragging) invoke("drag_card_move").catch(() => {});
    });
  });
  const endDrag = async (e) => {
    if (!dragging || (e && e.pointerId !== dragPointerId)) return;
    dragging = false;
    dragPointerId = null;
    try {
      btnDrag.releasePointerCapture(e.pointerId);
    } catch (_) {}
    await invoke("end_card_drag").catch(() => {});
  };
  btnDrag.addEventListener("pointerup", endDrag);
  btnDrag.addEventListener("pointercancel", endDrag);
  btnDrag.addEventListener("lostpointercapture", () => {
    if (dragging) endDrag(null);
  });
}

// ── 与后端同步 ──
async function sync() {
  try {
    const s = await invoke("get_selection_state");
    if (s && s.version !== version) {
      version = s.version;
      setText(s.text || "");
    }
  } catch (e) {
    /* 后端尚未就绪，忽略 */
  }
}

listen("selection", (event) => {
  const p = event.payload || {};
  if (p.version !== version) {
    version = p.version;
    setText(p.text || "");
  }
});

listen("settings-changed", (event) => applySettings(event.payload));

// 全局快捷键触发的自动动作（翻译 / 朗读）
listen("auto-action", (event) => {
  const p = event.payload || {};
  if (p.version !== version || !currentText) return;
  if (p.action === "translate") {
    if (!panelOpen && !translating) doTranslate();
  } else if (p.action === "speak") {
    onSpeak();
  }
});

// 流式增量：只接受当前翻译请求的增量
listen("translate-delta", (event) => {
  const p = event.payload || {};
  if (!activeRequestId || p.request_id !== activeRequestId) return;
  if (!panelOpen || !["loading", "streaming"].includes(resultState)) return;
  const delta = p.delta || "";
  if (!delta) return;
  if (resultState === "loading") resultState = "streaming";
  enqueueStreamText(delta);
});

// 长文分段翻译进度（流式开始后只更新标题，不覆盖已输出正文）
listen("translate-progress", (event) => {
  const p = event.payload || {};
  if (!panelOpen || resultState !== "loading") return;
  if (p.request_id && activeRequestId && p.request_id !== activeRequestId) return;
  const total = Number(p.total) || 1;
  const done = Number(p.done) || 0;
  if (total > 1) {
    panelTitle.textContent = `翻译中… ${Math.min(done, total)}/${total} 段`;
    if (!streamGotDelta) {
      panelBody.className = "loading";
      panelBody.textContent = `正在翻译第 ${Math.min(done + 1, total)} / ${total} 段，请稍候`;
    }
    requestAnimationFrame(reportSize);
  }
});

// 卡片被隐藏后收起面板、取消固定，让下次弹出直接呈现折叠尺寸
listen("card-hidden", () => {
  resetCopy();
  collapsePanel();
  setPinnedUI(false);
  requestAnimationFrame(reportSize);
});

invoke("get_settings")
  .then(applySettings)
  .catch(() => {});
sync();
setInterval(sync, 400);
