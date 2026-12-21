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
    desc: "把选中文字发送给硅基流动混元翻译模型，在卡片内展开译文。",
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

const CARD_COLOR_SCHEMES = new Set(["mono", "blue"]);

function applyColorScheme(color) {
  const scheme = CARD_COLOR_SCHEMES.has(color) ? color : "mono";
  const link = $("settings-theme-css");
  if (link) {
    const href = scheme === "blue" ? "settings.css" : "settings-mono.css";
    if (link.getAttribute("href") !== href) link.setAttribute("href", href);
  }
  if (scheme === "blue") document.documentElement.dataset.color = "blue";
  else delete document.documentElement.dataset.color;
}

function setSaveStatus(text, cls = "") {
  const el = $("save-status");
  el.textContent = text;
  el.className = "save-status" + (cls ? " " + cls : "");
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

// ── 页签切换 ──
document.querySelectorAll(".tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
    document.querySelectorAll(".pane").forEach((p) => p.classList.remove("active"));
    tab.classList.add("active");
    $("pane-" + tab.dataset.tab).classList.add("active");
    $("content").scrollTop = 0;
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
  $("trigger_drag").checked = !!view.trigger_drag;
  $("trigger_double_click").checked = !!view.trigger_double_click;
  $("min_drag_px").value = view.min_drag_px;
  $("theme").value = view.theme;
  const cardColor = view.card_color === "blue" ? "blue" : "mono";
  $("card_color").value = cardColor;
  applyColorScheme(cardColor);
  $("search_engine").value = view.search_engine;
  $("autostart").checked = !!view.autostart;
  $("blacklist").value = (view.blacklist || []).join("\n");
  $("prefer_uia").checked = view.prefer_uia !== false;

  $("base_url").value = view.base_url || "";
  $("model").value = view.model || "";
  $("target_lang").value = view.target_lang || "auto";
  $("timeout_secs").value = view.timeout_secs;
  $("glossary").value = (view.glossary || []).join("\n");
  $("translate_chunk_chars").value = view.translate_chunk_chars ?? 0;
  $("save_history").checked = view.save_history !== false;
  $("hotkey_translate").value = view.hotkey_translate || "";
  $("hotkey_speak").value = view.hotkey_speak || "";
  $("hotkey_settings").value = view.hotkey_settings || "";
  $("auto_check_update").checked = view.auto_check_update !== false;

  $("api_key").value = "";
  clearKeyPending = false;
  $("btn-clear-key").disabled = !view.api_key_configured;
  $("btn-clear-key").textContent = "清除已保存的 Key";
  $("key-hint").textContent = view.api_key_configured
    ? `${view.api_key_hint}；留空表示不修改，输入新 Key 可替换`
    : "尚未配置 API Key";

  actionState = (view.actions || []).map((a) => ({ id: a.id, enabled: !!a.enabled }));
  renderActions();
}

function markDirty() {
  if (!saving) setSaveStatus("有未保存的修改");
}

// ── 收集表单 ──
function collectUpdate() {
  const update = {
    base_url: $("base_url").value,
    model: $("model").value,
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
  const key = $("api_key").value.trim();
  if (key) update.api_key = key;
  if (clearKeyPending) update.clear_api_key = true;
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

$("api_key").addEventListener("input", () => {
  if ($("api_key").value.trim()) {
    clearKeyPending = false;
    $("btn-clear-key").disabled = true;
    $("key-hint").textContent = "保存后会用这里的新 Key 替换旧 Key";
  } else if (!clearKeyPending) {
    $("btn-clear-key").disabled = false;
  }
});

$("btn-clear-key").addEventListener("click", () => {
  if ($("btn-clear-key").disabled) return;
  $("api_key").value = "";
  clearKeyPending = true;
  $("btn-clear-key").disabled = true;
  $("key-hint").textContent = "点击「保存并应用」后将清除已保存的 Key";
  markDirty();
});

// ── 测试翻译 ──
$("btn-test").addEventListener("click", async () => {
  const btn = $("btn-test");
  const status = $("test-status");
  btn.disabled = true;
  status.className = "test-status";
  status.textContent = "请求中，请稍候…";
  try {
    const req = {
      api_key: $("api_key").value.trim() || null,
      base_url: $("base_url").value.trim(),
      model: $("model").value.trim(),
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
