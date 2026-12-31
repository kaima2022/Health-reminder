<p align="center">
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest">
    <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/src-tauri/icons/128x128@2x.png" width="88" alt="Health Reminder app icon">
  </a>
</p>

<h1 align="center">Health Reminder</h1>

<p align="center">Take regular breaks and set your own reminders</p>

<p align="center">
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest"><strong>Download</strong></a> ·
  <a href="./README.md">简体中文</a>
</p>

<p align="center">
  <a href="#installation"><img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-334155?style=flat" alt="Windows, macOS and Linux"></a>
  <a href="https://github.com/kaima2022/Health-reminder/releases/latest"><img src="https://img.shields.io/badge/Version-1.11.4-1677de?style=flat" alt="Version 1.11.4"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-087f72?style=flat" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#demo">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/screenshots/hero-en-dark.webp">
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/screenshots/hero-en-light.webp" width="100%" alt="Built-in reminders and a custom task alongside a full-screen countdown for an eye break.">
    </picture>
  </a>
</p>

## Why Do You Need It?

### 1. It Actually Makes You Rest

- When it’s time for a break, a full-screen countdown appears on every monitor, even when the app is in the tray.
- Choose how long each break lasts and pause with one click. Force Rest Mode disables pause and emergency unlock during breaks.

### 2. Thoughtful Without Being Intrusive

- Get a heads-up so you can save your work. Need a few more minutes? Snooze the reminder.
- When you step away, the app can reset and pause interval timers so you don’t get a break reminder as soon as you return.

### 3. Simple and Easy to Use

- Start with reminders to stand up, drink water, and rest your eyes. Add custom tasks that repeat at intervals or at set times each day.
- Check the countdown, pause a task, or resume it from the floating window without switching apps.

<details id="features">
<summary><strong>Full feature list</strong></summary>

### Tasks and scheduling

- **Built-in reminders** prompt you to stand up every 45 minutes, drink water every 60 minutes and rest your eyes every 20 minutes by default.
- **Custom tasks** can be added, renamed and deleted. Enable, disable or reschedule any built-in or custom task independently.
- **Interval and daily schedules** let you choose a repeat interval in minutes or one or more local times each day. Separate multiple times with commas, as in `10:30, 15:30`.
- **Task order** stays in sync with the tray menu. Drag a task or use ↑ / ↓ to move it without resetting the timer.

### Timers, statistics and reminder rules

- **Independent timers** let you pause, resume or reset one task or all reminders. A reset preserves paused states and scheduled daily times.
- **The dashboard** shows the next countdown, each task’s progress and time remaining, plus breaks taken, drinks taken and work minutes.
- **Idle detection** can reset and pause interval timers while you’re away and start a fresh interval when you return. The default threshold is 5 minutes. On Linux, idle detection requires X11.
- **Windows screen locking** pauses timers until you unlock the computer. Tasks you paused manually stay paused.
- **Merge Tasks** combines nearby reminders into one break. The default threshold is 60 seconds. Paused and snoozed tasks are excluded. Daily reminders included early won’t repeat at the original time.
- **Merged break duration** defaults to the first reminder’s duration. You can choose the longest break instead. The first reminder always sets the snooze duration.

### Notifications and full-screen breaks

- **System notifications** can give advance warning. Set the lead time in seconds per task, or use 0 to turn it off. Preview or mute the sound, choose a local audio file or restore the default.
- **Multi-monitor breaks** show the same countdown on every screen and pause other interval timers. Each task has its own break duration.
- **Break screen appearance** includes a custom background image and independent fade-in and fade-out times from 0 to 5 seconds. Set either to 0 to disable it.
- **Automatic unlock** ends the break when the countdown reaches zero. For manual confirmation, click the button or press Enter or Space. If the screen stops responding, the app tries to exit full screen and restore the timers.
- **Snooze duration** is set in minutes for each task. You can snooze once by default. Set the maximum number of snoozes to 0 to disable snoozing.
- **Pause and emergency unlock** let you leave a break early. Hold the unlock button for 3 seconds or choose “Pause All Reminders.” Interrupted breaks don’t count as completed.
- **Force Rest Mode** disables pause and emergency unlock during breaks. The configured snooze limit still applies.
- **Windows media controls** leave playback alone by default. You can pause only sessions Windows identifies as video or pause all playing media.

