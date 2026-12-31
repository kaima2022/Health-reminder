<p align="center">
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest">
    <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/src-tauri/icons/128x128@2x.png" width="88" alt="Health Reminder 应用图标">
  </a>
</p>

<h1 align="center">健康提醒助手&ensp;Health&nbsp;Reminder</h1>

<p align="center">帮你按时休息，也能设置日常提醒</p>

<p align="center">
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest"><strong>下载最新版</strong></a> ·
  <a href="./README.en.md">English</a>
</p>

<p align="center">
  <a href="#下载与安装"><img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-334155?style=flat" alt="支持 Windows、macOS 和 Linux"></a>
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest"><img src="https://img.shields.io/badge/Version-1.11.4-1677de?style=flat" alt="版本 1.11.4"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-087f72?style=flat" alt="MIT 许可证"></a>
</p>

<p align="center">
  <a href="#演示">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/screenshots/hero-zh-dark.webp">
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/screenshots/hero-zh-light.webp" width="100%" alt="左侧是内置提醒和自定义任务，右侧是护眼休息的全屏倒计时">
    </picture>
  </a>
</p>

## 为什么你需要它？

### 1. 真的能让你休息

- 到了休息时间，所有屏幕都会显示全屏倒计时，哪怕应用已收进托盘。
- 休息多久由你决定。临时有事可以一键暂停，开启强制休息模式后会禁用暂停和紧急解锁。

### 2. 贴心不打扰

- 休息前先提醒你保存工作。手头的事还差一点？可以推迟几分钟。
- 离开电脑一段时间后，应用可自动重置并暂停计时，避免刚回来就提醒你休息。

### 3. 简单好用

- 久坐、喝水、护眼提醒开箱即用，也能添加自定义任务，按间隔或每天定点提醒。
- 在悬浮窗里就能查看倒计时、暂停或恢复任务，不用切换窗口。

<details id="features">
<summary><strong>完整功能清单</strong></summary>

### 任务管理与排程

- **内置健康提醒**　久坐提醒默认每 45 分钟提示起身活动，喝水提醒每 60 分钟一次，护眼提醒每 20 分钟一次。
- **自定义任务**　可添加、重命名和删除日常提醒。内置和自定义任务都能单独启用、停用或更改排程。
- **间隔提醒与每日定点提醒**　按分钟循环计时，或按本地时间每天提醒一次或多次。多个时间点用逗号分隔，如 `10:30, 15:30`。
- **任务排序**　拖动任务卡片或用 ↑ / ↓ 调整顺序。托盘菜单同步排序，计时进度不变。

### 计时、统计与提醒规则

- **独立计时**　可暂停、继续或重置单个任务或全部提醒。重置会保留暂停状态和定点排程。
- **进度与统计**　主界面显示下次提醒倒计时、各任务的进度和剩余时间，以及休息次数、喝水次数和工作分钟数。
- **空闲检测**　可在一段时间无操作后重置并暂停间隔计时，回来后重新开始。默认阈值为 5 分钟，Linux 下依赖 X11。
- **Windows 系统锁屏**　锁定电脑时暂停计时，解锁后恢复此前状态，手动暂停的任务仍保持暂停。
- **合并任务**　临近的提醒可共用一次休息，默认合并阈值为 60 秒。已暂停或推迟的任务不参与合并，提前合并的定点提醒不会重复弹出。
- **休息时长策略**　合并时默认采用最先触发的任务时长，也可选最长时长。推迟时间始终按最先触发的任务计算。

### 通知与全屏休息

