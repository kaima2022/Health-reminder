# Health Reminder user guide

[Back to the homepage](../README.en.md) · [简体中文](./guide-zh.md) · [Download latest](https://github.com/kaima2022/Health-reminder/releases/latest)

## Schedule a task once or several times a day

For example, set a reminder to write a recap every day at 17:30.

1. Click **Add Custom Reminder** at the bottom of the task list. Click **New Reminder** and rename it **Write a daily recap**.
2. Click the gear beside the task, enter `17:30` in **Times**, and click outside the field to save. Entering a valid time switches the schedule to **Daily**.
3. For multiple reminders per day, separate the times with commas, such as `10:30, 15:30`.

<p align="center">
  <img src="./screenshots/schedule-en.png" width="370" alt="Write a daily recap scheduled for 17:30 each day">
</p>

## Repeat at an interval

Select **Interval** in the task settings and enter the number of minutes on the task card. The defaults are 45 minutes for standing up, 60 for water, and 20 for an eye break. Custom tasks can also repeat at intervals. You can pause, resume, and reset each timer separately.

Click the gear to set the advance warning, snooze time, and break duration. Reminders still appear when the app is in the tray.

## Reorder tasks and transfer settings

Drag the six dots on the left of a task card, or focus the handle and press ↑ or ↓. **Reset Single Task** in the tray follows this order and shows only enabled tasks with their remaining times. Moving a task keeps its countdown intact.

Choose **System Settings → Transfer settings → Export**. Copy the JSON file to the new device, choose **Import**, check the task count and confirm. You can also import a previous `settings.json`. Export the current settings first if you want to keep a backup.

The backup includes tasks, their order, shortcuts and preferences. Statistics and active countdowns stay on the original device. Login startup, Dock icon visibility on macOS, update proxy, custom sound file and background image stay local. A shortcut conflict stops the import and leaves the existing settings in place.

## When a reminder is due

Reminders fill all your screens. The countdown ends automatically by default. To confirm when you are ready, turn off **Auto Unlock After Countdown** in **System Settings → Advanced Settings**.

Under **Advanced Settings → Break screen fades**, set the fade-in and fade-out times separately from 0 to 5 seconds. Set either time to 0 to turn that transition off.

Enable **Merge Tasks** under **System Settings → Advanced Settings** to group reminders due within the threshold. **Merged break duration** uses the first reminder by default. Choose **Longest break among merged tasks** to use the longest duration instead.

For example, a 20-second eye break starts 30 seconds before a 120-second stand-up break is due. With a 60-second threshold, the two reminders share one break. It lasts 20 seconds by default or 120 seconds with the longest option. Snoozing still uses the eye break’s snooze time.

<p align="center">
  <img src="./screenshots/preferences-en.png" width="370" alt="Advanced settings for automatic unlock, idle detection and merging tasks">
</p>

[Download the lake background](./media/lake.jpg?raw=true) and choose the saved image under **Custom Lock Screen Background**.

## Control reminders from the keyboard

Go to **System Settings → Keyboard shortcuts → Set up** and check **Enable shortcuts**. Select a key field, press your combination and choose **Save**. Shortcuts are off by default. Switching them off keeps your assignments.

- **All reminders** use one shortcut to pause and resume, for example `Ctrl + Alt + P`. It works in other apps. During a normal break, press it once to leave full screen and pause all reminders.
- **Individual tasks**, including custom tasks, can each have their own pause and resume shortcut. Disabling a task releases its shortcut until you enable it again.
- **Reset timers** by holding the pause shortcut for three seconds. The global shortcut resets all timers. A task shortcut resets just that timer. Paused timers stay paused and daily schedules keep their original times.
- **Main window and floating timer** each have their own show/hide shortcut. The tray menu lists assigned keys. A message near the bottom of the screen confirms each action for about two seconds.
- **Snooze and emergency unlock** work only on the break screen. Snooze respects the configured duration and limit. Hold the unlock shortcut for three seconds. When manual confirmation is on, press Enter or Space to confirm a finished break.

Global shortcuts work on Windows, macOS and Linux with X11. Avoid combinations you use for editing. If a shortcut is already in use, choose another and save again.

## Common questions

<details>
<summary>How do I keep only the menu bar icon on my Mac?</summary>

Turn on **System Settings → Advanced Settings → Hide Dock Icon**. The main window stays available. After closing it, click the menu bar icon to reopen it or right-click for the menu. The Dock icon returns during full-screen breaks and hides again afterward.

This option is off by default. The app remembers your choice on this Mac, including when it starts silently at login.

</details>

<details>
<summary>Can I leave a full-screen break early?</summary>

In normal mode, select **Pause all reminders** to leave full screen without counting the break as completed. When you resume, the interrupted interval reminders start a fresh cycle. Other tasks keep their remaining time. You can also hold the unlock button for three seconds or snooze the break.

**Force Rest Mode** disables the pause and emergency unlock buttons and their shortcuts during breaks. Your snooze limit still applies.

</details>

<details>
<summary>How do I check the next timer or pause just one task?</summary>

Enable **Floating Window**. Click the arrow next to the countdown, select a task, then pause, resume, or reset it. Adjust the width, font size, opacity, and colors. The window can hide at the screen edge and reappear on hover, or show a custom countdown.

<p align="center">
  <img src="./screenshots/menu-en.png" width="340" alt="Floating window menu showing the time left for eye, stand-up and water reminders">
</p>

</details>

<details>
<summary>Can I start the app in the background when I sign in?</summary>

Enable auto-start and silent startup to launch directly into the tray. Hover over the tray icon to see the time left. Use the tray menu to pause all reminders, reset one task, or reopen the main window.

</details>

<details>
<summary>What happens when I step away?</summary>

With **Reset &amp; Pause Tasks When Idle** enabled, interval timers reset and pause once you reach the configured idle threshold. Each interval starts fresh when you return.

</details>

<details>
<summary>Can I change the background, sound, or media playback?</summary>

Choose a local image and reminder sound in advanced settings. On Windows, the app leaves media playing by default. You can pause just the sessions Windows identifies as video, or pause all active media during breaks.

</details>

<details>
<summary>How do I update?</summary>

The app checks automatically. You can also check manually in settings or download the [latest release](https://github.com/kaima2022/Health-reminder/releases/latest). If needed, configure and test an HTTP, HTTPS, or SOCKS5 proxy under **Update Proxy**.

</details>