### Floating window and custom countdowns

- **The always-on-top timer** follows the next reminder or a task you select. Switch, pause, resume or reset tasks, open the main window or hide the timer.
- **Custom countdowns** let you name a one-time event and set its date and time. The floating window sends a system notification and plays the reminder sound when time is up.
- **Size and colors** are adjustable. Drag or resize the window, change its width, font size and opacity, or choose a preset, a transparent theme or custom background and text colors.
- **Auto-hide at Edge** collapses the window when the pointer moves away and reveals it on hover, including at the boundary between two monitors.

### Keyboard shortcuts and background operation

- **Global shortcuts** are available on Windows, macOS and Linux X11 and are off by default. Assign separate shortcuts to show or hide the main window and the floating timer. The app checks for conflicts and briefly displays feedback after each action.
- **Timer shortcuts** can control all reminders or an individual task. Tap to pause or resume, or hold for 3 seconds to reset the corresponding timers.
- **Break shortcuts** for snooze and emergency unlock work only on the break screen. Unlock requires a 3-second hold. Force Rest Mode and snooze limits still apply.
- **The system tray** keeps reminders accessible after you close the main window. Check remaining times and shortcuts, toggle windows, pause or resume all reminders, reset one or all tasks, restart the app or quit.
- **Start on Boot** launches the app at sign-in. Enable Silent Auto Start to go straight to the tray.
- **The macOS menu bar** lets you reopen the main window even if you hide the Dock icon. The icon reappears temporarily during full-screen breaks.

### Interface, settings and updates

- **Languages and themes** include Simplified Chinese, English, light mode and dark mode. Collapse advanced settings to keep the basics in view. Preferences are saved locally.
- **JSON import and export** let you transfer tasks, their order, shortcuts and preferences. You can also import older `settings.json` files. The app validates the file and asks before replacing your settings.
- **Device-specific settings** for startup, the Dock icon, the update proxy, sound files and background images stay on each computer. Statistics and live timer progress are excluded from backups.
- **Update checks** run at startup or on demand. When a compatible package is available, the app can download it, install it and restart. Windows also supports installation and updates via Scoop.
- **The update proxy** supports HTTP, HTTPS and SOCKS5 for checks and downloads, with a built-in connection test.

</details>

## Demo

<p align="center">
  <a href="./docs/media/demo-en.mp4?raw=true">
    <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@v1.10.0/docs/media/demo-en.webp" width="800" alt="Play the 30-second demo of scheduling, the floating timer and full-screen reminders">
  </a>
</p>

## Screenshots

