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

## When a reminder is due

Reminders fill all your screens. The countdown ends automatically by default. To confirm when you are ready, turn off **Auto Unlock After Countdown** in **System Settings → Advanced Settings**.

Enable **Merge Tasks** to group nearby reminders. With a 60-second threshold, a water reminder due 30 seconds after a stand-up reminder joins the same break.

<p align="center">
  <img src="./screenshots/preferences-en.png" width="370" alt="Advanced settings for automatic unlock, idle detection and merging tasks">
</p>

[Download the lake background](./media/lake.jpg?raw=true) and choose the saved image under **Custom Lock Screen Background**.

## Control reminders from the keyboard

Go to **System Settings → Keyboard shortcuts → Set up** and check **Enable shortcuts**. Select a key field, press your combination and choose **Save**. Shortcuts are off by default. Switching them off keeps your assignments.

- **All reminders** use one shortcut to pause and resume, for example `Ctrl + Alt + P`. It works in other apps. During a normal break, press it once to leave full screen and pause all reminders.
- **Individual tasks**, including custom tasks, can each have their own pause and resume shortcut. Disabling a task releases its shortcut until you enable it again.
- **Snooze and emergency unlock** work only on the break screen. Snooze respects the configured duration and limit. Hold the unlock shortcut for three seconds. When manual confirmation is on, press Enter or Space to confirm a finished break.

Global shortcuts work on Windows, macOS and Linux with X11. Avoid combinations you use for editing. If a shortcut is already in use, choose another and save again.

## Common questions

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