- **系统通知与预告**　每个任务都能设置提前通知的秒数，设为 0 可关闭预告。提示音可开关、试听、换成本地音频或恢复默认。
- **多显示器同步**　到点后所有屏幕全屏显示同一个休息倒计时，其他间隔计时暂停。每个任务可单独设置锁屏时长。
- **休息页外观**　可用本地图片自定义锁屏背景。淡入和淡出时长可分别设为 0–5 秒，0 表示关闭对应渐变。
- **结束休息**　倒计时结束后默认自动解锁，也可改为点击按钮、按回车或空格手动确认。休息页失去响应时，应用会尝试退出全屏并恢复计时。
- **推迟提醒**　每个任务可设置推迟分钟数。最大连续推迟次数默认 1 次，设为 0 可禁用推迟。
- **暂停与紧急解锁**　普通模式下可长按 3 秒紧急解锁，也可点「暂停全部提醒」退出全屏。中断的休息不计入完成次数。
- **强制休息模式**　休息期间禁用暂停和紧急解锁，推迟仍按设定的次数上限执行。
- **Windows 锁屏媒体处理**　休息时默认继续播放，也可仅暂停系统识别到的视频，或暂停全部正在播放的媒体。

### 悬浮窗与自定义倒计时

- **置顶倒计时**　自动显示最近的提醒，或指定一个任务。可在小窗内切换、暂停、继续或重置任务，也能打开主窗口或隐藏小窗。
- **自定义倒计时**　为一次性事件设置标题、目标日期和时间，到点后通过系统通知和提示音提醒。
- **尺寸与配色**　支持拖动和缩放，可调宽度、字号和透明度，提供多种预设配色、透明主题以及自定义背景色和文字色。
- **靠边自动隐藏**　小窗贴边后，鼠标移开时收起，靠近时展开。多屏环境下也可沿两块屏幕的交界处收起。

### 快捷键与后台运行

- **全局快捷键**　支持 Windows、macOS 和 Linux X11，默认关闭。可分别绑定主窗口和悬浮窗的显示与隐藏，设置时检查按键冲突，操作后显示短暂提示。
- **计时快捷键**　可为全部提醒和单个任务分别绑定组合键。轻按暂停或继续，按住 3 秒重置对应计时。
- **休息页快捷键**　推迟和长按 3 秒紧急解锁只在休息页生效，遵循强制休息模式和推迟次数限制。
- **系统托盘**　关闭主窗口后继续后台计时。托盘可查看剩余时间和快捷键，切换窗口、暂停或继续全部提醒、重置单个或全部任务、重启或退出应用。
- **开机自启动与静默自启**　登录系统后可自动启动，也可选择直接收进托盘。
- **macOS 菜单栏与 Dock**　可隐藏 Dock 图标，从菜单栏重新打开主窗口。全屏休息期间 Dock 图标会临时显示。

### 界面、配置与更新

- **语言与主题**　支持简体中文和英文、浅色和深色主题。高级设置可折叠，偏好保存在本机。
- **配置迁移**　用 JSON 导出或导入任务、顺序、快捷键和偏好设置，兼容旧版 `settings.json`。导入前会校验配置并请你确认替换。
- **本机设置**　迁移时保留本机的开机自启、Dock 图标、更新代理、提示音文件和背景图片设置。统计数据和当前计时进度不随配置迁移。
- **版本更新**　启动时自动检查，也可手动检查。有适用的更新包时可在应用内下载安装并重启。Windows 还支持用 Scoop 安装和更新。
- **更新代理**　检查更新和下载时可使用 HTTP、HTTPS 或 SOCKS5 代理，支持测试连接。

</details>

## 演示

<p align="center">
  <a href="./docs/media/demo-zh.mp4?raw=true">
    <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/media/demo-zh.webp" width="800" alt="播放 30 秒演示，查看任务设置、悬浮窗和全屏提醒">
  </a>
</p>

## 界面一览

