# 划词卡片（SelectionCard）v2.2.0

> 在任意 Windows 应用里**拖选文字或双击选词**，鼠标旁弹出一个不抢焦点的小卡片，提供「复制 / 翻译（流式逐字）/ 搜索 / 朗读」等动作。

[![GitHub](https://img.shields.io/badge/GitHub-TinyAII%2FSelectionCard-181717?logo=github)](https://github.com/TinyAII/SelectionCard)
[![Gitee](https://img.shields.io/badge/Gitee-ctsq%2FSelectionCard-C71D23?logo=gitee)](https://gitee.com/ctsq/SelectionCard)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

- GitHub：<https://github.com/TinyAII/SelectionCard>
- Gitee：<https://gitee.com/ctsq/SelectionCard>
- 问题反馈：<https://github.com/TinyAII/SelectionCard/issues>

## v2.2.0 新功能

- **流式逐字输出**：翻译请求接入硅基流动 SSE 流式响应（`"stream": true`），后端解析 `choices[0].delta.content` 并通过 `translate-delta` 事件推送，卡片前端用打字机队列逐字显示；缓存命中时直接呈现完整译文。长文按段流式输出，段间以空行分隔。
- **卡片拖动**：工具栏右侧新增六点拖动手柄；按住拖动时后端按全局光标位移移动窗口并更新命中矩形。展开/收起译文时保持手动位置（按虚拟屏幕边界收拢），新取词或隐藏后恢复自动跟随光标。
- **全局快捷键触发**：基于 Win32 `RegisterHotKey`（在输入钩子线程消息循环中注册，保存设置后自动重新注册）：
  - `Ctrl+Alt+F9`：读取当前选中的文字并弹出卡片、自动开始流式翻译；
  - `Ctrl+Alt+F10`：读取当前选中的文字、弹出卡片并自动朗读；
  - `Ctrl+Alt+F11`：打开/前置设置窗口。
  - 可在「设置 → 常规 → 全局快捷键」中修改格式（如 `Ctrl+Shift+F8`）或留空禁用；若组合已被其他软件占用，注册失败会写入调试日志，不影响其他功能。
- **自动更新**：
  - 默认启动约 6 秒后后台检查更新；也可在托盘菜单「检查更新…」或「设置 → 关于 → 自动更新」手动检查。
  - 更新清单 `latest.json` 优先取 GitHub Releases 最新附件，失败时回退 GitHub main / Gitee master 原始文件；也可在关于页填写自定义更新源。
  - 发现新版本时托盘气泡提示；关于页显示版本、发布时间、更新说明。点击「下载更新」下载 NSIS 安装器到 `%APPDATA%\SelectionCard\updates\`，校验文件大小与 SHA-256；点击「重启并安装」后程序退出，隐藏 PowerShell 助手等待 2 秒，静默运行 NSIS 安装器原位升级并自动重启新版。
  - 不未经确认自动安装：自动检查只提示，下载/安装均需手动点击。
- **修复与完善**：修复了通过命令打开设置窗口可能重入阻塞的问题；设置保存新增快捷键与更新字段；热键默认值避开常见占用（本机 `Ctrl+Alt+T/R/S` 被其他软件占用，故采用 F9–F11）。

v2.1 已包含：UI Automation TextPattern 优先取词 + 剪贴板回退、翻译 LRU 缓存/术语表/长文分段、朗读 TTS、翻译历史与收藏、设置中心五页、动态动作条/图钉/深色主题、DPAPI 密钥、开机自启、单实例与二次启动打开设置。

## 截图

> 截图为 v2.1 界面，v2.2 在卡片工具栏右侧新增拖动手柄，并新增全局快捷键与自动更新设置。

| 划选后弹出 | 点击「翻译」 | 深色主题 |
| --- | --- | --- |
| ![折叠状态](docs/screenshots/card-collapsed.png) | ![翻译展开](docs/screenshots/card-translate.png) | ![深色主题](docs/screenshots/card-translate-dark.png) |

| 设置 · 常规 | 设置 · 动作 | 设置 · 翻译 |
| --- | --- | --- |
| ![设置常规](docs/screenshots/settings-general.png) | ![设置动作](docs/screenshots/settings-actions.png) | ![设置翻译顶部](docs/screenshots/settings-translate.png) |

| 设置 · 翻译高级 | 设置 · 记录 | 设置 · 关于 |
| --- | --- | --- |
| ![设置翻译高级](docs/screenshots/settings-translate-advanced.png) | ![设置记录](docs/screenshots/settings-history.png) | ![设置关于](docs/screenshots/settings-about.png) |

## 下载与安装

发布页（推荐从 Releases 下载正式构建与 `latest.json`）：

- GitHub Releases：<https://github.com/TinyAII/SelectionCard/releases>
- Gitee Releases：<https://gitee.com/ctsq/SelectionCard/releases>

| 产物 | 大小 | SHA-256 |
| --- | --- | --- |
| `SelectionCard_2.2.0_x64-setup.exe`（NSIS，推荐） | 2,084,303 字节 | `F519F14F1F6083E6C61CC636FE976E703E91B62DFFB918FE84144A377F4A6AA4` |
| `SelectionCard_2.2.0_x64_zh-CN.msi`（WiX MSI） | 3,149,824 字节 | `6DBD4AEDEA39C475978F82C92EFE94B47F5FD57FA660A36991E6323624DFF45A` |
| `SelectionCard.exe`（绿色便携版） | 6,055,936 字节 | `D26CCD2AD643FC0DF6C866DB3FE76B5D3BCBC28D25CECD78E44337D05F7291A0` |

- **NSIS**：默认按当前用户安装到 `%LOCALAPPDATA%\SelectionCard`（`selection-card.exe` + `uninstall.exe`），无需管理员权限；自动创建桌面与开始菜单快捷方式，注册卸载项 `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SelectionCard`。支持 `/S` 静默安装与 `uninstall.exe /S` 静默卸载；卸载默认保留 `%APPDATA%\SelectionCard` 用户数据。若缺少 WebView2 Runtime，会联网静默运行微软 Bootstrapper。
- **MSI**：简体中文界面，按机器安装（`ALLUSERS=1`，需要管理员权限），安装到 `Program Files\SelectionCard`；UpgradeCode `{DC96CD9C-FDC6-5D3A-B7F6-3FFFA66F5619}`（升级保持不变）。
- **便携版**：单文件 exe，依赖系统 WebView2 Runtime，不需要安装；用户数据仍保存在 `%APPDATA%\SelectionCard`。
- 三种分发文件同为 v2.2.0，共用同一份用户数据。当前安装包未做 Authenticode 代码签名（`NotSigned`）；Windows SmartScreen 可能提示「未知发布者」，选择「更多信息 → 仍要运行」即可。
- **升级**：安装版直接运行新版安装器或使用应用内自动更新；便携版替换 exe 即可（自动更新在便携场景下载安装版，会按 NSIS 安装到已有安装目录或默认 `%LOCALAPPDATA%` 目录）。
- **源码构建**：Rust MSVC 工具链、Tauri CLI 2.x、Node 仅用于开发辅助脚本。`cd src-tauri` 后运行 `cargo tauri build --bundles nsis,msi --ci`；只打包已构建程序可用 `cargo tauri bundle --bundles nsis,msi --ci --no-sign`。

## 使用

1. 启动后程序常驻托盘（蓝色图标，无主窗口）。**再次双击快捷方式会打开/前置设置窗口**（v2.1.1 起）。
2. 在任意应用中拖选一段文字或双击一个词，卡片会在光标右下方弹出；也可用全局快捷键 `Ctrl+Alt+F9` 直接翻译当前选区。
3. 卡片动作：`复制`、`翻译`（展开面板，流式逐字显示；右上角「复制译文」，失败可「重试」）、`搜索`、`朗读`。右上角图钉可固定卡片，六点手柄可拖动卡片，`Esc` 随时关闭（即使固定）。
4. 新取词会取消固定、清空手动位置并收起旧译文；长文翻译按段流式追加，段间空行。
5. 托盘菜单：`设置…`、`检查更新…`、`暂停 / 恢复划词`、`以管理员身份重启`、`退出划词卡片`。
6. 设置中心：
   - **常规**：拖选/双击触发、拖动阈值、UIA 优先、主题、**全局快捷键**、搜索引擎、开机自启、黑名单。
   - **动作**：启用/隐藏/排序 复制/翻译/搜索/朗读。
   - **翻译**：API Key、接口地址、模型、目标语言、超时、术语表、保存历史开关、测试翻译、清除内存缓存。
   - **记录**：搜索/收藏/复制/删除/清空非收藏。
   - **关于**：数据目录、管理员重启、退出、**自动更新**（检查/下载/重启并安装/自定义更新源/打开发布页）。

## 数据目录与隐私

数据目录：`%APPDATA%\SelectionCard\`（测试可用 `SELECTION_CARD_DATA_DIR` 覆盖）。

| 文件 | 内容 |
| --- | --- |
| `settings.json` | 普通设置：接口、模型、超时、触发、阈值、黑名单、`prefer_uia`、主题、目标语言、搜索引擎、术语表、`save_history`、`hotkey_translate`、`hotkey_speak`、`hotkey_settings`、`auto_check_update`、`update_feed_url`、动作及顺序、开机自启。**不含 API Key** |
| `secret.dat` | Windows DPAPI 加密的 API Key 密文（仅当前 Windows 用户可解密；界面只显示尾号） |
| `history.json` | 本机翻译历史与收藏（明文 JSON，默认开启、最多 200 条） |
| `updates/` | 自动更新下载的 NSIS 安装器缓存（校验通过后保存） |

环境变量：`SILICONFLOW_API_KEY`、`SILICONFLOW_MODEL` 临时覆盖（不写回磁盘）；`SELECTION_CARD_DATA_DIR` 覆盖数据目录；`SELECTION_CARD_CONFIG` 指定旧版配置；`SELECTION_CARD_DEBUG_LOG=<路径>` 开启调试日志（不记录 Key 与正文）；`SELECTION_CARD_DISABLE_UPDATE_CHECK=1` 跳过启动自动检查更新；`--settings` 启动即打开设置。

## 翻译模型与服务配置

默认使用**硅基流动 SiliconFlow** 的 `tencent/Hunyuan-MT-7B`，接口 `POST https://api.siliconflow.cn/v1/chat/completions`（OpenAI 兼容，可在设置中修改 Base URL 和模型）。

| 项目 | 说明 |
| --- | --- |
| 请求格式 | `messages` 单条 user Prompt；`temperature=0.7`、`top_p=0.6`、`max_tokens=2048`、`stream=true`（SSE） |
| Prompt | Hunyuan-MT 中文/英文官方模板；自动目标语言 = 含中文→英文、否则→中文；指定语言时按目标语言生成 |
| 术语表 | 每行 `原文=译文` / `=>` / `→` / Tab；放在待翻译文本之前；空术语表保持官方模板原样 |
| 长文 | ≤1800 字单次请求；>1800 字在约 600–1500 字按句末标点或换行分段，逐段流式翻译后空行合并 |
| 缓存 | 内存 LRU 128 条，键包含 base_url/model/target/glossary/text；成功结果才缓存，重启或手动清除后失效 |
| 错误 | 401 Key 无效、402 余额不足、404 模型/地址不可用、429 限流、5xx 服务不可用；流式读取超时/错误会提示重试 |

> 术语表依赖模型遵循，不保证 100% 命中；流式输出在最终返回时会以完整结果对齐（包括长度提示等）。

## 目录结构

```text
LICENSE                      MIT 开源许可证
latest.json                  自动更新清单（发布时同步更新）
config.example.json          旧版模板（仅迁移/预置，无真实密钥）
docs/screenshots/            UI 截图
src/
  index.html / style.css / main.js      卡片前端（动作条、拖动、流式打字机、固定/复制/朗读）
  settings.html / settings.css / settings.js  设置中心（常规/动作/翻译/记录/关于+自动更新）
src-tauri/
  Cargo.toml / Cargo.lock / build.rs / tauri.conf.json / capabilities/default.json
  src/main.rs
  src/lib.rs        窗口/托盘/命令/单实例/二次启动激活/取词线程/拖动/自动更新入口
  src/hook.rs       WH_MOUSE_LL + WH_KEYBOARD_LL + RegisterHotKey 全局快捷键
  src/uia.rs        UI Automation TextPattern 取词
  src/selection.rs  Ctrl+C + 剪贴板取词/恢复
  src/translate.rs  硅基流动流式 SSE、缓存、术语表、长文分段
  src/updater.rs    自动更新：检查 latest.json、下载校验、静默安装助手
  src/history.rs    翻译历史与收藏
  src/settings.rs   设置、DPAPI 密钥、旧配置迁移、开机自启
scripts/dev/        开发自测脚本（靶窗口、拖选、CDP、截图等）
```

## 实现要点

- **流式翻译**：`translate_once` 对当前段发起 `stream: true` 请求，`read_stream` 按行解析 SSE（`data: {...}`），提取 `choices[0].delta.content` 并回调 `translate-delta`；`[DONE]` 或流结束时返回完整内容与 `finish_reason`。前端维护 `activeRequestId` 过滤过期事件，增量字符进入队列由 14ms 打字机定时器逐字显示（队列长时自动提速），最终以命令返回值对齐。缓存命中或旧数据无增量时直接显示最终文本。
- **卡片拖动**：前端 `#btn-drag` 监听 Pointer Events 并捕获指针，`begin_card_drag` 记录全局光标与窗口起点，`drag_card_move` 读取当前全局光标计算新位置、按当前卡片尺寸收拢到虚拟屏幕范围、更新 `CARD_RECT` 并保存 `manual_pos`；`end_card_drag` 结束。`position_card` 在 `manual_pos` 存在时沿用该位置，新取词/隐藏清空。
- **全局快捷键**：`hook.rs` 中的输入线程运行 `GetMessageW` 循环，同时承载 `RegisterHotKey` 的 `WM_HOTKEY` 消息；`parse_hotkey` 支持 Ctrl/Alt/Shift/Win + A-Z/0-9/F1-F24/Space 等并强制至少一个修饰键、加 `MOD_NOREPEAT`。保存设置触发 `PostThreadMessageW(WM_APP+1)` 重新注册。快捷键事件进入 worker：翻译/朗读复用取词通道并带 `auto_action` 事件，设置热键通过 `run_on_main_thread` 打开设置窗口。
- **自动更新**：`updater.rs` 使用 Rustls + reqwest 拉取清单，版本比较采用数字段；`download_update` 校验字节数及 SHA-256（`sha2`）后保存到数据目录；`install_downloaded_update` 启动隐藏 PowerShell 助手，等待应用退出后执行 `setup.exe /S`，再从 HKCU 卸载项读取安装目录并启动新版。清单格式见仓库根 `latest.json`。
- **既有能力**：UIA 优先取词、剪贴板回退、DPAPI 加密、单实例命名互斥体 + 激活事件、系统托盘、开机自启、管理员重启、历史/收藏、SAPI 朗读等保持 v2.1 的行为。

## 已验证（v2.2.0 实测）

- **流式逐字**：隔离数据目录启动测试版，拖选测试靶窗口文字 → 卡片弹出；CDP 点击「翻译」后每 35ms 采样面板文本，记录到 `正在翻译，请稍候` → `“H` → `“Hel` → `“Hello ` → `“Hello Wo` → … → `“Hello World”——这是一张精选卡片。` 共 11 个阶段，约 0.30–0.60s 内逐字出现；日志 `translate: stream done in 524 ms, output 24 chars, finish_reason=Some("stop")`，`HTTP 200`。真实 API Key 只在隔离副本中使用，未写入仓库。
- **卡片拖动**：通过真实鼠标在六点手柄（屏幕 900,212）按下并移动 (+70,+48)，日志 `drag: begin cursor=(900,212) window=(541,175)` → `drag: end at (611,223)`，`get_card_rect` 返回 `[611,223,1007,297]`；随后翻译展开窗口变为 `[611,223,1021,365]`（位置保持、宽高增长）；新取词时 `manual_pos` 清空并恢复光标右下自动定位。
- **全局快捷键**：`RegisterHotKey` 日志三个默认键均注册成功；模拟 `Ctrl+Alt+F11` 后日志 `worker: HotkeySettings`，CDP 出现 `settings` 窗口（标题「划词卡片 · 设置」，版本 v2.2.0）。模拟 `Ctrl+Alt+F9` 时日志 `worker: HotkeyTranslate` → `worker: Hotkey ... captured via clipboard 74 chars` → `worker: auto action=translate` → 流式输出 169 字并完成（约 2.1s）；`Ctrl+Alt+F10` 走同一路径的朗读动作（依赖系统语音）。
- **自动更新（检查/下载/校验/静默安装）**：本地模拟更新源提供 `latest.json`（version 9.9.9，指向最终 v2.2.0 安装包）→ 命令返回 `available=true`、资产名/大小/SHA-256；点击下载后下载文件 2,084,303 字节，计算 SHA-256 与清单一致，状态 `download_ready=true`；设置「关于」页显示「发现新版本 v9.9.9（当前 v2.2.0）」、更新说明、下载按钮，下载后显示「已下载并通过校验，可点击重启并安装」。在最终安装版 `E:\选中卡片\SelectionCard\selection-card.exe` 上点击「重启并安装」：日志 `update: installer helper launched ...; exiting app`，进程退出；隐藏 PowerShell 助手静默执行安装器并重启，9 秒后新进程从同一安装路径启动，文件版本仍为 2.2.0（测试清单版本号为 9.9.9，安装包内容为最终 2.2.0 构建）。
- **安装包**：`cargo tauri build`/`cargo tauri bundle` 生成 NSIS 2,084,303 字节、MSI 3,149,824 字节；MSI COM 属性 `ProductVersion=2.2.0`、`ProductLanguage=2052`、`ALLUSERS=1`、`UpgradeCode={DC96CD9C-FDC6-5D3A-B7F6-3FFFA66F5619}`；`msiexec /a` 管理解包成功解出 `selection-card.exe`（6,055,936 字节，版本 2.2.0）。NSIS 静默 `/S` 在原自定义安装目录 `E:\选中卡片\SelectionCard` 原位升级至 2.2.0，桌面/开始菜单快捷方式保持有效。
- **回归**：设置页新字段（快捷键/自动更新/更新源）可加载保存；二次启动激活沿用 v2.1.1 实测；历史记录仍写入用户数据目录（测试仅写入隔离测试目录）。

## 已知限制

- **全局快捷键冲突**：Windows 全局热键为独占资源，若组合被其他程序占用会注册失败（调试日志记录 `register failed`），请换用其他组合；修改快捷键需保存设置后生效。全局热键只覆盖当前用户会话。
- **流式输出**：目前无「停止生成」按钮，切换文本/收起面板会忽略旧请求的界面事件，但底层请求可能继续到超时；超长文本串行分段，段间不能并行；模型输出本身可能截断（`finish_reason=length` 时附加提示）；打字机速度对大段译文自动加速，非逐字延时精确可调。
- **拖动**：仅卡片自带六点手柄可拖；拖动中若屏幕分辨率/任务栏变化会按虚拟屏幕边界收拢；新取词会重置手动位置，不跨会话记忆位置。
- **自动更新**：当前更新包为未签名的 NSIS 安装器，仅校验清单中同源 HTTPS 下发的 SHA-256；未配置代码签名，SmartScreen 仍可能提示。自动安装需要 NSIS 安装版；MSI 安装版请使用 MSI 升级；便携版更新会安装到已有安装目录或默认 `%LOCALAPPDATA%\SelectionCard`。Gitee 镜像下载取决于发布附件同步情况，GitHub 不可达时会尝试镜像/自定义源。
- **翻译/朗读/历史**：缓存仅内存；术语表依赖 Prompt；朗读音色/语速未提供设置，无独立停止按钮；历史为本机明文 JSON；测试翻译不写历史。
- **其他**：管理员权限目标需以管理员身份运行本程序；设置窗口外观跟随系统主题；未实现原文/译文双栏对照。

## 开源与贡献

- 许可证：[MIT](LICENSE)。
- 欢迎提交 Issue / Pull Request；提交前请确保不包含任何真实 API Key、`secret.dat`、个人路径或构建产物。
- 构建环境：Windows 10/11 x64、Rust（MSVC）、Tauri CLI 2.x、WebView2 Runtime；打包 NSIS/MSI 还需 WiX 与 NSIS（Tauri CLI 自动调用）。