<table align="center">
  <tr>
    <th align="center">Overview</th>
    <th align="center">Schedule</th>
    <th align="center">Floating timer</th>
  </tr>
  <tr>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@336e561c195bf6e0d9ec3fa0f9e5b78e86353e17/docs/screenshots/dashboard-en.png" width="216" alt="Today’s breaks and drinks, with 12 minutes and 34 seconds until the next eye break"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@336e561c195bf6e0d9ec3fa0f9e5b78e86353e17/docs/screenshots/daily-en.png" width="174" alt="Stand up every 45 minutes and drink water at 10:30 and 15:30"></td>
    <td align="center">
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/timer-menu-en.png" width="182" alt="Floating timer menu with individual countdowns"><br>
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@3308ed844ea1e395e652d33c5b95959a823dc94b/docs/screenshots/timer-next-en.png" width="182" alt="Floating countdown to the next eye break"><br>
      <img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@3308ed844ea1e395e652d33c5b95959a823dc94b/docs/screenshots/timer-custom-en.png" width="182" alt="Custom countdown to lunch">
    </td>
  </tr>
  <tr>
    <th align="center">Basic settings</th>
    <th align="center">Advanced settings</th>
    <th align="center">Hotkeys</th>
  </tr>
  <tr>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/settings-basic-en.webp" width="208" alt="Basic settings for breaks, media playback, theme and shortcuts"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/settings-advanced-en.webp" width="206" alt="Advanced options for automatic unlock, idle detection, merged reminders and snooze limits"></td>
    <td align="center"><img src="https://cdn.jsdelivr.net/gh/kaima2022/Health-reminder@623c1ad798a238f3b0b7fe534a0a8d2b2a835606/docs/screenshots/shortcuts-en.webp" width="198" alt="Keyboard shortcuts for all reminders, individual tasks and break controls"></td>
  </tr>
</table>

## Installation