<table align="center">
  <tr>
    <th align="center">主界面</th>
    <th align="center">任务排程</th>
    <th align="center">悬浮窗</th>
  </tr>
  <tr>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@336e561c195bf6e0d9ec3fa0f9e5b78e86353e17/docs/screenshots/dashboard-zh.png" width="216" alt="今日休息与喝水次数，距离下次护眼休息还有 12 分 34 秒"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@336e561c195bf6e0d9ec3fa0f9e5b78e86353e17/docs/screenshots/daily-zh.png" width="194" alt="每 45 分钟提醒起身，每天 10:30 和 15:30 提醒喝水"></td>
    <td align="center">
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/timer-menu-zh.png" width="174" alt="展开菜单查看和切换任务"><br>
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@3308ed844ea1e395e652d33c5b95959a823dc94b/docs/screenshots/timer-next-zh.png" width="174" alt="悬浮窗显示护眼倒计时"><br>
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@3308ed844ea1e395e652d33c5b95959a823dc94b/docs/screenshots/timer-custom-zh.png" width="174" alt="自定义午休倒计时">
    </td>
  </tr>
  <tr>
    <th align="center">简洁设置</th>
    <th align="center">高级设置</th>
    <th align="center">快捷键</th>
  </tr>
  <tr>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/settings-basic-zh.webp" width="212" alt="收起高级选项，设置强制休息、媒体处理、主题和快捷键"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/settings-advanced-zh.webp" width="214" alt="展开高级设置，调整自动解锁、空闲检测、合并提醒和推迟次数"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/shortcuts-zh.webp" width="196" alt="为全部提醒、单个任务和休息页操作设置快捷键"></td>
  </tr>
</table>

## 下载与安装

