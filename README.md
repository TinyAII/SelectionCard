# 划词卡片（SelectionCard）v2.13.1

> 在任意 Windows 应用里**拖选文字或双击选词**，鼠标旁弹出一个不抢焦点的小卡片：复制、流式逐字翻译、搜索、朗读。

[![GitHub](https://img.shields.io/badge/GitHub-TinyAII%2FSelectionCard-181717?logo=github)](https://github.com/TinyAII/SelectionCard)
[![Gitee](https://img.shields.io/badge/Gitee-ctsq%2FSelectionCard-C71D23?logo=gitee)](https://gitee.com/ctsq/SelectionCard)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

- GitHub：<https://github.com/TinyAII/SelectionCard>
- Gitee：<https://gitee.com/ctsq/SelectionCard>
- 问题反馈：<https://github.com/TinyAII/SelectionCard/issues>

## v2.13.1 修复：Minecraft 整理背包不再误弹划词卡片

- Minecraft 中拖动/交换背包物品或快速连续点击格子同样会产生左键拖动或双击，程序此前把它们当成「拖动选词 / 双击选词」。现在**内置自动忽略 Minecraft 游戏运行时**，设置保持空白也不需要手动填进程名。
- 自动覆盖 **Java 版**（`java.exe` / `javaw.exe`，包括使用这些 Java 运行时的常见启动器）、**基岩版**（`Minecraft.Windows.exe`）、旧版（`Minecraft.exe`）和预览版（`MinecraftPreview.Windows.exe`）；进程名不区分大小写。连点整理物品、拖动分堆、拖动整组都不会触达取词与划词卡片。
- 普通应用不受影响：Chrome、Word、记事本、VS Code 与自定义黑名单逻辑保持原样；Minecraft 内原有复制/粘贴正常。想忽略其他游戏仍可在「设置 → 通用 → 应用黑名单」自行添加。
- 其他功能不变：v2.13.0 文字大小 90%–160%、卡片尺寸预设与宽度/显示长度、11 个翻译平台、快捷键键帽录制、BumpAPI 验签自动更新与 GPL-3.0 开源协议。

## v2.13.0 更新：新增独立「文字大小」，最高可放大到 160%

- 反馈工具栏文字偏小：在 **设置 → 通用 → 外观 → 卡片大小与长度** 新增独立 **「文字大小」** 滑杆，范围 `90%–160%`，默认 `100%`，输出实时百分比。
- 文字大小单独控制卡片文字，不改变图标、按钮高度、卡片宽度或译文显示长度；**与「整体大小」叠加**。例如整体 `88%` + 文字 `160%` 时工具栏按钮高约 `28.16px`、字号 `17.6px`，译文约 `19.01px`，仍保持紧凑布局。
- 工具栏、面板标题、面板小按钮（复制译文/重试）与译文正文同步按比例缩放；经典黑白与蓝色渐变两套主题均生效。文字放大后工具栏自动按内容加宽且不裁切，展开面板铺满卡片；译文仍按设定显示长度在卡片内滚动。
- 默认仍为 100%，升级不改变旧外观；`card_text_scale` 保存到 `settings.json` 并在重启后保留，缺字段自动取默认值；「恢复默认」同时还原整体大小、文字大小、宽度与显示长度。
- 不截断完整译文、复制内容或历史；11 个翻译平台、默认免费硅基流动混元、快捷键键帽录制、卡片式蓝色设置界面、BumpAPI 验签更新与 GPL-3.0 开源协议保持不变。

## v2.12.0 更新：可调划词卡片大小与译文显示长度

- **设置 → 通用 → 外观** 新增「卡片大小与长度」分组，保存并应用后当前卡片立即按新尺寸更新；默认保持原有观感。
- 三个尺寸预设：**紧凑**（整体 88% / 宽度 320px / 显示长度 150px）、**标准**（100% / 380px / 200px，默认）、**宽松**（110% / 440px / 280px）；也可拖动滑杆进入「自定义」，一键「恢复默认」。
- **整体大小** 85%–115%：按比例缩放工具栏高度、按钮/图标尺寸、内边距与字号；**卡片宽度** 280–520px：控制展开后的翻译面板宽度，实际卡片不会窄于工具栏所需宽度；**译文显示长度** 120–420px：只控制译文可见区域高度，超出后在卡片内滚动。
- 不截断译文：复制、历史记录和完整译文不受显示长度影响；流式逐字仍自动跟随滚动。键盘操作滑杆可用方向键微调，数值框实时显示百分比或像素。
- 默认配置（100 / 380 / 200）与 v2.11.0 外观一致；三个值持久化到 `settings.json`，旧配置缺字段自动取默认值；后端按当前显示器工作区限制实际窗口尺寸，并保留靠边翻转/收拢。
- 其他功能保持不变：11 个内置翻译平台、默认免费硅基流动混元翻译、独立快捷键页与键帽录制、新版卡片式蓝色设置界面、GPL-3.0 开源协议。

## v2.11.0 更新：全新卡片式蓝色设置界面

- 设置中心整体换新：采用更清爽的卡片式蓝色设计——白色侧栏配图标导航、浅蓝激活项、浅灰蓝画布、圆角白色卡片、柔和阴影与蓝色渐变主按钮。
- 固定顶栏显示当前页面标题、副标题与右上角保存状态胶囊（绿色「已保存」/ 琥珀色「有未保存的修改」/「正在保存…」/ 红色「保存失败」）。
- 快捷键页改用独立键帽显示（`Ctrl` + `Alt` + `F9`），点击键帽即可录制，录制中按钮高亮并实时显示已按修饰键；支持冲突提示、清除与恢复默认；左侧栏底部实时显示当前翻译热键。
- 通用、动作、翻译、记录、关于全部页面统一为新版样式：蓝色滑动开关、圆角下拉框/输入框、蓝色信息提示卡、渐变动作图标、白色翻译记录与更新卡片；翻译平台选择器同步为浅蓝选中态。
- 设置中心统一使用新版蓝色界面；「卡片配色」设置现在仅作用于悬浮卡片（经典黑白 / 蓝色渐变）。旧版 `settings.css` / `settings-mono.css` 已由 `settings-modern.css` 与 `provider-ui.css` 替代。
- 功能保持不变：默认仍使用原先免费的硅基流动混元翻译，11 个内置翻译平台独立配置，旧版密钥自动迁移；复制后自动收起卡片、BumpAPI 验签自动更新保持不变。

## v2.10.0 更新：独立「快捷键」设置页，一键录制组合键

- 左侧设置导航新增 **「快捷键」** 标签页，三个全局快捷键（翻译当前选中文字 / 朗读当前选中文字 / 打开设置窗口）各自提供 **「设置快捷键」「清除」** 按钮，不再需要手写组合键格式。
- **录制组合键**：点击「设置快捷键」或快捷键输入框进入录制状态，直接按下 `Ctrl / Alt / Shift / Win` + 主键（A-Z、0-9、F1-F24、Space、Tab、Enter、Esc、方向键等）；按 `Esc` 取消，录制时实时显示已按下的修饰键。
- **自动校验**：至少需要一个修饰键；与其他全局快捷键重复时拒绝并提示；支持「恢复默认快捷键」（`Ctrl+Alt+F9 / F10 / F11`）；「清除」可禁用对应快捷键。
- 保存后后端立即重新注册全局快捷键并保留原有 `hook.rs` 注册逻辑；翻译平台设置、默认免费硅基流动、11 个内置平台、经典黑白默认配色等功能不变。

## v2.9.0 更新：多平台翻译可选，默认沿用免费硅基流动

- **翻译平台多选/独立配置**：在「设置 → 翻译」新增平台选择器，内置 11 个平台；点击任意平台卡片即切换到该平台对应的配置页面，各平台的接口地址、模型、AppID/Region 与密钥独立保存，切换不会覆盖其他平台。
- **内置平台（11 个）**：
  - **硅基流动（默认）**：原版免费混元翻译 `tencent/Hunyuan-MT-7B`，OpenAI 兼容流式输出，支持术语表与长文分段；旧版设置与旧版加密 Key 自动迁移，升级后默认继续使用它。
  - **免费免 Key**：MyMemory（无需注册，有每日免费额度）、谷歌翻译（公共 `translate.googleapis.com` 接口，需本机可访问 Google 的网络环境，国内网络可能超时）。
  - **API 平台**：DeepL（免费 Key 以 `:fx` 结尾自动走免费端点）、百度翻译（AppID + 应用密钥，MD5 签名）、有道翻译（应用 ID + 应用密钥，v3 SHA-256 签名）、微软翻译（Azure Translator v3，订阅密钥 + Region）。
  - **OpenAI 兼容大模型**：DeepSeek、Kimi（Moonshot）、OpenAI、自定义 OpenAI 兼容接口（可填自建 Base URL/模型/可选 Key）。
- **密钥安全**：`secret.dat` 升级为多平台密钥映射，仍由 Windows DPAPI 加密；`settings.json` 只保存平台选择与非敏感配置，不保存任何明文密钥。每个平台可单独设置或清除 Key。
- **配置辅助**：平台页提供「打开官网 / 获取 Key」跳转对应官方控制台；「测试翻译」使用当前选中平台与当前表单参数发起真实请求。
- 其他功能不变：卡片配色可选且默认经典黑白、复制后自动收起卡片、托盘左键打开设置、BumpAPI 验签自动更新。

## v2.8.0 更新：卡片配色可选，默认恢复原版颜色

- 新增「设置 → 一般 → 外观 → 卡片配色」下拉选项：
  - **经典黑白（默认）**：恢复原来的黑白灰线条配色——白色卡片、黑色细线边框、深灰线性图标与文字、黑色激活态；设置中心恢复单色表单、黑色选中/主按钮与经典蓝色 Logo。
  - **蓝色渐变**：v2.7 的蓝底白纹主题——卡片工具栏为蓝色渐变背景 + 白色图标文字，设置中心页签、主按钮、动作图标、排序按钮、收藏/译文标签统一为蓝色渐变 + 白色内容。
- 配色同时作用于划词卡片与设置中心；在设置页选择时即时预览，点击「保存并应用」后卡片立即切换并持久化到 `settings.json` 的 `card_color` 字段。
- 旧版设置文件没有 `card_color` 字段时默认使用 `mono`（经典黑白）；选择 `blue` 并保存后下次启动保持蓝色渐变。
- 浅色/深色仍由「卡片主题」（跟随系统 / 浅色 / 深色）独立控制；复制后自动收起卡片、短词翻译、托盘左键打开设置、BumpAPI 验签更新等功能不变。

## v2.7.1 更新：复制后自动关闭弹窗

- 点击卡片工具栏「复制」复制成功后，卡片立即自动收起隐藏，不再需要再点一下外部关闭。
- 点击翻译面板中的「复制译文」成功后同样立即收起卡片。
- 复制前校验当前文本版本，若复制期间出现了新取词则不会误关新卡片；复制失败时保留卡片并显示「复制失败」。
- 收起后下次取词仍从折叠状态弹出；其他功能与 v2.7.0 一致（蓝色渐变主题、短词翻译修复、托盘左键打开设置、BumpAPI 自动更新）。

## v2.7.0 更新：全局蓝色渐变主题（现为可选配色）

- 全应用统一采用图标同款蓝色渐变 `linear-gradient(180deg, #3b82f6, #1d4ed8)`，背景蓝渐变、内容白色：
  - **划词卡片**：顶部工具栏整体改为蓝色渐变背景，复制、翻译、搜索、朗读、固定、拖动全部为白色线性图标与文字；当前激活的按钮反转为白色胶囊 + 蓝色文字。翻译面板保持白底蓝边；深色模式为深色面板 + 蓝色渐变工具栏。
  - **设置中心**：浅蓝白画布与白色卡片配浅蓝描边；左上角 Logo、侧栏激活页签、保存并应用等主按钮、动作列表的每个图标方块、↑↓ 排序按钮、收藏激活按钮、译文标签全部使用蓝色渐变背景 + 白色内容；复选框、输入框聚焦环、滚动条、链接/状态强调统一为蓝色系。
  - **应用/托盘图标**：继续使用经典蓝底白纹图标，与界面蓝色渐变一致。
- 功能与 v2.6.2 完全一致：托盘左键打开设置、短词翻译修复、翻译字数不限、BumpAPI 验签自动更新等。

## v2.6.2 更新：恢复经典蓝色图标

- 应用/托盘图标恢复为之前的蓝色圆角渐变背景 + 白色文本行/光标图形（`src-tauri/icons/` 全部恢复原版蓝底白纹图标）；NSIS、MSI、便携版与托盘均使用该蓝色图标。
- 设置中心左上角 Logo 恢复为之前的 38px 蓝色渐变圆角方块 + 白色「划」字（`#3b82f6 → #1d4ed8`，字号 19px、加粗）；其余表单、卡片、按钮等继续使用现代极简黑白灰线条风。
- 其他功能与 v2.6.1 一致：托盘左键打开设置、短词翻译修复、黑白灰卡片界面、BumpAPI 验签更新。

## v2.6.1 更新：修复托盘左键点击无反应

- 托盘此前设置了 `show_menu_on_left_click(false)` 但忘记注册 `on_tray_icon_event`，导致左键单击没有任何处理；现已补充事件监听。
- **左键单击 / 双击托盘图标**：打开或前置「划词卡片 · 设置」窗口（已最小化则恢复并聚焦）。
- **右键托盘图标**：仍弹出托盘菜单（设置…、检查更新…、暂停 / 恢复划词、以管理员身份重启、退出划词卡片）。
- 调试日志新增 `tray: left click -> open settings` / `tray: left double click -> open settings`。

## v2.6.0 更新：修复短词/短标签翻译

- 修复单词、短语、界面文字翻译时原样回显（如 `Expand → Expand`）或输出长篇解释、例句、Markdown 的问题。
- 对短文本（英文 ≤60 字符 / 中文 ≤24 字符、单行且未配置术语表）使用专用直译指令，跳过官方长文通用 Prompt：
  - 英文 → 中文：`请将下面的英文单词、短语或界面文字翻译成简体中文，只输出译文本身…`
  - 中文 → 英文：`请将下面的中文单词、短语或界面文字翻译成英文，只输出英文译文本身…`
- 短文本使用 `temperature=0.1` 且不使用流式增量；若模型仍回显原文或输出解释，会自动用更简短强硬的指令重试一次。
- 清理译文：去掉包裹引号/Markdown/首行前后缀；中文单词有多个义项（如 `展开；扩展；扩大`）时只保留最贴切的首个译法。
- 实测：`Expand→展开`、`expand→展开`、`Expanded→展开的`、`Collapse→折叠`、`Settings→设置`、`Translation history→翻译历史`、`WoodEarth Downloader→WoodEarth 下载器`、`SelectionCard→选择卡`（主提示回显后自动重试得到）、`Apply→申请`、`Download→下载`、`Click to expand→点击以展开`、`Open source→开源`；中文短词 `展开→expand`、`翻译历史→translation history`、`复制译文→Copy the translation`。
- 长句/长文继续走原有流式逐字输出、术语表、可配置分段字数与动态 token 预算；UI、自动更新等功能不变。

## v2.5.1 更新：现代极简黑白灰线条风 UI

- 全新界面视觉：只使用黑、白、中性灰，不再使用蓝色、绿色、红色等彩色强调。
- 划词卡片：纯白底 + 黑色细线描边与小圆角；工具栏使用细线图标与低对比度文字，激活态（翻译中/固定/已复制）改为黑底白字，深色模式整体反转为近黑底白线与白底黑字激活态。
- 设置中心：浅灰画布 + 白色描边卡片、黑白侧栏与细线选中指示、等宽信息区、无彩色按钮/标签/表单/更新面板，整体与卡片统一。
- 全新应用/托盘图标：黑色圆角方块 + 白色线条卡片，与应用界面风格一致（v2.6.2 起恢复经典蓝色图标）。
- 仅修改前端样式、图标与版本号，翻译、取词、快捷键、BumpAPI 验签更新等全部功能保持不变。

## v2.4.0 更新：翻译字数不再强制限制

- 删除内置的 1800 字分段上限与 1200 字分段目标；**翻译总字数不设上限**。
- 「设置 → 翻译 → 单次翻译字数上限（0 = 不限制）」由用户自行设置，默认 `0`：
  - `0`：不强制分段，整篇文本一次提交给模型（实际可处理长度由所选模型与接口上下文决定）；
  - 大于 `0`：按用户设定字数在句末标点或换行处分段，逐段翻译并合并，每段不超过设定值，总长度无上限；可填任意正整数，不再有内部硬编码档位。
- 单次请求的输出 token 预算由输入长度动态计算（2048～32768，默认模型混元翻译最大输出为 32K），不再固定 `max_tokens=2048`，减少长译文被截断。
- 缓存键包含分段字数设置，修改设置后不会误用旧分段结果。
- 新增 `translate_chunk_chars` 设置字段；旧配置缺失时默认 `0`，不影响迁移。

## v2.3.1 更新：精简更新设置

- 移除「设置 → 关于」页的「BumpAPI 接口地址」输入框，并彻底删除 `update_feed_url` 设置字段及命令参数。BumpAPI 官方地址 `https://bump.tinyaii.cn` 固定内置；开源项目如需自建服务或更换地址，直接修改源码中的 `BUMP_API_BASE` 即可。
- 修复「已是最新版本」时仍显示「下载更新 / 重启并安装」按钮的样式问题：补充 `.hidden` 隐藏规则，无更新时按钮不再显示。
- 旧 `settings.json` 中的 `update_feed_url` 字段会被自动忽略并在下次保存时移除，不影响其他设置。

## v2.3.0 更新：自动更新接入 BumpAPI

- 客户端通过 **BumpAPI**（`https://bump.tinyaii.cn`）查询版本，不再依赖自建 `latest.json` 清单。
- 内置公开 `app_key`：`app_8f6933b6cc26a2f9b0c4a72c`（应用名「划词卡片 SelectionCard」），通道 `stable`，平台 `windows-x64`。
- **强制验签**：使用内置 ECDSA P-256 公钥（`key_id=195f3d19`，SPKI PEM）验证 BumpAPI 响应；按官方 `payload_format` 重建 12 行待签名串（含 `release_notes_sha256`、`assets` 字典序拼接），签名必须为 64 字节 IEEE P1363 base64。算法、公钥 id、回显字段或签名任一不符即拒绝更新并提示手动下载。
- 验签通过后，「设置 → 关于」展示版本、更新说明、下载地址与 SHA-256；下载安装器后再次校验 SHA-256，通过后可一键退出、隐藏 PowerShell 助手静默运行 NSIS 安装器并重启新版。
- 启动约 6 秒后自动检查（可在关于页关闭自动检查，接口地址固定内置）；自动检查失败保持静默，只写调试日志，不弹错误框。发现新版本只在托盘提示，下载/安装需用户确认。
- 管理端 API 密钥只用于发布版本，**不写入客户端、源码或安装包**；客户端只内置公开的 `app_key`、接口地址与验签公钥。
- v2.2.0 的既有功能全部保留：SSE 流式逐字翻译、六点手柄拖动卡片、全局快捷键 `Ctrl+Alt+F9/F10/F11`、UIA 优先取词、术语表、翻译历史/收藏、朗读、DPAPI 加密 Key、单实例/二次启动打开设置。

## 截图

> 以下截图为 v2.13.1；设置中心统一使用新版卡片式蓝色界面，「设置 → 通用 → 外观 → 卡片大小与长度」包含尺寸预设以及整体大小、**文字大小（v2.13.0 新增）**、卡片宽度、译文显示长度四个滑杆；应用黑名单页已注明 Minecraft 运行时自动忽略（v2.13.1 新增），用户黑名单保持空白。卡片大小截图中尺寸为标准预设、文字大小 150%；演示数据与测试占位 Key 均非真实用户内容。

| 划选后弹出 | 点击「翻译」 | 深色主题 |
| --- | --- | --- |
| ![折叠状态](docs/screenshots/card-collapsed.png) | ![翻译展开](docs/screenshots/card-translate.png) | ![深色主题](docs/screenshots/card-translate-dark.png) |

| 设置 · 常规 | 设置 · 动作 | 设置 · 翻译 |
| --- | --- | --- |
| ![设置常规](docs/screenshots/settings-general.png) | ![设置动作](docs/screenshots/settings-actions.png) | ![设置翻译顶部](docs/screenshots/settings-translate.png) |

| 设置 · 翻译高级 | 设置 · 记录 | 设置 · 关于 |
| --- | --- | --- |
| ![设置翻译高级](docs/screenshots/settings-translate-advanced.png) | ![设置记录](docs/screenshots/settings-history.png) | ![设置关于](docs/screenshots/settings-about.png) |

| 设置 · 快捷键（v2.10.0 新增） | 设置 · MyMemory 免 Key 翻译 |
| --- | --- |
| ![设置快捷键](docs/screenshots/settings-hotkeys.png) | ![设置 MyMemory](docs/screenshots/settings-translate-mymemory.png) |

| 设置 · 卡片大小与长度（v2.13.0：标准预设 + 文字大小 150%） |
| --- |
| ![设置卡片大小与长度](docs/screenshots/settings-card-layout.png) |

| 设置 · 应用黑名单（v2.13.1：Minecraft 自动忽略说明，无需手动填写） |
| --- |
| ![设置应用黑名单](docs/screenshots/settings-blacklist.png) |

## 下载与安装

- GitHub Releases：<https://github.com/TinyAII/SelectionCard/releases>
- Gitee Releases：<https://gitee.com/ctsq/SelectionCard/releases>
- 最新安装包同时由 BumpAPI 发布：`app_key=app_8f6933b6cc26a2f9b0c4a72c`，`stable` / `windows-x64`，`download_url` 指向 Gitee Release 镜像（本地实测可直连下载）。

| 产物 | 大小 | SHA-256 |
| --- | ---: | --- |
| `SelectionCard_2.13.1_x64-setup.exe`（NSIS，推荐） | 2,161,202 字节 | `41488C54A635B4214D43721C5FC9657C2F350D44BFA5BB21E1D69940854A0ACF` |
| `SelectionCard_2.13.1_x64_zh-CN.msi`（WiX MSI） | 3,252,224 字节 | `5B9998CAFF1A0A70098F37B870C2822579BAA9727DC9A9637BAA2B1E353C48FE` |
| `SelectionCard.exe`（绿色便携版） | 6,262,784 字节 | `A1A69D3B553447F42351FDC0ADB805DA8946FFCF4ED935AF0A4C17AEE0C5947F` |

- **NSIS**：默认按当前用户安装到 `%LOCALAPPDATA%\SelectionCard`，无需管理员权限；创建桌面与开始菜单快捷方式，注册卸载项 `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SelectionCard`。支持 `/S` 静默安装；卸载默认保留 `%APPDATA%\SelectionCard` 用户数据。缺少 WebView2 Runtime 时联网静默安装微软 Bootstrapper。
- **MSI**：简体中文界面，按机器安装（`ALLUSERS=1`，需要管理员权限）；UpgradeCode `{DC96CD9C-FDC6-5D3A-B7F6-3FFFA66F5619}`（跨版本保持不变）。
- **便携版**：单文件 exe，依赖 WebView2 Runtime；用户数据仍在 `%APPDATA%\SelectionCard`。
- 三种分发同为 v2.13.1，共用用户数据。安装包未做 Authenticode 代码签名（`NotSigned`），SmartScreen 可能提示未知发布者。
- **升级建议**：v2.2.0 及更早版本的自动更新仍读取旧 `latest.json`（仓库与 Release 已同步到 2.13.1）；v2.3.0 起自动更新统一走 BumpAPI。便携版自动更新会安装 NSIS 版到已有安装目录或默认目录；MSI 安装版建议手动用 MSI 升级。
- **源码构建**：Windows + Rust MSVC + Tauri CLI 2.x；`cd src-tauri` → `cargo tauri build --bundles nsis,msi --ci`。

## 使用

1. 启动后常驻托盘（经典蓝色图标 + 白色文本线条，无主窗口）；再次双击快捷方式会打开/前置设置窗口。
2. 任意应用中拖选或双击选词弹出卡片；全局快捷键 `Ctrl+Alt+F9` 翻译当前选区、`Ctrl+Alt+F10` 朗读、`Ctrl+Alt+F11` 打开设置。
3. 卡片动作：复制（成功后自动收起卡片）、翻译（流式逐字显示，可复制译文/重试；复制译文后也自动收起）、搜索、朗读；图钉固定；按住六点手柄拖动；`Esc` 关闭（即使固定）。
4. 新取词会取消固定、清空手动位置并收起旧译文；长文按段流式追加。
5. 托盘图标：左键单击/双击打开或前置设置窗口；右键菜单：设置…、检查更新…、暂停/恢复划词、以管理员身份重启、退出。
6. 设置中心（**v2.11.0 卡片式蓝色界面 + v2.12.0 卡片大小与长度 + v2.13.0 文字大小 + v2.13.1 游戏自动忽略**）：常规（触发/UIA/卡片配色（仅作用于悬浮卡片：经典黑白/蓝色渐变）/深浅主题/**卡片大小与长度（紧凑/标准/宽松/自定义：整体大小 85%–115%、文字大小 90%–160%、宽度 280–520px、译文显示长度 120–420px、恢复默认）**/搜索引擎/开机自启/黑名单（Minecraft Java 版、基岩版等运行时已内置自动忽略，无需手填））、动作（启用/隐藏/排序）、快捷键（翻译/朗读/打开设置三个全局快捷键，点击键帽录制、清除、恢复默认，侧栏实时显示翻译热键）、翻译（11 个内置平台选择器与独立配置页）、记录（收藏/复制/删除）、关于（数据目录/管理员重启/自动更新）。

## 数据目录与隐私

数据目录：`%APPDATA%\SelectionCard\`（测试可用 `SELECTION_CARD_DATA_DIR` 覆盖）。

| 文件 | 内容 |
| --- | --- |
| `settings.json` | 普通设置（`translate_provider` 当前翻译平台，默认 `siliconflow`；`provider_configs` 各平台 Base URL / 模型 / AppID 或 Region；`base_url`/`model` 为兼容旧版的硅基流动镜像字段；超时、触发、阈值、黑名单、`prefer_uia`、主题、`card_color`（`mono`=经典黑白默认 / `blue`=蓝色渐变）、语言、搜索引擎、术语表、`translate_chunk_chars`（单次翻译字数上限，0=不限制）、`save_history`、三个快捷键、`auto_check_update`、动作及顺序、自启）。不含任何 API Key，也不包含更新接口地址 |
| `secret.dat` | Windows DPAPI 加密的多平台密钥映射（`provider -> API Key / App Secret`，仅当前用户可解密）。旧版单个硅基流动 Key 自动迁移到 `siliconflow` 条目 |
| `history.json` | 本机翻译历史与收藏（明文 JSON，≤200 条） |
| `updates/` | 自动更新下载的安装器（SHA-256 校验通过后保存） |

环境变量：`SILICONFLOW_API_KEY`、`SILICONFLOW_MODEL`、`SELECTION_CARD_DATA_DIR`、`SELECTION_CARD_CONFIG`、`SELECTION_CARD_DEBUG_LOG`、`SELECTION_CARD_DISABLE_UPDATE_CHECK=1`、`--settings`。

## BumpAPI 接口使用（客户端）

```
GET https://bump.tinyaii.cn/api/v1/check
    ?app_key=app_8f6933b6cc26a2f9b0c4a72c
    &current_version=<当前版本>
    &platform=windows-x64
    &channel=stable
```

响应 `has_update=false` 表示已最新；`has_update=true` 时包含 `latest_version / release_notes / force_update / publish_time / platform / download_url / sha256 / channel / assets / current_version / app_key / signature / signature_alg / key_id`。客户端按 `GET /api/v1/pubkey` 的 `payload_format` 重建待签名串并验签，公开信息见 <https://bump.tinyaii.cn/api/v1/pubkey> 与 <https://bump.tinyaii.cn/docs/>。

- 验签公钥 id：`195f3d19`；算法：`ecdsa-p256-sha256-v1`。
- 发布版本由维护者通过管理端 `X-API-Key` 调用 `/api/admin/release` 完成；该密钥绝不提交仓库或内置客户端。
- 客户端接口地址固定为源码常量 `BUMP_API_BASE = "https://bump.tinyaii.cn"`，不提供设置项或运行参数覆盖；自建/换地址请修改源码并重新编译。

## 目录结构

```text
LICENSE                      GPL-3.0（GNU General Public License v3.0）
latest.json                  旧版客户端兼容清单（同步到 v2.13.1）
src/
    index.html / main.js                 卡片前端（动作条、拖动、流式打字机、固定/复制/朗读、配色与 CSS 变量尺寸应用）
    style-mono.css / style.css           卡片样式（经典黑白默认 / 蓝色渐变），工具栏、字号、面板宽度与译文显示长度由变量控制
    settings.html / settings.js          设置中心（卡片式蓝色界面、卡片大小/长度预设与滑杆、快捷键键帽录制、多平台翻译、记录、关于/更新面板）
    settings-modern.css                  设置中心新版卡片式蓝色样式（v2.11.0 起统一使用）
    provider-ui.css                      翻译平台选择器与快捷键录制组件样式
src-tauri/
  Cargo.toml / Cargo.lock / tauri.conf.json / capabilities/default.json
  src/lib.rs        窗口/托盘/命令/单实例/二次启动激活/取词线程/拖动/自动更新入口
  src/hook.rs       WH_MOUSE_LL + WH_KEYBOARD_LL + RegisterHotKey
  src/uia.rs        UI Automation TextPattern 取词
  src/selection.rs  Ctrl+C + 剪贴板取词/恢复
  src/translate.rs  多平台翻译适配（OpenAI 兼容 SSE 流式、DeepL、百度 MD5、有道 SHA-256、Azure、MyMemory、Google 免费接口）、缓存、术语表、长文分段
  src/updater.rs    BumpAPI 检查 + ECDSA P-256 验签 + 下载 SHA-256 + 静默安装助手
  src/history.rs / settings.rs / main.rs
scripts/dev/        开发自测脚本
```

## 实现要点

- **BumpAPI 验签**：`updater.rs` 中用 `p256` crate 解析内置 SPKI PEM 公钥，`Signature::from_slice` 接受 64 字节 P1363 (`r||s`)，以 `VerifyingKey::verify` 对 12 行 payload 做 SHA-256/ECDSA 验证；`release_notes_sha256` 由 `sha2` 计算；`assets` 按 platform 字典序拼接 `platform|url|sha256` 后用 `;` 连接。任一字段/算法/key_id 不匹配均不进入可用更新状态。
- **更新状态**：`UpdateStatus` 包含 `force_update`、`source`、`error` 等；关于页显示当前/最新版本、发布时间、安装包名、SHA-256、检查时间与来源。
- **流式翻译**：`stream:true` SSE 解析 `choices[0].delta.content`，前端 14ms 打字机队列逐字显示；最终以完整返回值对齐。
- **拖动/快捷键/既有能力**：沿用 v2.2.0 实现（拖动保存 `manual_pos`；快捷键在钩子线程消息循环中 `RegisterHotKey` 并可在保存后重注册）。

## 已验证（v2.13.1 实测）

- **Minecraft 进程内置自动忽略（v2.13.1）**：`lib.rs` 新增内置运行时列表，取词处理在读取任何 UIA/剪贴板之前先按前台进程匹配；`cargo test --lib` 共 **11 项通过**（新增 2 项测试：Java `java.exe` / `javaw.exe`、基岩版 `Minecraft.Windows.exe`、旧版 `Minecraft.exe`、预览版及大小写变体均自动忽略；Chrome、Word、记事本、VS Code、名称近似的 `myjava.exe` 不误伤）。在用户黑名单为空的情况下通过 CDP 验证设置页显示 v2.13.1 且保存后 `blacklist=[]`，说明无需用户手动添加；应用黑名单区域截图确认已显示自动忽略说明。未能在本测试环境驱动一台真实 Minecraft 实例，游戏内表现依据实际事件入口与进程匹配测试。
- **安装版升级（v2.13.1）**：安装版 v2.13.0 经真实 BumpAPI 验签、下载、静默安装并重启为 v2.13.1；升级后用户目录与配置保留。
- **独立文字大小（v2.13.0）**：测试版与升级后的安装版 CDP 实测设置页出现第四个滑杆「文字大小」，范围 `90–160`、步进 `5`、默认 `100%`、输出 `100%`；拖到 `150%` 时状态变为「有未保存的修改」，保存后 `get_settings` 与 `settings.json` 写入 `card_text_scale=150`，顶栏显示「已保存并应用」，重启后保持。整体 `100%` + 文字 `150%` 时工具栏字号 `18.75px`、面板标题 `15.75px`、小按钮 `16.5px`、译文 `20.25px`；工具栏按钮高仍为 `32px`、图标仍为 `15px`，卡片自动加宽至 `419px`、面板 `417px` 铺满；长译文显示高度仍 `200px`，`scrollHeight=2128px` 可滚动且 `textContent` 与输入全文一致。整体 `88%` + 文字 `160%`（紧凑预设保留独立文字值）时 `--card-font-scale=1.408`，工具栏按钮高 `28.16px`、字号 `17.6px`，图标缩为 `13.19px`（只随整体大小），译文 `19.008px`，展开面板铺满、正文可见高 `150px`、滚动完整且无裁切。蓝色渐变主题下同样实测 `style.css` 生效且字号一致。恢复默认回到 `100 / 100 / 380 / 200`；后端单元测试覆盖新字段默认值与钳制，`cargo test --lib` 9 项通过。测试仅使用复制数据目录。
- **安装版升级（v2.13.0）**：升级后的安装版显示 v2.13.0，设置写入 `card_text_scale=150` 后卡片实测工具栏字号 `18.75px`、译文 `20.25px`、卡片宽 `419`、正文可见高 `200`、长文完整可滚动；原配置保留 `translate_provider=siliconflow`、11 个平台、硅基流动已配置状态、三个默认快捷键及 `card_color=mono`。
- **卡片大小与长度设置（v2.12.0）**：v2.12.0 测试版与升级后的安装版 CDP 实测「设置 → 通用 → 外观 → 卡片大小与长度」分组正常渲染，默认回填 `100 / 380 / 200` 并高亮「标准」、隐藏「自定义」标记；三个滑杆范围与步进为 `85–115`、`280–520`、`120–420`，输出与填充进度随值更新。点击「紧凑」得到 `88 / 320 / 150`，保存后 `get_settings` 与 `settings.json` 写入正确、状态变为「已保存并应用」；拖动宽度到 `360` 时高亮清除并显示「自定义」徽标，保存持久化；点击「宽松」保存为 `110 / 440 / 280`，重启测试版后仍为宽松且控件回填；后端保存越界值 `1 / 9999 / 0` 被规范化返回 `85 / 520 / 120`；点击「恢复默认」回到标准并保存。新增 `cargo test --lib` 两项设置测试，合计 9 项全部通过。测试仅使用复制数据目录。
- **卡片尺寸实测（v2.12.0）**：默认标准（100% / 380px / 200px）折叠态卡片 `368×48`、工具按钮高 `32px` 字号 `12.5px`、窗口上报 `396×76`；展开态卡片宽 `382`、翻译面板 `380px`、译文 `13.5px`、正文可见高 `200px`、整窗 `410×327`，与 v2.11.0 原尺寸一致。紧凑自定义（88% / 360px / 150px）折叠态 `325×42`、工具高 `28.16px` 字号 `11px`；展开整窗 `390×268`，面板 `360px`、译文 `12px`、正文可见高 `150px`。宽松（110% / 440px / 280px）折叠态 `404×53`、工具高 `35.19px` 字号 `13.75px`；展开面板 `440px`、译文 `14.85px`、正文可见高 `280px`、整窗 `470×417`。标准下把宽度设为 `280px` 时实际卡片宽 `368px`、面板内侧 `366px` 且铺满卡片（`min-width:100%`），不会被工具栏裁切或留下空隙。长译文实测：正文 `scrollHeight` 为可见高度的 4–6 倍并可在卡片内滚动（`scrollTop` 正常向前），`textContent` 与输入全文逐字符一致，未截断或改写；流式追加自动滚动逻辑未变。后端支持按当前显示器工作区限制尺寸，正常屏幕实测尺寸均正确上报。
- **新版卡片式蓝色设置 UI（v2.11.0）**：v2.11.0 测试版与升级后的安装版 CDP 实测设置页加载 `settings-modern.css`，`body` 背景 `rgb(244,246,250)`、侧栏 `rgb(255,255,255)`、激活页签背景 `rgb(232,242,255)` / 文字 `rgb(22,119,255)`、卡片背景 `rgb(255,255,255)` / 圆角 `14px`、主按钮背景 `linear-gradient(rgb(54,151,255), rgb(22,119,255))`；固定顶栏标题随六个页签切换为「通用 / 动作 / 快捷键 / 翻译 / 记录 / 关于」并显示副标题，右上角状态胶囊在初始/保存后为绿色「已保存 / 已保存并应用」、修改后为琥珀色「有未保存的修改」。六个页签逐页截图复查无横向溢出（`scrollWidth == clientWidth`），记录页以干净演示数据截图、翻译页以测试占位 Key 截图。
- **键帽录制与侧栏热键（v2.11.0）**：快捷键页三个键帽按钮显示 `Ctrl + Alt + F9 / F10 / F11`，侧栏底部同步显示 `Ctrl + Alt + F9` 与「随时翻译选中文字」。点击翻译键帽后进入录制态（按钮「按下组合键…（Esc 取消）」、行高亮、反馈可见），按下 Ctrl+Alt 时按钮实时显示 `Ctrl + Alt + …`；模拟 Ctrl+F8 后值变为 `Ctrl+F8`，键帽与侧栏同步更新；朗读录制同一组合被拒绝并提示冲突；Esc 取消保留原值；「恢复默认快捷键」还原三个默认值并恢复键帽显示；保存后 `settings.json` 快捷键恢复默认、`translate_provider=siliconflow`、11 个平台与硅基流动已配置状态保留。测试仅使用复制数据目录，未改动真实用户设置。
- **独立快捷键页与录制（v2.10.0）**：v2.10.0 测试版 CDP 实测左侧导航包含「常规 / 动作 / 快捷键 / 翻译 / 记录 / 关于」六个标签；切换到「快捷键」后显示三个现有值 `Ctrl+Alt+F9 / Ctrl+Alt+F10 / Ctrl+Alt+F11` 及各自的「设置快捷键」「清除」按钮。点击「设置快捷键」后按钮变为「按下组合键…」，输入框进入录制态，按下 Ctrl+Alt 时占位提示实时变为 `Ctrl+Alt+…`；模拟 Ctrl+F8 录制成功写入 `Ctrl+F8`，再为朗读录制同一组合键被拒绝并提示与「翻译当前选中文字」冲突；`Esc` 取消后原值 `Ctrl+Alt+F10` 保留；模拟 Ctrl+Shift+F10 录制成功；无修饰键被拒绝；点击输入框也可录制 `Ctrl+Win+F12`；「清除」后保存得到空值。「恢复默认快捷键」还原三个默认值。保存后 `settings.json` 对应字段写入，日志显示 `hook: hotkey translate registered [Ctrl+F8]`、`hook: hotkey speak registered [Ctrl+Shift+F10]`、`hook: hotkey settings disabled`；恢复默认保存后再次正确注册。
- **v2.10.0 回归**：升级到 v2.10.0 后测试数据副本中 `translate_provider=siliconflow`、11 个平台仍在、`providers.siliconflow.api_key_configured=true`、快捷键为默认值、`card_color=mono`；测试仅使用复制数据目录，未改动真实用户设置。
- **多平台翻译（v2.9.0）**：v2.9.0 测试版 CDP 实测设置页渲染 11 个平台卡片，默认选中「硅基流动」并正确显示旧版迁移的密钥提示（不显示完整 Key）；真实调用硅基流动 `tencent/Hunyuan-MT-7B` 成功返回 `Simplicity is the ultimate sophistication. → 简单就是极致的精致。`，卡片流式路径正常。切换 MyMemory 后无需任何 Key，设置页「测试翻译」与卡片 `translate_text` 均真实返回译文；切换 DeepL/百度等页面时动态字段（密钥/AppID/Base URL/模型）按平台显隐。真实请求百度、有道使用测试凭据返回 `52003 UNAUTHORIZED USER` / `108` 等可读错误，未崩溃。
- **多平台配置与密钥持久化（v2.9.0）**：测试副本中同时为 DeepSeek、DeepL、自定义、百度、有道、Azure 填写测试密钥并切换页面，草稿互不覆盖；保存后 `settings.json` 的 `translate_provider` 与各平台非敏感配置正确写入，所有测试密钥均未明文出现在 `secret.dat`（DPAPI 加密映射，470 字节）；单独清除 DeepL Key 不影响硅基流动/DeepSeek/百度等已保存 Key；切回硅基流动保存后卡片翻译继续成功。测试仅使用复制数据目录，未改动真实用户设置或上传测试密钥。
- **旧版 Key 迁移（v2.9.0）**：复制真实旧版 `%APPDATA%\\SelectionCard` 后启动测试版，旧格式 `secret.dat` 成功解密迁移为 `siliconflow` 密钥，`translate_provider=siliconflow`、`providers.siliconflow.api_key_configured=true`，模型仍为 `tencent/Hunyuan-MT-7B`，无需重新填写 Key。
- **单元测试（v2.9.0）**：`cargo test --lib` 7 项通过，新增 MD5 标准向量（空串 / `abc`）与 SHA-256 标准向量测试，确认百度 sign 与有道 v3 sign 的哈希实现正确。
- **卡片配色可选（v2.8.0）**：v2.8.0 测试版 CDP 实测旧设置文件（无 `card_color`）加载后 `card_color=mono`、设置页加载 `settings-mono.css`、背景 `rgb(244,244,244)`、Logo 保持蓝渐变 `rgb(59,130,246)→rgb(29,78,216)`、主按钮黑底白字；卡片加载 `style-mono.css`、工具栏背景 `none`、图标文字 `rgb(68,68,68)`、卡片边框 `rgb(17,17,17)`。选择 `blue` 后设置页即时预览 `settings.css`（背景 `rgb(243,247,255)`、激活页签/主按钮为蓝色渐变白字），点击「保存并应用」后写入 `settings.json` 的 `card_color=blue`，卡片切换为 `style.css`（工具栏 `linear-gradient(rgb(59,130,246),rgb(29,78,216))`、白色图标文字）。再切回 `mono` 保存后两侧均恢复原版黑白灰。测试在复制数据目录进行，未改动真实用户设置。
- **自动更新迁移（v2.8.0）**：安装版 v2.7.1 通过真实 BumpAPI 验签、下载并静默安装重启为 v2.8.0；旧设置文件缺少 `card_color` 时安装版默认加载经典黑白并保留原有其他设置。
- **复制后自动关闭（v2.7.1）**：测试版通过 CDP 真实点击工具栏「复制」与面板「复制译文」两条路径：均调用 `copy_text` 成功后执行 `hide_card`；日志先出现面板展开尺寸再回到折叠尺寸 `398x78`，`card-hidden` 将面板重新收起、按钮文案复位。真实剪贴板测试后已恢复原内容；复制失败路径保留卡片并显示「复制失败」。
- **蓝色渐变主题（v2.7.0）**：v2.7.0 测试版 CDP computed style 实测：卡片 `#bar` 背景 `linear-gradient(rgb(59,130,246), rgb(29,78,216))`、内容白色 `rgb(255,255,255)`；激活工具体为白底蓝字 `rgb(29,78,216)`；深色卡片面板保持 `rgb(17,17,17)` 深色底 + 浅色文字。设置页激活页签、`.logo`、主按钮背景均为同一蓝色渐变、文字白色；`.action-icon` 与排序按钮为同一渐变 + 白图标；页面背景 `rgb(243,247,255)`。九张 UI 截图已用 v2.7.0 主题重新生成。
- **图标恢复（v2.6.2）**：`src-tauri/icons/` 五个资源恢复为 v2.5.1 之前的蓝底白纹原版；v2.6.2 安装版设置页实测 `.logo` 为 38×38、`linear-gradient(rgb(59,130,246), rgb(29,78,216))`、文字 `rgb(255,255,255)` 的白色「划」，版本号 v2.6.2；六张设置页截图已用蓝 Logo 重新生成。
- **托盘事件（v2.6.1）**：`setup_tray` 补上 `.on_tray_icon_event`：左键 `MouseButtonState::Up` 和左键双击调用 `open_settings_window`，右键菜单回调不变；`cargo check`、`cargo build --release` 通过，v2.6.1 测试版与安装版均正常启动并注册托盘/全局钩子。
- **短词翻译（真实 API）**：v2.6.0 客户端实测 `Expand→展开`、`expand→展开`、`Expanded→展开的`、`Collapse→折叠`、`Settings→设置`、`Translation history→翻译历史`、`WoodEarth Downloader→WoodEarth 下载器`、`Apply→申请`、`Download→下载`、`Click to expand→点击以展开`、`Open source→开源`；`SelectionCard` 首次输出回显被 `short_output_bad` 拒绝，日志 `short text retry (first output rejected)` 后重试得到 `选择卡`。中文短词 `展开→expand`、`翻译历史→translation history`、`复制译文→Copy the translation`。长句仍走官方 Prompt + 流式输出，结果正常。
- **单元测试**：`cargo test --lib` 5 项通过（原有 3 项分段测试 + `short_labels_are_detected` + `short_translation_cleanup_and_echo_detection`）。
- **UI 渲染**：v2.5.1 测试与安装版均检查 computed style：浅色卡片背景 `rgb(255,255,255)`、边框 `rgb(17,17,17)`、文字 `rgb(17,17,17)`；深色卡片背景 `rgb(17,17,17)`、边框 `rgb(240,240,240)`、文字 `rgb(242,242,242)`；激活按钮浅色 `rgb(17,17,17)` 底/白字、深色 `rgb(242,242,242)` 底/深字；设置页背景 `rgb(244,244,244)`、侧栏 `rgb(250,250,250)`、主按钮黑底白字，界面无蓝色/彩色强调。
- **设置页回归**：常规、动作、翻译、翻译高级、记录、关于六个页签均以 v2.5.1 新样式实机渲染并截图；保存、热键重载、翻译记录写入、关于页 BumpAPI 检查均正常；4 个动作行与 3 个颜色变量正常，无样式错位。
- **应用图标**：v2.5.1 曾改为黑白线条版；v2.6.2 已恢复原版蓝色图标并重新打入 NSIS/MSI/便携版。
- **翻译字数（真实 API）**：默认 `translate_chunk_chars=0`，提交 2,376 字符英文文本，日志 `chunks=1`、`max_tokens=5774`、`finish_reason=Some("stop")`；设置为 `600` 后 1,360 字符文本分为 3 段（594+594+169，每段 ≤ 600）并合并成功；`cargo test --lib` 3 项分段单元测试通过。
- **BumpAPI 发布**：应用 `app_key=app_8f6933b6cc26a2f9b0c4a72c`；最新发布 `stable` / `windows-x64` / `2.13.1`，`sha256=41488c54…0acf`，`is_latest=true`，`assets[0].url` 指向 Gitee Release 安装包。查询 2.13.0 返回 `has_update=true, latest_version=2.13.1`；查询 2.13.1 返回 `has_update=false`。
- **BumpAPI 验签与自动更新（旧版 → 新版实测）**：安装版 v2.13.0 启动自动检查真实 BumpAPI，日志验签通过并发现 `latest=2.13.1`；`download_update` 从 BumpAPI 清单的 Gitee `download_url` 下载 2,161,202 字节并校验 SHA-256 = `41488c54a635b4214d43721c5fc9657c2f350d44bfa5bb21e1d69940854a0acf`；调用安装助手后旧进程退出，静默安装并重启为 v2.13.1，安装目录版本号验证通过；旧配置与用户数据保留。
- **安装包**：NSIS 2,161,202 字节、MSI 3,252,224 字节、便携版 6,262,784 字节；`ProductVersion=2.13.1`；`msiexec /a` 解出 `selection-card.exe` 6,262,784 字节版本 2.13.1。
- **下载源可达性**：本机实测 GitHub Release 资产下载连接被重置，Gitee Release 镜像可直连下载；因此 BumpAPI 版本记录的 `download_url` 指向 Gitee 镜像（GitHub Release 仍同步上传）。客户端验签针对 BumpAPI 返回的 Gitee URL，随后仍校验同一 SHA-256。
- **回归**：v2.4.0 的字数配置、v2.3.1 的 BumpAPI 验签/无更新隐藏按钮/移除接口地址，以及 v2.2 的流式逐字、拖动、快捷键保持沿用。

## 已知限制

- **安全模型**：BumpAPI 签名验证的是版本元数据（版本号、下载 URL、SHA-256、说明等）；安装包本体仍为未 Authenticode 签名的 NSIS 安装器，首次下载仍可能触发 SmartScreen。管理端 API 密钥泄露会导致对方可发布版本；如怀疑泄露请在 BumpAPI 侧重置密钥并重新发布/轮换签名公钥（公钥轮换需更新客户端内置 key_id 与 PEM）。
- **网络**：自动更新依赖 BumpAPI 与 `download_url` 可达；本机 GitHub 资产直连不稳定，故清单指向 Gitee。BumpAPI 不可达时自动检查静默失败，可手动前往发布页下载。
- **翻译长度**：应用不再限制总字数；默认 `translate_chunk_chars=0` 时整篇一次提交，实际可处理长度仍受所选模型/接口的上下文与输出 token 上限约束（默认混元翻译模型约 32K 上下文）。超长文本建议在设置中填写分段字数（如 1200～1800）自动分段；分段时超时按每段请求计算，不再有 2048 固定输出预算（动态预算 2048～32768）。翻译历史仍只保留截断后的记录，不影响卡片完整译文。
- **流式/拖动/快捷键/朗读**：沿用 v2.2 限制（无停止生成按钮、缓存仅内存、快捷键冲突可换绑、朗读无独立停止按钮、历史为本机明文等）。

## 开源与贡献

- 许可证：[GPL-3.0](LICENSE)（GNU General Public License v3.0；SPDX：`GPL-3.0-only`）。分发或修改本项目时请遵循 GPLv3 条款，并保留版权与许可证声明。
- 欢迎 Issue / PR；提交前请确保不包含任何真实 API Key（硅基流动 Key、BumpAPI `bp_` 管理密钥、GitHub/Gitee 访问令牌）、`secret.dat`、个人路径或构建产物。
- 欢迎通过 GitHub/Gitee Releases 下载；版本更新由 BumpAPI 统一分发。