Open **Assets** on the [latest release](https://github.com/kaima2022/Health-reminder/releases/latest) and choose the file with the matching suffix.

| System | File to download |
| --- | --- |
| Windows x64 | `_x64-setup.exe` |
| macOS | `_aarch64.dmg` for Apple silicon or `_x64.dmg` for Intel |
| Linux x86-64 | `_amd64.deb` for Debian or Ubuntu, or `_amd64.AppImage` (make it executable before running) |

**First launch on macOS**　If v1.11.1 was reported as damaged, download the new DMG and drag the app into Applications again. This release is ad hoc signed and has not been notarized by Apple. See [Apple’s guidance](https://support.apple.com/en-us/102445) if macOS displays a security alert.

<details>
<summary>Install or update with Scoop on Windows</summary>

Add the bucket once, then install the app.

```powershell
scoop bucket add health-reminder https://github.com/kaima2022/Health-reminder
scoop install health-reminder
```

To update, run `scoop update health-reminder`.

</details>

## Docs and support

[User guide](./docs/guide-en.md) · [Report an issue](https://github.com/kaima2022/Health-reminder/issues) · [Contribute](./CONTRIBUTING.md) · [Releases](https://github.com/kaima2022/Health-reminder/releases)

<details>
<summary>Run and build from source</summary>

Health Reminder runs its timers in Rust with Tauri 2 and uses Vite, vanilla JavaScript, and CSS for the interface. Install Node.js, Rust, and the [Tauri prerequisites for your platform](https://v2.tauri.app/start/prerequisites/), then run these commands from the repository root.

```bash
npm ci
npm run tauri dev
```

Use `npm run tauri build -- --no-bundle` to build the executable locally. Run `npm run tauri build` to package the app. Updater bundles require a signing key.

</details>

<details open>
<summary>Version history</summary>

### v1.11.4 (2026-12-31)

- Fixed white edges, scrollbars and incomplete screen coverage during breaks on macOS. After a break, the main window regains its original size, position and title bar controls. A hidden window stays hidden. ([#41](https://github.com/kaima2022/Health-reminder/issues/41), [#42](https://github.com/kaima2022/Health-reminder/pull/42))
- Fixed the missing platform error when checking for updates on Apple silicon and Intel Macs. Each architecture now has a signed update package. For manual installation, choose the DMG. ([#39](https://github.com/kaima2022/Health-reminder/issues/39), [#40](https://github.com/kaima2022/Health-reminder/pull/40))

Thanks to [@Lucentio-Huang](https://github.com/Lucentio-Huang) for reporting both issues and contributing the fixes.

### v1.11.3 (2026-12-31)

- On macOS, enable **Hide Dock Icon** to keep Health Reminder in the menu bar. The Dock icon returns during full-screen breaks and hides again afterward. This setting is off by default. Thanks to [@Lucentio-Huang](https://github.com/Lucentio-Huang) for [#37](https://github.com/kaima2022/Health-reminder/issues/37) and [#38](https://github.com/kaima2022/Health-reminder/pull/38).

### v1.11.2 (2026-12-30)

- Fixed incomplete macOS app bundle signatures ([#35](https://github.com/kaima2022/Health-reminder/issues/35)). Both Apple silicon and Intel disk images now undergo signature and resource checks before upload. Thanks to [@Lucentio-Huang](https://github.com/Lucentio-Huang) for [#36](https://github.com/kaima2022/Health-reminder/pull/36).

### v1.11.1 (2026-12-28)

- Under **Advanced Settings → Merge Tasks**, choose a **Merged break duration** ([#34](https://github.com/kaima2022/Health-reminder/issues/34)). The first reminder still sets the duration by default. You can now use the longest break among merged tasks.
- For example, if a 20-second eye break triggers first and a 120-second stand-up break joins it, the longest option gives you one 120-second break. Merge eligibility and snooze rules stay the same.

### v1.11.0 (2026-12-28)

- Import and export tasks, shortcuts and preferences under **System Settings → Transfer settings**. Login startup, update proxy, sound files and background images stay local.
- Shortcuts now show a two-second confirmation. Toggle the main window or floating timer, or hold a pause shortcut for three seconds to reset the corresponding timers.
- Drag tasks to reorder them. The tray menu follows that order and shows enabled tasks, remaining time and assigned shortcuts.
- Set separate fade-in and fade-out times for the break screen. Set either to zero to turn it off. Thanks for the suggestions in [#33](https://github.com/kaima2022/Health-reminder/issues/33).

### v1.10.0 (2026-12-27)

- Added optional global shortcuts ([#32](https://github.com/kaima2022/Health-reminder/issues/32)). Open **System Settings → Keyboard shortcuts** to assign a pause and resume shortcut to all reminders or to individual tasks. Shortcuts are off by default.
- **Pause all reminders** leaves full screen without counting the break as completed. You can also assign shortcuts to snooze or hold for three seconds to unlock. Force Rest Mode blocks early unlock and pause.

### v1.9.5 (2026-12-21)

- Fixed extended countdowns after resetting a paused timer or locking the computer during a manual pause.
- Paused and snoozed tasks are excluded from merged breaks. Daily reminders included early in a break no longer repeat at their scheduled time.
- Changing preferences in the main window now preserves the floating timer’s size, text scale, and selected task.
- Fixed English countdown units across displays. After three failed attempts to open a secondary window, the app retries on the first break after a five-minute cooldown.

### v1.9.4 (2026-12-21)

- After the floating timer reappears at the screen edge, it now tracks window movement and saves changes to its width and text size.

### v1.9.3 (2026-12-21)
- **Multi-monitor lock-screen stability** ([#31](https://github.com/kaima2022/Health-reminder/issues/31)): Reworked secondary-display WebView2 creation and cleanup to reduce the risk of leftover windows, stopped reminders, and application freezes after repeated lock cycles, and synchronized countdowns across displays.
- **Lock-screen recovery**: Added heartbeat monitoring to attempt automatic unlock and resume task timers when the frontend stops responding, with logging for secondary-window failures.
- **Dependency update**: Upgraded to Tauri 2.10 and aligned the Rust and frontend dependencies.

### v1.9.2 (2026-10-17)
- **Update proxy** ([#30](https://github.com/kaima2022/Health-reminder/issues/30)): Added a persistent custom proxy setting for update checks and downloads, supporting HTTP, HTTPS, and SOCKS5, plus a proxy connectivity test.

### v1.9.1 (2026-10-07)
- **Lock-screen reset timing fix** ([#28](https://github.com/kaima2022/Health-reminder/issues/28)): Resetting a task during the lock screen no longer causes the next countdown to add the break duration after unlock.
- **Silent auto-start fix** ([#29](https://github.com/kaima2022/Health-reminder/issues/29)): Notification permission requests are deferred during silent startup and the main UI renders immediately, avoiding a blank window when Windows opens the permission flow while the app is hidden.
- **Tray restart action**: Added a Restart application item so the app can be quickly recovered from the tray.

### v1.9.0 (2026-08-28)
- **Lock-screen reminder behavior** ([#27](https://github.com/kaima2022/Health-reminder/issues/27)): Due reminders now always open the full lock screen whether Force Rest Mode is enabled or not. Force Rest Mode now only hides the hold-to-unlock control and no longer changes the reminder surface.
- **Lock-screen media policy** ([#27](https://github.com/kaima2022/Health-reminder/issues/27)): Added Do Not Pause, Pause Detected Video Only, and Pause All Media options. Media is unchanged by default; video-only mode pauses sessions explicitly reported as video by Windows while music and unknown media continue playing.

### v1.8.7 (2026-08-27)
- **Linux lock-screen stability fix** ([#26](https://github.com/kaima2022/Health-reminder/issues/26)): Lock watchdog access to windows and monitors now runs on Tauri's main thread, preventing GTK/GDK memory corruption and crashes caused by background-thread calls.
- **More robust lock-window recovery**: Monitor reconciliation releases the lock-screen state before scanning and writes back only for the current lock generation, reducing contention and deadlock risk when displays change.

### v1.8.6 (2026-08-20)
- **Lock-screen media pause fix** ([#25](https://github.com/kaima2022/Health-reminder/issues/25)): On Windows, the app now pauses playing browser media sessions before the lock screen starts and only sends pause commands to local player windows that are confirmed to be producing audio, preventing already-paused players from being toggled back into playback.
- **Lock-screen startup robustness**: Media pause coordination has a short timeout so a slow system media API or player response cannot delay the lock screen.

### v1.8.5 (2026-08-13)
- **Emergency unlock reliability** ([#24](https://github.com/kaima2022/Health-reminder/issues/24)): The 3-second emergency unlock now uses pointer capture and a fixed deadline timer, reducing cases where focus changes or dropped pointer events make the long press fail.
- **Mirrored-display lock-screen fix** ([#24](https://github.com/kaima2022/Health-reminder/issues/24)): Multi-monitor lock windows are now deduplicated by monitor geometry so duplicated/mirrored displays no longer create overlapping slave lock windows for the same desktop area.

### v1.8.4 (2026-08-13)
- **Lock-screen exit reliability** ([#21](https://github.com/kaima2022/Health-reminder/issues/21)): Tightened the ordering between task reset and backend lock-screen release so the app no longer bounces between the lock screen and main UI around zero-countdown boundaries.
- **Media playback coordination** ([#22](https://github.com/kaima2022/Health-reminder/issues/22)): On Windows, active media sessions are paused before the break lock screen starts, reducing cases where video or music keeps playing during a rest.
- **Robustness maintenance**: Notification dismissal now guards against repeated clicks, batched task resets refresh countdowns once, and the Rust backend is clean under strict clippy checks.

### v1.8.3 (2026-08-12)
- **Security maintenance** ([CVE-2026-31812](https://github.com/advisories/GHSA-6xvm-j4wr-6v98)): Updated `quinn-proto` from `0.11.13` to `0.11.14` to fix a remote denial-of-service risk in QUIC transport parameter parsing.
- **Release handling**: External automated scan PR [#20](https://github.com/kaima2022/Health-reminder/pull/20) was not merged; the maintainer reapplied the equivalent fix on `main` and validated it locally.

### v1.8.2 (2026-08-11)
- **Lock-screen trigger reliability** ([#19](https://github.com/kaima2022/Health-reminder/issues/19)): Fixed missed lock screens around very short rest durations and zero-countdown timing boundaries by letting the frontend confirm and acknowledge pending backend triggers.
- **Lock-screen input guard** ([#19](https://github.com/kaima2022/Health-reminder/issues/19)): During the lock-screen countdown, keyboard input, mouse wheel events, and clicks outside lock controls are intercepted to reduce accidental background-window actions.

### v1.8.1 (2026-07-03)
- **Floating appearance hotfix**: Removed the outer floating-window shadow and softened the resize hint so transparent/light themes look cleaner.
- **Tighter edge auto-hide trigger**: Reduced the docking detection range so the floating window hides only when it is actually close to the edge.

### v1.8.0 (2026-07-03)
- **Floating edge auto-hide** ([#18](https://github.com/kaima2022/Health-reminder/issues/18)): Added edge auto-hide and hover-to-reveal behavior, with separate handling for outer screen edges and the seam between two monitors to avoid cross-screen jumping.
- **Floating interaction stability** ([#18](https://github.com/kaima2022/Health-reminder/issues/18)): Collapsed handles no longer enter drag/resize accidentally, and hidden strips pin back to their original edge if moved.
- **Floating appearance settings**: Added narrower width, font size, opacity, background color, and text color controls while keeping the settings panel compact.

### v1.7.5 (2026-06-13)
- **v1.7 stability maintenance**: Unified freeze handling for global pause, per-task pause, system lock, app lock screen, and idle state so floating-window countdowns stay stable while paused.
- **Update and release experience fixes** ([#13](https://github.com/kaima2022/Health-reminder/issues/13), [#14](https://github.com/kaima2022/Health-reminder/issues/14)): Fixed snooze countdown rounding, dark-mode dropdowns, reminder copy after language switches, notification fallback, the floating-window main-window button, version display, concurrent release builds, and unreadable update-check error toasts.

### v1.7.0 (2026-06-07)
- **Floating countdown window** ([#12](https://github.com/kaima2022/Health-reminder/issues/12), [#16](https://github.com/kaima2022/Health-reminder/issues/16)): Added a compact always-on-top pill window for the next health reminder or a custom target countdown, with blue, green, teal, and dark themes.
- **Floating task control** ([#16](https://github.com/kaima2022/Health-reminder/issues/16)): The chevron opens a task picker, pause/resume applies only to the currently displayed task, and the default mode still surfaces the nearest active reminder.
- **Daily reminders** ([#15](https://github.com/kaima2022/Health-reminder/issues/15)): Custom tasks now support both `interval` and `daily` schedules, with multiple daily `HH:mm` trigger times.

### v1.6.2 (Maintenance)
- **Custom notification sound** ([PR #10](https://github.com/kaima2022/Health-reminder/pull/10)): Select a local audio file while keeping the system sound fallback.
- **Silent auto start** ([#9](https://github.com/kaima2022/Health-reminder/issues/9)): Boot startup can hide directly to the tray.
- **Notification diagnostics** ([#13](https://github.com/kaima2022/Health-reminder/issues/13)): System notification failures now fall back to in-app reminders instead of failing silently.
- **Release links** ([#14](https://github.com/kaima2022/Health-reminder/issues/14)): Updater, Scoop manifest, and docs now consistently use `kaima2022/Health-reminder`.

### v1.6.1 (2026-02-04)
- **Dark theme palette**: Improved dark theme colors and contrast for better night use.
- **Logo white border removed**: Cleaned up icon edges (including iOS AppIcon).
- **Idle banner shows time**: Idle banner now displays idle duration.

### v1.6.0 (2026-01-31)
- **Custom Lock Screen Background**: Added lock screen background customization feature. Select a local image as your lock screen background in settings.
- **Multi-screen Background Sync**: Secondary screen lock screens now display the custom background image, consistent with the main screen.
- **Linux Multi-monitor Lock Enhancement**: Optimized Linux multi-monitor lock mechanism with 200ms watchdog detection frequency, improved X11/Wayland compatibility.
- **Fix**: Fixed Tauri v2 dialog plugin return value causing image path to not save correctly.

### v1.5.9 (2026-01-27)
- **Idle Reset Notification Banner**: Added a beautiful purple notification banner that appears when idle is detected and tasks are reset. Click "Got It" to dismiss.
- **UI Optimization**: Moved "Idle Detection Threshold" setting below the "Reset & Pause Tasks When Idle" toggle. The threshold setting is now hidden when the toggle is off, resulting in a cleaner interface.
- **Wording Improvement**: Renamed "Reset Tasks When Idle" to "Reset & Pause Tasks When Idle" for more accurate description of the feature behavior.

### v1.5.8 (2026-01-20)
- **Timer Fix**: Fixed an issue where other disabled tasks' remaining time would abnormally increase after snoozing a task (affected timer_resume, timer_set_system_locked, and timer_set_lock_screen_active time compensation logic).
- **Scoop Installation Fix**: Fixed incorrect URL and hash placement in Scoop bucket file that prevented installation.
- **CI/CD Fix**: Fixed GitHub Action bucket update script not correctly updating architecture.64bit.url and hash.

### v1.5.7 (2026-01-16)
- **Merge Tasks Feature**: Added "Merge Tasks" functionality. When multiple tasks are about to trigger close together (configurable threshold), the system proactively merges them into a single break session. This prevents constant interruptions and solves the annoyance of "just sat down and another alarm rings".
- **Lock Screen Optimization**: The lock screen now displays the names of all merged tasks, so you know exactly what the current break covers.
- **Logic Fixes**: Fixed issues where snooze and unlock actions during merged tasks did not correctly clear all related pending tasks.

### v1.5.6 (2026-01-13)
- **Bug Fixes**: Fixed an issue where the lock screen might malfunction when the interface is minimized.

### v1.5.5 (2026-01-13)
- **macOS Fix**: Fixed an issue where clicking the Dock icon would not restore the main window.

### v1.5.4 (2026-01-10)
- **Internationalization (i18n)**: Added Chinese/English language switching, quick toggle in the top-right corner
- **Multi-language Tray Menu**: Tray right-click menu supports real-time language switching
- **Multi-screen Lock Screen Language Sync**: Fixed issue where secondary screen lock screen displayed different language than main screen
- **English README**: Added [README.en.md](./README.en.md) English documentation

### v1.5.3 (2026-01-09)
- **Lock Screen Keep-alive & Fix**: Fixed issue where forced lock screen window could be minimized or lose focus on Windows 10 (Watchdog mechanism).
- **Snooze Feature**: Added "Snooze" function with customizable snooze duration (default 5 minutes), correctly displaying snooze countdown.
- **Auto Exit Lock Screen**: Added "Auto unlock when countdown ends" option, no manual confirmation needed to exit lock screen.
- **Strict Mode**: **Added strict mode - in strict mode, you must rest properly, no exit allowed. Take care of your body!**
- **Strict Mode Enhancement**: Added "Allow snooze in strict mode" option; snooze button hidden by default in strict mode, supports setting maximum snooze count.
- **Pre-notification**: Added pre-notification before task triggers (default 5 seconds before), configurable per task.
- **UI/UX Upgrades**:
    - **Advanced Settings Collapse**: Less frequently used system settings are now in a collapsible "Advanced Settings" panel for a cleaner interface.
    - **Card Settings Optimization**: Restructured task card footer settings bar with Grid layout, collapsed by default, expandable with one click.
    - **Right-click Menu Enhancement**: Tray right-click menu now includes "Reset Single Task" submenu.
- **Performance Optimization**: Reduced memory usage during long-term operation.

### v1.5.2 (2026-01-04)
- **Cross-platform Idle Detection**: Added system idle detection supporting Windows, macOS, and Linux.
- **Auto Reset on Idle**: Automatically resets enabled task countdowns when user is inactive beyond threshold.
- **Configurable Idle Threshold**: Supports customizing idle detection threshold (1-60 minutes) in settings.
- **Per-task Control**: Each task can independently enable/disable idle reset functionality.
- **UI Optimization**: Unified task card footer area styling for better visual consistency.

### v1.5.1 (2025-12-27)
- **Backend Timer Refactor**: Moved timing logic from frontend JavaScript to Rust backend, solving timer throttling issues caused by macOS App Nap and window minimization.
- **Cross-platform Precise Timing**: Uses system-level thread timer, unaffected by WebView throttling, consistent behavior across Windows/macOS/Linux.
- **Guaranteed On-time Reminders**: Reminders trigger on time even when app is in background or minimized.

### v1.5.0 (2025-12-26)
- **Auto Update System**: Automatic new version detection on startup, manual check in settings, version status display, one-click update installation.
- **Secure Signature Verification**: Uses asymmetric encryption signature mechanism, GitHub Actions auto-builds, signs and generates update files.
- **Improved User Experience**: Toast messages replace popups, auto-dismiss after 3 seconds, smooth non-interrupting operation.



### v1.4.9 (2025-12-25)
- **Timer Stops on Lock**: Pauses all task timers during lock screen to prevent missing reminders while resting.
- **Tray Pause Function**: Right-click menu adds "Pause/Resume" option for quick timer control.

### v1.4.8 (2025-12-24)
- **Multi-monitor Lock Screen**: Lock screen covers all monitors, preventing work on secondary screens.
- **Manual Confirmation**: Manual click required to confirm rest completion after lock screen countdown ends.
- **Auto Minimize**: Software automatically minimizes to tray after lock screen ends.
- **Scoop Installation Support**: Windows users can install and update via Scoop package manager.

### v1.4.7 (2025-12-23)
- **Forced Rest Lock Screen**: Added lock screen feature, fullscreen lock when reminder triggers, ensuring real rest.
- **Configurable Lock Duration**: Supports 10s / 20s / 30s lock screen duration options.
- **Emergency Unlock**: Long press 3 seconds for emergency unlock, preventing delays for urgent tasks.
- **Auto Popup**: Window automatically pops up during lock screen, even when minimized to tray.

### v1.4.6 (2025-12-22)
- **Dual Icon Fix**: Fixed issue showing two icons.
- **Tray Hover Tooltip**: Mouse hover shows remaining time for all tasks.
- **Right-click Menu Enhancement**: Right-click menu adds "Reset All Task Times" function.
- **Version Display Fix**: Fixed software version display issue.

### v1.4.4 (2025-12-21)
- **Package Optimization**: Fixed Linux Debian package naming convention issues, bundled complete runtime dependency declarations.
- **Logic Fix**: Implemented non-blocking timing, next round starts immediately after reminder triggers without waiting for user click.
- **Feature Implementation**: Fully completed "System Settings" module including real auto-start control and sound test functionality.
- **CI/CD Enhancement**: Optimized GitHub Actions scripts, supports macOS Apple Silicon native builds.

### v1.3.0 (2025-12-21)
- **UI Rewrite**: Fully adopted Apple design language, restructured dashboard and task cards.
- **Notification System**: Fixed Tauri 2.0 system notification failure, integrated native Rust notification plugin.
- **Input Optimization**: Refactored rendering engine for partial refresh, solved focus loss issue when modifying minutes.

### v1.0.0 (2025-12-20)
- Initial release with basic sitting, drinking water, and eye rest countdown features.

</details>

[MIT license](./LICENSE)

## Star History

<a href="https://www.star-history.com/?repos=kaima2022%2FHealth-reminder&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=kaima2022/Health-reminder&type=date&theme=dark&legend=top-left">
    <img src="https://api.star-history.com/chart?repos=kaima2022/Health-reminder&type=date&legend=top-left" alt="Health Reminder’s GitHub stars over time">
  </picture>
</a>