打开 [最新版下载页](https://github.com/kaima2022/Health-reminder/releases/latest)，在 **Assets** 中选择适合你系统的安装包。

| 系统 | 下载哪个文件 |
| --- | --- |
| Windows | 64 位系统选 `_x64-setup.exe` |
| macOS | Apple 芯片选 `_aarch64.dmg`，Intel 芯片选 `_x64.dmg` |
| Linux x86-64 | Debian / Ubuntu 选 `_amd64.deb`，也可下载 `_amd64.AppImage` 并赋予执行权限 |

**macOS 首次打开**　如果 v1.11.1 提示“已损坏”，请下载新版 DMG，重新将应用拖入「应用程序」。本版采用临时签名，未经 Apple 公证。遇到安全提示时，请参阅 [Apple 的说明](https://support.apple.com/zh-cn/102445)。

<details>
<summary>在 Windows 上用 Scoop 安装或更新</summary>

首次安装时添加软件源，再安装应用。

```powershell
scoop bucket add health-reminder https://github.com/kaima2022/Health-reminder
scoop install health-reminder
```

后续更新运行 `scoop update health-reminder`。

</details>

## 文档与支持

[使用指南](./docs/guide-zh.md) · [反馈问题](https://github.com/kaima2022/Health-reminder/issues) · [参与贡献](./CONTRIBUTING.md) · [发布记录](https://github.com/kaima2022/Health-reminder/releases)

<details>
<summary>从源码运行和构建</summary>

应用使用 Tauri 2 和 Rust 运行后台计时器，界面使用 Vite、原生 JavaScript 和 CSS。安装 Node.js、Rust 和 [Tauri 平台依赖](https://v2.tauri.app/start/prerequisites/) 后，在项目根目录运行以下命令。

```bash
npm ci
npm run tauri dev
```

运行 `npm run tauri build -- --no-bundle` 可构建本机可执行文件。制作安装包使用 `npm run tauri build`，发布更新包需要配置签名密钥。

</details>

<details open>
<summary>版本记录</summary>

### v1.11.4 (2026-12-31)

- 修复 macOS 休息页右侧出现白边或滚动条、倒计时未铺满屏幕的问题。退出休息后恢复主窗口原有的大小、位置和标题栏按钮，原先隐藏的窗口继续隐藏。（[#41](https://github.com/kaima2022/Health-reminder/issues/41)、[#42](https://github.com/kaima2022/Health-reminder/pull/42)）
- 修复 Apple 芯片和 Intel Mac 检查更新时提示找不到平台的问题。两个架构分别提供签名更新包，手动安装仍请选择 DMG。（[#39](https://github.com/kaima2022/Health-reminder/issues/39)、[#40](https://github.com/kaima2022/Health-reminder/pull/40)）

感谢 [@Lucentio-Huang](https://github.com/Lucentio-Huang) 反馈问题并提交两项修复。

### v1.11.3 (2026-12-31)

- macOS 新增「隐藏 Dock 图标」开关，默认关闭。开启后可从菜单栏打开主窗口，全屏休息时会临时显示 Dock 图标，结束后自动隐藏。感谢 [@Lucentio-Huang](https://github.com/Lucentio-Huang) 提出 [#37](https://github.com/kaima2022/Health-reminder/issues/37) 并提交 [#38](https://github.com/kaima2022/Health-reminder/pull/38)。

### v1.11.2 (2026-12-30)

- 修复 macOS 应用包签名不完整的问题（[#35](https://github.com/kaima2022/Health-reminder/issues/35)，感谢 [@Lucentio-Huang](https://github.com/Lucentio-Huang) 提交 [#36](https://github.com/kaima2022/Health-reminder/pull/36)）。发布前会分别检查 Apple 芯片和 Intel 镜像内的应用签名及资源完整性。

### v1.11.1 (2026-12-28)

- 「高级设置 → 合并任务」新增「休息时长策略」（[#34](https://github.com/kaima2022/Health-reminder/issues/34)）。默认沿用最先触发的任务时长，也可选择「按时长最长的任务」。
- 例如，20 秒的护眼休息先触发，随后合并 120 秒的久坐休息。选择最长时长后，两项共用一次 120 秒的休息。合并范围和推迟规则保持不变。

### v1.11.0 (2026-12-28)

- 在「系统设置 → 配置迁移」中导入或导出任务、快捷键和偏好设置。开机自启、更新代理、提示音文件和背景图片沿用本机设置。
- 快捷键操作后会显示 2 秒提示。支持显示或隐藏主窗口和悬浮窗，按住暂停键 3 秒可重置对应计时。
- 拖动任务卡片即可排序。托盘菜单同步显示启用的任务、剩余时间和已设置的快捷键。
- 休息页可以分别设置淡入和淡出时长，设为 0 即可关闭。感谢 [#33](https://github.com/kaima2022/Health-reminder/issues/33) 的建议。

### v1.10.0 (2026-12-27)

- 新增可选的全局快捷键（[#32](https://github.com/kaima2022/Health-reminder/issues/32)）。在「系统设置 → 快捷键」中，可以为全部提醒和单个任务分别设置暂停与继续的组合键。默认关闭。
- 休息时点「暂停全部提醒」即可退出全屏，本次不计入完成次数。推迟和长按 3 秒紧急解锁也能用快捷键操作。强制休息模式下仍无法提前解锁或暂停。

### v1.9.5 (2026-12-21)

- 修复暂停后重置计时、系统锁屏与手动暂停重叠时，倒计时被额外延长的问题。
- 合并提醒时跳过已暂停或推迟的任务。提前合并的定点提醒在原定时间不会再次弹出。
- 修复在主窗口更改设置时，悬浮窗的尺寸、字号和所选任务被覆盖的问题。
- 修复英文休息倒计时的单位显示。副屏窗口连续创建失败 3 次后，应用会等待 5 分钟，在下次休息时重试。

### v1.9.4 (2026-12-21)

- 悬浮窗贴边收起再展开后，现在能继续响应窗口移动，并保存调整后的宽度和字号。

### v1.9.3 (2026-12-21)
- **多屏锁屏稳定性修复**（[#31](https://github.com/kaima2022/Health-reminder/issues/31)）：调整副屏 WebView2 的创建和销毁流程，降低连续锁屏后窗口残留、提醒停止及应用卡死的风险，并统一主副屏倒计时。
- **锁屏异常恢复**：加入前后端心跳检测，当前端失去响应时尝试解除锁屏并恢复任务计时，同时记录副屏窗口异常。
- **依赖更新**：升级 Tauri 至 2.10，统一 Rust 和前端依赖版本。

### v1.9.2 (2026-10-17)
- **更新代理**（[#30](https://github.com/kaima2022/Health-reminder/issues/30)）：新增可持久化的自定义代理设置，支持 HTTP、HTTPS 和 SOCKS5，用于检查更新与下载安装，并提供代理连通性测试。

### v1.9.1 (2026-10-07)
- **锁屏重置计时修复**（[#28](https://github.com/kaima2022/Health-reminder/issues/28)）：锁屏期间手动重置任务后，退出锁屏不会再错误补偿休息时长，避免下一轮倒计时被延长。
- **静默自启动修复**（[#29](https://github.com/kaima2022/Health-reminder/issues/29)）：静默自启动时延后通知权限请求，并提前渲染主界面，避免登录后隐藏窗口阶段触发系统权限流程导致白屏。
- **托盘重启入口**：新增“重启软件”菜单项，便于从托盘快速恢复应用状态。

### v1.9.0 (2026-08-28)
- **锁屏提醒行为修复**（[#27](https://github.com/kaima2022/Health-reminder/issues/27)）：无论是否开启强制休息模式，提醒到点后都会显示完整锁屏界面；强制休息模式现在只负责隐藏长按紧急解锁按钮，不再改变提醒方式。
- **锁屏媒体策略**（[#27](https://github.com/kaima2022/Health-reminder/issues/27)）：新增“不暂停媒体”“仅暂停识别到的视频”和“暂停全部媒体”三档设置。默认不干预媒体；仅视频模式只暂停 Windows 明确报告为视频的会话，音乐和未知类型保持播放。

### v1.8.7 (2026-08-27)
- **Linux 锁屏稳定性修复**（[#26](https://github.com/kaima2022/Health-reminder/issues/26)）：锁屏看门狗对窗口和显示器的访问统一切换到 Tauri 主线程，避免 Linux GTK/GDK 在后台线程调用时出现内存损坏和崩溃。
- **锁屏窗口恢复更稳健**：显示器重新扫描期间先释放锁屏状态锁，再按当前锁屏代次回写窗口列表，减少显示器变化时的竞争与卡死风险。

### v1.8.6 (2026-08-20)
- **锁屏媒体暂停修复**（[#25](https://github.com/kaima2022/Health-reminder/issues/25)）：Windows 锁屏开始前会先暂停正在播放的浏览器媒体会话，并仅对确认正在出声的本地播放器窗口发送暂停命令，避免已暂停的播放器被误触发为播放状态。
- **锁屏启动鲁棒性**：媒体暂停最多等待短时间，不会因为系统媒体 API 或播放器响应变慢而拖住锁屏启动。

### v1.8.5 (2026-08-13)
- **紧急解锁稳定性修复**（[#24](https://github.com/kaima2022/Health-reminder/issues/24)）：长按 3 秒紧急解锁改为 Pointer 捕获与固定 deadline 计时，减少锁屏窗口抢焦点或事件丢失时长按无效的问题。
- **复制屏锁屏显示修复**（[#24](https://github.com/kaima2022/Health-reminder/issues/24)）：多显示器锁屏按显示器几何去重，双屏复制/镜像场景不会再为同一桌面坐标额外补出副屏锁屏窗口，减少倒计时错乱和无法退出。

### v1.8.4 (2026-08-13)
- **锁屏退出可靠性修复**（[#21](https://github.com/kaima2022/Health-reminder/issues/21)）：收紧锁屏结束时的任务重置与后端锁屏态释放顺序，避免倒计时归零边界下锁屏界面和主界面反复切换。
- **媒体播放联动**（[#22](https://github.com/kaima2022/Health-reminder/issues/22)）：Windows 上进入锁屏前会尝试暂停正在播放的媒体会话，减少休息时视频或音乐继续播放。
- **鲁棒性维护**：通知确认增加防重入保护，批量重置任务后统一刷新倒计时；Rust 后端通过 clippy 严格检查并清理静态告警。

### v1.8.3 (2026-08-12)
- **安全维护**（[CVE-2026-31812](https://github.com/advisories/GHSA-6xvm-j4wr-6v98)）：将 `quinn-proto` 从 `0.11.13` 更新到 `0.11.14`，修复 QUIC transport parameter 解析异常可能导致的远程拒绝服务风险。
- **发布处理**：未合并外部自动扫描 PR [#20](https://github.com/kaima2022/Health-reminder/pull/20)，由维护者在主分支重新应用同等修复并完成验证。

### v1.8.2 (2026-08-11)
- **锁屏触发可靠性修复**（[#19](https://github.com/kaima2022/Health-reminder/issues/19)）：修复极短锁屏时长和倒计时归零边界下可能漏弹锁屏的问题，前端会主动确认后端待触发任务并在处理完成后回执。
- **锁屏输入防护**（[#19](https://github.com/kaima2022/Health-reminder/issues/19)）：锁屏倒计时期间拦截键盘、滚轮和非锁屏控件点击，减少误操作背景窗口。

### v1.8.1 (2026-07-03)
- **悬浮窗外观热修**：移除悬浮窗外侧阴影，并弱化右下角拖拽提示，透明/浅色主题下更干净。
- **靠边隐藏触发收紧**：将靠边吸附检测范围从宽松距离收窄到贴边触发，避免离边较远时提前隐藏。

### v1.8.0 (2026-07-03)
- **悬浮窗靠边隐藏优化**（[#18](https://github.com/kaima2022/Health-reminder/issues/18)）：新增靠边自动隐藏与鼠标靠近自动展开，区分外侧屏幕边缘和双屏中间接缝，避免跨屏横跳或展开到另一块屏。
- **悬浮窗交互稳定性**（[#18](https://github.com/kaima2022/Health-reminder/issues/18)）：折叠态禁用拖拽/缩放误触，隐藏条被移动时会自动回到原边缘，减少小概率无法拉出的情况。
- **悬浮窗外观设置**：支持更窄宽度、字体大小、透明度、背景色和文字色配置，设置区去除多余说明文字，保持界面更紧凑。

### v1.7.5 (2026-06-13)
- **v1.7 稳定性维护**：统一全局暂停、单任务暂停、系统锁屏、应用锁屏和空闲状态的冻结逻辑，悬浮窗暂停后剩余时间保持稳定，不再异常增加。
- **更新与发布体验修复**（[#13](https://github.com/kaima2022/Health-reminder/issues/13)、[#14](https://github.com/kaima2022/Health-reminder/issues/14)）：修复推迟计时少一分钟、暗夜模式下拉栏、语言切换后提醒文案、通知兜底、悬浮窗主窗口按钮、版本显示、Release 构建并发和检查更新错误提示不可见等问题。

### v1.7.0 (2026-06-07)
- **悬浮窗倒计时**（[#12](https://github.com/kaima2022/Health-reminder/issues/12)、[#16](https://github.com/kaima2022/Health-reminder/issues/16)）：新增置顶椭圆形悬浮窗，可显示下一个健康提醒或自定义目标倒计时，并支持蓝色、绿色、青色、深色主题。
- **悬浮窗任务控制**（[#16](https://github.com/kaima2022/Health-reminder/issues/16)）：下拉图标可展开任务列表，支持切换当前显示任务；暂停/恢复只作用于当前任务，默认模式会提示最近可触发任务。
- **定点提醒**（[#15](https://github.com/kaima2022/Health-reminder/issues/15)）：自定义任务支持 `interval` 与 `daily` 两种调度，daily 可配置多个 `HH:mm` 时间点。

### v1.6.2 (维护版)
- **自定义提示音**（[PR #10](https://github.com/kaima2022/Health-reminder/pull/10)）：支持选择本地音频作为提醒音，并保留默认系统提示音兜底。
- **静默自启**（[#9](https://github.com/kaima2022/Health-reminder/issues/9)）：开机自启可直接隐藏到托盘，减少启动打扰。
- **通知诊断**（[#13](https://github.com/kaima2022/Health-reminder/issues/13)）：系统通知失败时不再静默失败，会回退到应用内提醒。
- **发布链路**（[#14](https://github.com/kaima2022/Health-reminder/issues/14)）：统一更新器、Scoop manifest 与文档链接到 `kaima2022/Health-reminder`。

### v1.6.1 (2026-02-04)
- **暗夜配色**：优化暗色主题配色与对比度，夜间使用更舒适。
- **Logo 去白边**：应用图标去除白边（含 iOS AppIcon），显示更干净。
- **空闲横幅显示时间**：空闲提示横幅新增空闲时长显示。

### v1.6.0 (2026-01-31)
- **自定义锁屏背景**：新增锁屏背景图片自定义功能，可在设置中选择本地图片作为锁屏背景。
- **多屏背景同步**：副屏锁屏现在也会显示自定义背景图片，与主屏保持一致。
- **Linux 多屏锁定增强**：优化 Linux 平台多屏锁定机制，看门狗检测频率提升至 200ms，增强 X11/Wayland 兼容性。
- **修复**：修复 Tauri v2 对话框插件返回值导致图片路径无法正确保存的问题。

### v1.5.9 (2026-01-27)
- **空闲重置通知横幅**：新增空闲检测横幅通知，当检测到用户空闲并重置任务时，显示美观的紫色通知横幅，点击"知道了"关闭。
- **UI 优化**：将"空闲检测阈值"设置移至"空闲时重置并暂停任务"开关下方，开关关闭时自动隐藏阈值设置，界面更简洁。
- **文案优化**：将"空闲时重置任务"更名为"空闲时重置并暂停任务"，更准确描述功能行为。

### v1.5.8 (2026-01-20)
- **计时器修复**：修复了推迟任务后，其他禁用任务的剩余时间异常增长的问题（涉及 timer_resume、timer_set_system_locked、timer_set_lock_screen_active 三处时间补偿逻辑）。
- **Scoop 安装修复**：修复了 Scoop bucket 文件中 URL 和 hash 位置错误导致无法安装的问题。
- **CI/CD 修复**：修复了 GitHub Action 中 bucket 更新脚本未正确更新 architecture.64bit.url 和 hash 的问题。

### v1.5.7 (2026-01-16)
- **合并任务功能 (Merge Tasks)**：新增“合并任务”功能，当多个任务临近触发时（可设置阈值），系统会智能地将其合并为一次休息，避免连续不断的打断，彻底解决“刚坐下又响了”的烦恼。
- **锁屏体验优化**：锁屏界面现可显示所有合并的任务名称，让您清楚知道当前休息包含哪些项目。
- **逻辑修复**：修复了在合并任务时，推迟操作和解锁操作未能正确清理所有相关任务的问题。

### v1.5.6 (2026-01-13)
- **Bug 修复**：修复了界面最小化时可能导致锁屏功能异常的问题。

### v1.5.5 (2026-01-13)
- **macOS 修复**：修复了点击 Dock 栏图标无法唤起主窗口的问题。

### v1.5.4 (2026-01-10)
- **国际化支持 (i18n)**：新增中英文语言切换功能，界面右上角可快速切换语言
- **多语言托盘菜单**：托盘右键菜单支持中英文实时切换
- **多屏锁屏语言同步**：修复副屏锁屏显示语言与主屏不一致的问题
- **英文 README**：新增 [README.en.md](./README.en.md) 英文文档

### v1.5.3 (2026-01-09)
- **锁屏保活与修复**：修复了 Windows 10 下强制锁屏窗口可能被最小化或丢失焦点的问题（Watchdog 机制）。
- **推迟功能 (Snooze)**：新增“推迟”功能，支持自定义每次推迟的时长（默认 5 分钟），并正确显示推迟倒计时。
- **新增自动退出锁屏**：新增“倒计时结束自动解锁”选项，无需手动点击确认即可退出锁屏。
- **严格模式**：**新增严格模式，严格模式下，必须好好休息，禁止退出，要好好爱护身体奥！**
- **严格模式增强**：新增“严格模式允许推迟”选项；严格模式下默认隐藏推迟按钮，且支持设置最大推迟次数。
- **提醒预告**：新增任务触发前的预告通知（默认提前 5 秒），支持每任务独立配置。
- **UI/UX 升级**：
    - **高级设置折叠**：将不常用的系统设置收纳至“高级设置”折叠面板，界面更清爽。
    - **卡片设置优化**：重构任务卡片底部设置栏，采用 Grid 布局且默认收起，支持一键展开配置。
    - **右键菜单增强**：托盘右键菜单新增“重置单个任务”子菜单。
- **性能优化**：降低了长期运行的内存占用。

### v1.5.2 (2026-01-04)
- **跨平台空闲检测**：新增系统空闲检测功能，支持 Windows、macOS、Linux 三平台。
- **空闲自动重置**：用户无操作超过设定阈值时，自动重置已勾选的任务倒计时。
- **空闲阈值可配置**：支持在设置中自定义空闲检测阈值（1-60 分钟）。
- **任务级别控制**：每个任务可独立设置是否启用空闲时重置功能。
- **UI 优化**：统一任务卡片底部区域样式，提升视觉一致性。

### v1.5.1 (2025-12-27)
- **后端定时器重构**：将计时逻辑从前端 JavaScript 移至 Rust 后端，解决 macOS App Nap 和窗口最小化时计时器被节流导致倒计时变慢的问题。
- **跨平台计时精准**：采用系统级线程定时器，不受 WebView 节流影响，Windows/macOS/Linux 表现一致。
- **准时提醒保障**：即使应用在后台或最小化状态，也能准时触发提醒通知。

### v1.5.0 (2025-12-26)
- **自动更新系统**：启动时自动检测新版本，支持设置中手动检查，显示版本状态，一键完成更新安装。
- **安全签名验证**：采用非对称加密签名机制，GitHub Actions 自动构建、签名并生成更新文件。
- **优化用户体验**：Toast 消息提示替代弹窗，3秒自动消失，操作流畅不打断。



### v1.4.9 (2025-12-25)
- **锁屏停止计时**：锁屏期间暂停所有任务计时，避免休息时错过提醒。
- **托盘暂停功能**：右键菜单新增"暂停/继续"选项，快速控制计时状态。

### v1.4.8 (2025-12-24)
- **多屏锁屏适配**：锁屏时覆盖所有显示器，防止在副屏继续工作。
- **手动确认完成**：锁屏倒计时结束后需手动点击确认是否完成休息。
- **自动最小化**：锁屏结束后软件自动最小化到托盘。
- **Scoop 安装支持**：Windows 用户可通过 Scoop 包管理器安装和更新。

### v1.4.7 (2025-12-23)
- **强制休息锁屏**：新增锁屏功能，提醒触发时全屏锁定，确保真正休息。
- **锁屏时长可配置**：支持 10s / 20s / 30s 三档锁屏时长选择。
- **紧急解锁**：长按 3 秒可紧急解锁，防止耽误紧急任务。
- **自动弹出**：锁屏时自动弹出窗口，即使最小化到托盘也能正常触发。

### v1.4.6 (2025-12-22)
- **双图标修复**：修复显示两个图标的问题。
- **托盘悬浮提示**：鼠标悬浮显示所有任务剩余时间。
- **右键菜单增强**：右键菜单增添"重置所有任务时间"功能。
- **版本显示修复**：修复软件版本显示问题。

### v1.4.4 (2025-12-21)
- **打包优化**：修复了 Linux Debian 包名规范问题，并内置了完整的运行时依赖声明。
- **逻辑修复**：实现了非阻塞计时，提醒触发后立即开始下一轮计时，不再依赖用户点击。
- **功能实做**：彻底完成“系统设置”模块，包括真实的开机自启控制和音效测试功能。
- **CI/CD 增强**：优化了 GitHub Actions 脚本，支持 macOS Apple Silicon 原生构建。

### v1.3.0 (2025-12-21)
- **UI 重写**：全面采用 Apple 设计语言，重构了看板和任务卡片。
- **通知系统**：修复了 Tauri 2.0 系统通知失效问题，集成原生 Rust 通知插件。
- **输入优化**：重构渲染引擎实现局部刷新，解决了修改分钟数时的焦点丢失问题。

### v1.0.0 (2025-12-20)
- 初始版本发布，包含基础的久坐、喝水、护眼倒计时功能。

</details>

[MIT 许可证](./LICENSE)

## Star History

<a href="https://www.star-history.com/?repos=kaima2022%2FHealth-reminder&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=kaima2022/Health-reminder&type=date&theme=dark&legend=top-left">
    <img src="https://api.star-history.com/chart?repos=kaima2022/Health-reminder&type=date&legend=top-left" alt="Health Reminder 的 GitHub Star 数量随时间的变化">
  </picture>
</a>
