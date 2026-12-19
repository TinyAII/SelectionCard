# 划词卡片（SelectionCard）v2.3.1

> 在任意 Windows 应用里**拖选文字或双击选词**，鼠标旁弹出一个不抢焦点的小卡片：复制、流式逐字翻译、搜索、朗读。

[![GitHub](https://img.shields.io/badge/GitHub-TinyAII%2FSelectionCard-181717?logo=github)](https://github.com/TinyAII/SelectionCard)
[![Gitee](https://img.shields.io/badge/Gitee-ctsq%2FSelectionCard-C71D23?logo=gitee)](https://gitee.com/ctsq/SelectionCard)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

- GitHub：<https://github.com/TinyAII/SelectionCard>
- Gitee：<https://gitee.com/ctsq/SelectionCard>
- 问题反馈：<https://github.com/TinyAII/SelectionCard/issues>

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

> 卡片/设置截图为早期或 v2.2 界面；v2.3 关于页的自动更新区显示 BumpAPI 状态。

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

- GitHub Releases：<https://github.com/TinyAII/SelectionCard/releases>
- Gitee Releases：<https://gitee.com/ctsq/SelectionCard/releases>
- 最新安装包同时由 BumpAPI 发布：`app_key=app_8f6933b6cc26a2f9b0c4a72c`，`stable` / `windows-x64`，`download_url` 指向 Gitee Release 镜像（本地实测可直连下载）。

| 产物 | 大小 | SHA-256 |
| --- | ---: | --- |
| `SelectionCard_2.3.1_x64-setup.exe`（NSIS，推荐） | 2,108,547 字节 | `1985EDA3E6D9347B6D61DF6D490878A176093C3600070F7F71EBD8320C9DAF3A` |
| `SelectionCard_2.3.1_x64_zh-CN.msi`（WiX MSI） | 3,182,592 字节 | `4A0B7C62789064732D1203A69B4F85F5DFAF12E4590035B0DBD1EC3162374753` |
| `SelectionCard.exe`（绿色便携版） | 6,111,232 字节 | `7C400D67EF328BC9E8D65EB8ADAF1A3D907884E2AB20FD2594180135C56BCE60` |

- **NSIS**：默认按当前用户安装到 `%LOCALAPPDATA%\SelectionCard`，无需管理员权限；创建桌面与开始菜单快捷方式，注册卸载项 `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SelectionCard`。支持 `/S` 静默安装；卸载默认保留 `%APPDATA%\SelectionCard` 用户数据。缺少 WebView2 Runtime 时联网静默安装微软 Bootstrapper。
- **MSI**：简体中文界面，按机器安装（`ALLUSERS=1`，需要管理员权限）；UpgradeCode `{DC96CD9C-FDC6-5D3A-B7F6-3FFFA66F5619}`（跨版本保持不变）。
- **便携版**：单文件 exe，依赖 WebView2 Runtime；用户数据仍在 `%APPDATA%\SelectionCard`。
- 三种分发同为 v2.3.1，共用用户数据。安装包未做 Authenticode 代码签名（`NotSigned`），SmartScreen 可能提示未知发布者。
- **升级建议**：v2.2.0 及更早版本的自动更新仍读取旧 `latest.json`（仓库与 Release 已同步到 2.3.1）；v2.3.0 起自动更新统一走 BumpAPI。便携版自动更新会安装 NSIS 版到已有安装目录或默认目录；MSI 安装版建议手动用 MSI 升级。
- **源码构建**：Windows + Rust MSVC + Tauri CLI 2.x；`cd src-tauri` → `cargo tauri build --bundles nsis,msi --ci`。

## 使用

1. 启动后常驻托盘（蓝色图标，无主窗口）；再次双击快捷方式会打开/前置设置窗口。
2. 任意应用中拖选或双击选词弹出卡片；全局快捷键 `Ctrl+Alt+F9` 翻译当前选区、`Ctrl+Alt+F10` 朗读、`Ctrl+Alt+F11` 打开设置。
3. 卡片动作：复制、翻译（流式逐字显示，可复制译文/重试）、搜索、朗读；图钉固定；按住六点手柄拖动；`Esc` 关闭（即使固定）。
4. 新取词会取消固定、清空手动位置并收起旧译文；长文按段流式追加。
5. 托盘菜单：设置…、检查更新…、暂停/恢复划词、以管理员身份重启、退出。
6. 设置中心：常规（触发/UIA/主题/快捷键/搜索引擎/开机自启/黑名单）、动作（启用/隐藏/排序）、翻译（Key/接口/模型/目标语言/超时/术语表/缓存）、记录（收藏/复制/删除）、关于（数据目录/管理员重启/自动更新）。

## 数据目录与隐私

数据目录：`%APPDATA%\SelectionCard\`（测试可用 `SELECTION_CARD_DATA_DIR` 覆盖）。

| 文件 | 内容 |
| --- | --- |
| `settings.json` | 普通设置（接口、模型、超时、触发、阈值、黑名单、`prefer_uia`、主题、语言、搜索引擎、术语表、`save_history`、三个快捷键、`auto_check_update`、动作及顺序、自启）。不含 API Key，也不包含更新接口地址 |
| `secret.dat` | Windows DPAPI 加密的硅基流动 API Key（仅当前用户可解密） |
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
LICENSE                      MIT
latest.json                  旧版客户端兼容清单（同步到 v2.3.1）
src/
  index.html / style.css / main.js      卡片前端（动作条、拖动、流式打字机、固定/复制/朗读）
  settings.html / settings.css / settings.js  设置中心（关于页含 BumpAPI 更新面板）
src-tauri/
  Cargo.toml / Cargo.lock / tauri.conf.json / capabilities/default.json
  src/lib.rs        窗口/托盘/命令/单实例/二次启动激活/取词线程/拖动/自动更新入口
  src/hook.rs       WH_MOUSE_LL + WH_KEYBOARD_LL + RegisterHotKey
  src/uia.rs        UI Automation TextPattern 取词
  src/selection.rs  Ctrl+C + 剪贴板取词/恢复
  src/translate.rs  硅基流动 SSE 流式、缓存、术语表、长文分段
  src/updater.rs    BumpAPI 检查 + ECDSA P-256 验签 + 下载 SHA-256 + 静默安装助手
  src/history.rs / settings.rs / main.rs
scripts/dev/        开发自测脚本
```

## 实现要点

- **BumpAPI 验签**：`updater.rs` 中用 `p256` crate 解析内置 SPKI PEM 公钥，`Signature::from_slice` 接受 64 字节 P1363 (`r||s`)，以 `VerifyingKey::verify` 对 12 行 payload 做 SHA-256/ECDSA 验证；`release_notes_sha256` 由 `sha2` 计算；`assets` 按 platform 字典序拼接 `platform|url|sha256` 后用 `;` 连接。任一字段/算法/key_id 不匹配均不进入可用更新状态。
- **更新状态**：`UpdateStatus` 包含 `force_update`、`source`、`error` 等；关于页显示当前/最新版本、发布时间、安装包名、SHA-256、检查时间与来源。
- **流式翻译**：`stream:true` SSE 解析 `choices[0].delta.content`，前端 14ms 打字机队列逐字显示；最终以完整返回值对齐。
- **拖动/快捷键/既有能力**：沿用 v2.2.0 实现（拖动保存 `manual_pos`；快捷键在钩子线程消息循环中 `RegisterHotKey` 并可在保存后重注册）。

## 已验证（v2.3.1 实测）

- **BumpAPI 发布**：应用 `app_key=app_8f6933b6cc26a2f9b0c4a72c`；最新发布 `stable` / `windows-x64` / `2.3.1`，`sha256=1985eda3…af3a`，`is_latest=true`，`assets[0].url` 指向 Gitee Release 安装包。查询 2.3.0 返回 `has_update=true, latest_version=2.3.1`；查询 2.3.1 返回 `has_update=false`。
- **BumpAPI 验签与自动更新（旧版 → 新版实测）**：安装版 v2.3.0 启动自动检查真实 BumpAPI，日志 `update: BumpAPI signature verified OK (ecdsa-p256-sha256-v1)`、`update: BumpAPI available latest=2.3.1 current=2.3.0`；`download_update` 从 BumpAPI 清单的 Gitee `download_url` 下载 2,108,547 字节并校验 SHA-256 = `1985eda3e6d9347b6d61df6d490878a176093c3600070f7f71ebd8320c9daf3a`；调用安装助手后旧进程退出，静默安装并重启为 v2.3.1，安装目录版本号验证通过。
- **下载源可达性**：本机实测 GitHub Release 资产下载连接被重置，Gitee Release 镜像可直连下载；因此 BumpAPI 版本记录的 `download_url` 指向 Gitee 镜像（GitHub Release 仍同步上传）。客户端验签针对 BumpAPI 返回的 Gitee URL，随后仍校验同一 SHA-256。
- **验签失败拒绝**：代码路径对算法/key_id/回显字段/签名字节长度/ECDSA 验证失败均返回错误且不设置 `available=true`；`p256` 单元行为由真实签名正例验证。
- **设置 UI**：v2.3.1 关于页不存在 `#update_feed_url` 元素；无更新时「下载更新 / 重启并安装 / 更新说明」的 computed display 均为 `none`；保存设置后 `settings.json` 不再含 `update_feed_url`，其他设置与快捷键保持正常。
- **安装包**：NSIS 2,108,547 字节、MSI 3,182,592 字节、便携版 6,111,232 字节；`ProductVersion=2.3.1`；`msiexec /a` 解出 `selection-card.exe` 6,111,232 字节版本 2.3.1。
- **回归**：v2.3.0 已验证的流式逐字、拖动、快捷键、设置与历史保持沿用；v2.3.1 自动更新实测即由 v2.3.0 完整升级到 v2.3.1 并重启。

## 已知限制

- **安全模型**：BumpAPI 签名验证的是版本元数据（版本号、下载 URL、SHA-256、说明等）；安装包本体仍为未 Authenticode 签名的 NSIS 安装器，首次下载仍可能触发 SmartScreen。管理端 API 密钥泄露会导致对方可发布版本；如怀疑泄露请在 BumpAPI 侧重置密钥并重新发布/轮换签名公钥（公钥轮换需更新客户端内置 key_id 与 PEM）。
- **网络**：自动更新依赖 BumpAPI 与 `download_url` 可达；本机 GitHub 资产直连不稳定，故清单指向 Gitee。BumpAPI 不可达时自动检查静默失败，可手动前往发布页下载。
- **流式/拖动/快捷键/朗读**：沿用 v2.2 限制（无停止生成按钮、缓存仅内存、快捷键冲突可换绑、朗读无独立停止按钮、历史为本机明文等）。

## 开源与贡献

- 许可证：[MIT](LICENSE)。
- 欢迎 Issue / PR；提交前请确保不包含任何真实 API Key（硅基流动 Key、BumpAPI `bp_` 管理密钥、GitHub/Gitee 访问令牌）、`secret.dat`、个人路径或构建产物。
- 欢迎通过 GitHub/Gitee Releases 下载；版本更新由 BumpAPI 统一分发。
