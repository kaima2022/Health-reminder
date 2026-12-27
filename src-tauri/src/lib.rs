use chrono::{Local, NaiveDateTime, Timelike};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufReader;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{
    menu::{Menu, MenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use tauri_plugin_notification::NotificationExt;
use url::form_urlencoded;

mod shortcuts;

// ============= 跨平台空闲检测 =============

/// 获取系统空闲时间（秒）
/// Windows: 使用 GetLastInputInfo
/// macOS: 使用 CGEventSourceSecondsSinceLastEventType
/// Linux: 使用 X11 screensaver extension
fn get_idle_seconds() -> u64 {
    #[cfg(target_os = "windows")]
    {
        get_idle_seconds_windows()
    }

    #[cfg(target_os = "macos")]
    {
        get_idle_seconds_macos()
    }

    #[cfg(target_os = "linux")]
    {
        get_idle_seconds_linux()
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        0 // 不支持的平台返回 0
    }
}

#[cfg(target_os = "windows")]
fn get_idle_seconds_windows() -> u64 {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    unsafe {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };

        if GetLastInputInfo(&mut lii).as_bool() {
            let current_tick = GetTickCount();
            let idle_ms = current_tick.wrapping_sub(lii.dwTime);
            (idle_ms / 1000) as u64
        } else {
            0
        }
    }
}

#[cfg(target_os = "macos")]
fn get_idle_seconds_macos() -> u64 {
    use std::process::Command;

    // 使用 ioreg 命令获取空闲时间（更可靠的方式）
    let output = Command::new("ioreg").args(["-c", "IOHIDSystem"]).output();

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        // 查找 HIDIdleTime 字段
        for line in stdout.lines() {
            if line.contains("HIDIdleTime") {
                // 格式: "HIDIdleTime" = 1234567890
                if let Some(value) = line.split('=').nth(1) {
                    if let Ok(ns) = value.trim().parse::<u64>() {
                        return ns / 1_000_000_000; // 纳秒转秒
                    }
                }
            }
        }
    }
    0
}

#[cfg(target_os = "linux")]
fn get_idle_seconds_linux() -> u64 {
    use std::ptr;
    use x11::xlib::{XCloseDisplay, XDefaultRootWindow, XOpenDisplay};
    use x11::xss::{XScreenSaverAllocInfo, XScreenSaverQueryInfo};

    unsafe {
        let display = XOpenDisplay(ptr::null());
        if display.is_null() {
            return 0;
        }

        let info = XScreenSaverAllocInfo();
        if info.is_null() {
            XCloseDisplay(display);
            return 0;
        }

        let root = XDefaultRootWindow(display);
        let result = XScreenSaverQueryInfo(display, root, info);

        let idle_ms = if result != 0 { (*info).idle } else { 0 };

        x11::xlib::XFree(info as *mut _);
        XCloseDisplay(display);

        (idle_ms / 1000) as u64
    }
}

struct TrayState(Mutex<Option<TrayIcon>>);
struct FloatingState(Mutex<bool>);

#[derive(Clone, serde::Deserialize, serde::Serialize, Debug)]
struct FloatingRevealRect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Clone, serde::Deserialize, serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct FloatingRevealWatch {
    edge: String,
    restore: FloatingRevealRect,
    monitor: FloatingRevealRect,
    reveal_band: i32,
}

struct FloatingRevealInner {
    generation: u64,
    watch: Option<FloatingRevealWatch>,
}

struct FloatingRevealState(Arc<Mutex<FloatingRevealInner>>);

struct LockStateInner {
    generation: u64,
    session: Option<LockSession>,
    building_secondary: bool,
    secondary_failures: HashMap<MonitorGeometry, SecondaryFailures>,
}
struct LockState(Mutex<LockStateInner>);

#[derive(Default)]
struct SecondaryFailures {
    count: u8,
    retry_at: Option<Instant>,
}

impl SecondaryFailures {
    const LIMIT: u8 = 3;
    const COOLDOWN: Duration = Duration::from_secs(5 * 60);

    fn record(&mut self, now: Instant) {
        self.count = (self.count + 1).min(Self::LIMIT);
        if self.count == Self::LIMIT {
            self.retry_at = Some(now + Self::COOLDOWN);
        }
    }

    fn cooling_down(&self, now: Instant) -> bool {
        self.retry_at.is_some_and(|retry| now < retry)
    }
}

const LOCK_HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(30);

struct LockSession {
    windows: Vec<WebviewWindow>,
    task_ids: Vec<String>,
    strict_mode: bool,
    deadline: LockDeadline,
    expired: bool,
    restore_main: bool,
    restore_floating: bool,
}

struct LockDeadline {
    heartbeat: Instant,
    auto_unlock: Option<Instant>,
}

impl LockDeadline {
    fn has_expired(&self, now: Instant) -> bool {
        now >= self.heartbeat || self.auto_unlock.is_some_and(|deadline| now >= deadline)
    }
}

type MonitorGeometry = (i32, i32, u32, u32);

fn monitor_geometry(monitor: &tauri::Monitor) -> MonitorGeometry {
    (
        monitor.position().x,
        monitor.position().y,
        monitor.size().width,
        monitor.size().height,
    )
}

struct PauseMenuState(Mutex<Option<MenuItem<tauri::Wry>>>);

// 语言状态管理
struct LanguageState(Mutex<String>);

// 多语言文本
fn get_tray_text(key: &str, lang: &str) -> &'static str {
    match (key, lang) {
        ("quit", "en-US") => "Quit",
        ("quit", _) => "退出",
        ("show", "en-US") => "Show Main Window",
        ("show", _) => "显示主窗口",
        ("reset", "en-US") => "Reset All Tasks",
        ("reset", _) => "重置所有任务",
        ("pause", "en-US") => "Pause",
        ("pause", _) => "暂停",
        ("resume", "en-US") => "Resume",
        ("resume", _) => "继续",
        ("tooltip", "en-US") => "Health Reminder",
        ("tooltip", _) => "健康提醒助手",
        ("reset_submenu", "en-US") => "Reset Single Task",
        ("reset_submenu", _) => "重置单个任务",
        ("reset_prefix", "en-US") => "Reset: ",
        ("reset_prefix", _) => "重置: ",
        ("floating", "en-US") => "Toggle Floating Window",
        ("floating", _) => "显示/隐藏悬浮窗",
        ("restart", "en-US") => "Restart",
        ("restart", _) => "重启软件",
        // 默认任务标题翻译
        ("task_sit", "en-US") => "Stand Up Reminder",
        ("task_sit", _) => "久坐提醒",
        ("task_water", "en-US") => "Drink Water Reminder",
        ("task_water", _) => "喝水提醒",
        ("task_eye", "en-US") => "Eye Rest Reminder",
        ("task_eye", _) => "护眼提醒",
        _ => "",
    }
}

// 获取任务显示标题（默认任务使用翻译，自定义任务使用原标题）
fn get_task_display_title<'a>(
    task_id: &str,
    original_title: &'a str,
    lang: &str,
) -> std::borrow::Cow<'a, str> {
    match task_id {
        "sit" => std::borrow::Cow::Borrowed(get_tray_text("task_sit", lang)),
        "water" => std::borrow::Cow::Borrowed(get_tray_text("task_water", lang)),
        "eye" => std::borrow::Cow::Borrowed(get_tray_text("task_eye", lang)),
        _ => std::borrow::Cow::Borrowed(original_title),
    }
}

// ============= 后端定时器系统 =============

fn default_schedule_type() -> String {
    "interval".to_string()
}

#[derive(Clone, serde::Serialize, serde::Deserialize, Debug)]
pub struct TaskConfig {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub interval: u64, // 分钟
    pub enabled: bool,
    pub icon: String,
    #[serde(default)]
    pub auto_reset_on_idle: bool, // 空闲时自动重置
    #[serde(default = "default_schedule_type")]
    pub schedule_type: String,
    #[serde(default)]
    pub daily_times: Vec<String>,
}

#[derive(Clone, Debug)]
struct TaskTimer {
    config: TaskConfig,
    reset_time: Instant,
    triggered: bool,              // 本轮是否已触发
    disabled_at: Option<Instant>, // 禁用时的时间点，用于计算暂停时长
    snoozed: bool,                // 是否处于推迟状态
    snooze_count: u32,            // 当前已推迟次数
    last_daily_occurrence: Option<NaiveDateTime>,
    frozen_remaining: Option<u64>,
    frozen_total: Option<u64>,
    reset_during_lock: bool,
}

struct TimerState {
    tasks: HashMap<String, TaskTimer>,
    pending_triggers: Vec<TaskTriggeredPayload>,
    paused: bool,
    pause_start: Option<Instant>,
    system_locked: bool,
    lock_screen_active: bool,
    lock_screen_start: Option<Instant>, // 锁屏开始时间，用于补偿
    // 空闲检测相关
    idle_threshold_seconds: u64, // 空闲阈值（秒），默认 300 秒 = 5 分钟
    is_idle: bool,               // 当前是否处于空闲状态
    idle_start: Option<Instant>, // 进入空闲状态的时间点
    idle_start_timestamp: Option<i64>, // Unix 时间戳（毫秒）
}

impl TimerState {
    fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            pending_triggers: Vec::new(),
            paused: false,
            pause_start: None,
            system_locked: false,
            lock_screen_active: false,
            lock_screen_start: None,
            idle_threshold_seconds: 300, // 默认 5 分钟
            is_idle: false,
            idle_start: None,
            idle_start_timestamp: None,
        }
    }

    fn frozen(&self) -> bool {
        self.paused || self.system_locked || self.lock_screen_active || self.is_idle
    }

    // While paused, all interval anchors (including resets) use the same stopped clock.
    fn timer_now(&self, now: Instant) -> Instant {
        self.pause_start.unwrap_or(now)
    }

    fn update_pause_clock(&mut self, now: Instant) {
        if self.paused || self.system_locked {
            if self.pause_start.is_none() {
                self.pause_start = Some(now);
                if !self.lock_screen_active && !self.is_idle {
                    freeze_active_timers(self, now);
                }
            }
            return;
        }

        // Account for the union of manual pause and OS lock exactly once.
        let Some(start) = self.pause_start.take() else {
            return;
        };
        let duration = now.saturating_duration_since(start);
        if let Some(lock_start) = &mut self.lock_screen_start {
            *lock_start += duration;
        }
        if let Some(idle_start) = &mut self.idle_start {
            *idle_start += duration;
        }
        for timer in self.tasks.values_mut() {
            timer.reset_time += duration;
            if let Some(disabled_at) = &mut timer.disabled_at {
                *disabled_at += duration;
            } else if !self.lock_screen_active && !self.is_idle {
                clear_timer_freeze(timer);
            }
        }
    }

    fn set_paused(&mut self, paused: bool, now: Instant) {
        self.paused = paused;
        self.update_pause_clock(now);
    }

    fn set_system_locked(&mut self, locked: bool, now: Instant) {
        if self.system_locked == locked {
            return;
        }
        self.system_locked = locked;
        self.update_pause_clock(now);
        if !locked {
            let effective_now = self.timer_now(now);
            let frozen = self.frozen();
            for timer in self.tasks.values_mut() {
                if timer.config.auto_reset_on_idle && !timer.snoozed {
                    timer.reset(effective_now, frozen, self.lock_screen_active);
                }
            }
        }
    }

    fn reset_all(&mut self, now: Instant) {
        let effective_now = self.timer_now(now);
        let frozen = self.frozen();
        for timer in self.tasks.values_mut() {
            timer.reset(effective_now, frozen, self.lock_screen_active);
        }
        self.pending_triggers.clear();
    }
}

impl TaskTimer {
    fn reset(&mut self, now: Instant, frozen: bool, during_lock: bool) {
        self.reset_time = now;
        self.reset_during_lock = during_lock;
        self.triggered = false;
        self.snoozed = false;
        self.snooze_count = 0;
        if self.disabled_at.is_some() {
            self.disabled_at = Some(now);
        }
        if frozen || self.disabled_at.is_some() {
            freeze_timer_countdown(self, now);
        } else {
            clear_timer_freeze(self);
        }
    }
}

static TIMER_STATE: std::sync::OnceLock<Mutex<TimerState>> = std::sync::OnceLock::new();

fn get_timer_state() -> &'static Mutex<TimerState> {
    TIMER_STATE.get_or_init(|| Mutex::new(TimerState::new()))
}

fn enqueue_pending_trigger(state: &mut TimerState, payload: &TaskTriggeredPayload) {
    if !state
        .pending_triggers
        .iter()
        .any(|pending| pending.id == payload.id)
    {
        state.pending_triggers.push(payload.clone());
    }
}

fn clear_pending_trigger(state: &mut TimerState, task_id: &str) {
    state
        .pending_triggers
        .retain(|pending| pending.id != task_id);
}

fn is_daily_task(task: &TaskConfig) -> bool {
    task.schedule_type == "daily" && !task.daily_times.is_empty()
}

fn parse_daily_time(value: &str) -> Option<(u32, u32)> {
    let trimmed = value.trim();
    let mut parts = trimmed.split(':');
    let hour = parts.next()?.parse::<u32>().ok()?;
    let minute = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || hour > 23 || minute > 59 {
        return None;
    }
    Some((hour, minute))
}

// A daily slot can be consumed early by a merged break. Both the countdown
// and the scheduler must skip that exact occurrence, even across midnight.
fn next_daily_occurrence(timer: &TaskTimer, now: NaiveDateTime) -> Option<NaiveDateTime> {
    timer
        .config
        .daily_times
        .iter()
        .filter_map(|value| {
            let (hour, minute) = parse_daily_time(value)?;
            let mut target = now.date().and_hms_opt(hour, minute, 0)?;
            if target + chrono::Duration::minutes(1) <= now {
                target += chrono::Duration::days(1);
            }
            if timer
                .last_daily_occurrence
                .is_some_and(|last| target <= last)
            {
                target += chrono::Duration::days(1);
            }
            Some(target)
        })
        .min()
}

fn take_daily_trigger(timer: &mut TaskTimer, now: NaiveDateTime) -> bool {
    let Some(slot) = next_daily_occurrence(timer, now) else {
        return false;
    };
    if slot > now {
        return false;
    }
    timer.last_daily_occurrence = Some(slot);
    true
}

fn mark_merged_daily_tasks(state: &mut TimerState, task_ids: &[String], now: NaiveDateTime) {
    // The first task triggered this break. Only the additional tasks are taken early.
    for id in task_ids.iter().skip(1) {
        let Some(timer) = state.tasks.get_mut(id) else {
            continue;
        };
        if is_daily_task(&timer.config)
            && timer.config.enabled
            && timer.disabled_at.is_none()
            && !timer.triggered
            && !timer.snoozed
        {
            timer.last_daily_occurrence = next_daily_occurrence(timer, now);
        }
    }
}

fn daily_remaining_seconds(timer: &TaskTimer, now: NaiveDateTime) -> u64 {
    let now = now.with_nanosecond(0).unwrap();
    next_daily_occurrence(timer, now)
        .map(|slot| (slot - now).num_seconds().max(0) as u64)
        .unwrap_or_else(|| timer.config.interval.saturating_mul(60))
}

fn calculate_timer_countdown(
    timer: &TaskTimer,
    effective_now: Instant,
    live_daily: bool,
) -> (u64, u64, u64) {
    let is_daily = is_daily_task(&timer.config);
    let mut total_secs = if is_daily {
        24 * 60 * 60
    } else {
        timer.config.interval * 60
    };

    let remaining = if timer.snoozed {
        total_secs = timer
            .reset_time
            .checked_duration_since(effective_now)
            .map(|duration| duration.as_secs().max(1))
            .unwrap_or(1);
        timer
            .reset_time
            .checked_duration_since(effective_now)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
    } else if is_daily {
        if timer.triggered {
            0
        } else if live_daily {
            daily_remaining_seconds(timer, Local::now().naive_local())
        } else {
            timer
                .reset_time
                .checked_duration_since(effective_now)
                .map(|duration| duration.as_secs())
                .unwrap_or(0)
        }
    } else if timer.reset_time > effective_now {
        let wait_time = timer.reset_time.duration_since(effective_now).as_secs();
        total_secs + wait_time
    } else {
        let elapsed = effective_now
            .saturating_duration_since(timer.reset_time)
            .as_secs();
        total_secs.saturating_sub(elapsed)
    };

    let snooze_remaining = if timer.reset_time > effective_now {
        timer.reset_time.duration_since(effective_now).as_secs()
    } else {
        0
    };

    (remaining, total_secs, snooze_remaining)
}

fn freeze_timer_countdown(timer: &mut TaskTimer, now: Instant) {
    if !timer.config.enabled {
        return;
    }

    if timer.disabled_at.is_none() && !timer.snoozed && is_daily_task(&timer.config) {
        timer.reset_time =
            now + Duration::from_secs(daily_remaining_seconds(timer, Local::now().naive_local()));
    }

    let effective_now = timer.disabled_at.unwrap_or(now);
    let (remaining, total, _) = calculate_timer_countdown(timer, effective_now, false);
    timer.frozen_remaining = Some(remaining);
    timer.frozen_total = Some(total);
}

fn clear_timer_freeze(timer: &mut TaskTimer) {
    timer.frozen_remaining = None;
    timer.frozen_total = None;
}

fn freeze_active_timers(state: &mut TimerState, now: Instant) {
    for timer in state.tasks.values_mut() {
        freeze_timer_countdown(timer, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interval_timer(interval: u64, reset_time: Instant) -> TaskTimer {
        TaskTimer {
            config: TaskConfig {
                id: "sit".to_string(),
                title: "Stand Up".to_string(),
                desc: String::new(),
                interval,
                enabled: true,
                icon: "clock".to_string(),
                auto_reset_on_idle: true,
                schedule_type: "interval".to_string(),
                daily_times: Vec::new(),
            },
            reset_time,
            triggered: false,
            disabled_at: None,
            snoozed: false,
            snooze_count: 0,
            last_daily_occurrence: None,
            frozen_remaining: None,
            frozen_total: None,
            reset_during_lock: false,
        }
    }

    #[test]
    fn frozen_interval_remaining_does_not_drift() {
        let now = Instant::now();
        let mut timer = interval_timer(45, now - Duration::from_secs(60));

        freeze_timer_countdown(&mut timer, now);
        timer.disabled_at = Some(now);

        let frozen_remaining = timer.frozen_remaining.unwrap();
        let later = now + Duration::from_secs(300);
        let reported_remaining = timer
            .frozen_remaining
            .unwrap_or_else(|| calculate_timer_countdown(&timer, later, false).0);

        assert_eq!(frozen_remaining, 44 * 60);
        assert_eq!(reported_remaining, frozen_remaining);
    }

    #[test]
    fn idle_reset_freezes_full_interval() {
        let now = Instant::now();
        let mut timer = interval_timer(45, now);

        freeze_timer_countdown(&mut timer, now);

        assert_eq!(timer.frozen_remaining, Some(45 * 60));
        assert_eq!(timer.frozen_total, Some(45 * 60));
    }

    #[test]
    fn resetting_during_pause_starts_a_full_interval_on_resume() {
        let start = Instant::now();
        let resume = start + Duration::from_secs(120);
        for reset_all in [false, true] {
            let mut state = TimerState::new();
            state.tasks.insert(
                "sit".into(),
                interval_timer(20, start - Duration::from_secs(300)),
            );
            state.set_paused(true, start);
            if reset_all {
                state.reset_all(resume);
            } else {
                reset_task_timer(&mut state, "sit", start + Duration::from_secs(90));
            }
            assert_eq!(state.tasks["sit"].frozen_remaining, Some(1200));
            state.set_paused(false, resume);
            assert_eq!(state.tasks["sit"].reset_time, resume);
            assert_eq!(
                calculate_timer_countdown(&state.tasks["sit"], resume, true).0,
                1200
            );
        }
    }

    #[test]
    fn overlapping_system_lock_and_pause_only_freeze_once() {
        let start = Instant::now();
        for reset in [false, true] {
            let mut state = TimerState::new();
            let mut task = interval_timer(20, start - Duration::from_secs(300));
            task.config.auto_reset_on_idle = reset;
            state.tasks.insert("sit".into(), task);
            state.set_paused(true, start);
            state.set_system_locked(true, start + Duration::from_secs(90));
            state.set_system_locked(false, start + Duration::from_secs(120));
            let expected = if reset { 1200 } else { 900 };
            assert_eq!(state.tasks["sit"].frozen_remaining, Some(expected));
            let resume = start + Duration::from_secs(180);
            state.set_paused(false, resume);
            assert_eq!(
                calculate_timer_countdown(&state.tasks["sit"], resume, true).0,
                expected
            );
        }
    }

    #[test]
    fn resuming_before_system_unlock_keeps_the_clock_stopped() {
        let start = Instant::now();
        let mut state = TimerState::new();
        let mut task = interval_timer(20, start - Duration::from_secs(300));
        task.config.auto_reset_on_idle = false;
        state.tasks.insert("sit".into(), task);
        state.set_system_locked(true, start);
        state.set_paused(true, start + Duration::from_secs(15));
        state.set_paused(false, start + Duration::from_secs(35));
        assert_eq!(state.pause_start, Some(start));
        let unlock = start + Duration::from_secs(50);
        state.set_system_locked(false, unlock);
        assert_eq!(
            calculate_timer_countdown(&state.tasks["sit"], unlock, true).0,
            900
        );
    }

    #[test]
    fn pause_during_rest_does_not_double_count_the_overlap() {
        let start = Instant::now();
        let mut state = TimerState::new();
        state.tasks.insert(
            "eye".into(),
            interval_timer(20, start - Duration::from_secs(10)),
        );
        state.lock_screen_start = Some(start);
        state.lock_screen_active = true;
        state.set_paused(true, start + Duration::from_secs(10));
        state.set_paused(false, start + Duration::from_secs(30));
        let end = start + Duration::from_secs(60);
        resume_after_lock_screen(&mut state, end);
        assert_eq!(
            calculate_timer_countdown(&state.tasks["eye"], end, true).0,
            1190
        );
    }

    fn daily_timer(times: &[&str]) -> TaskTimer {
        let mut timer = interval_timer(60, Instant::now());
        timer.config.id = "water".into();
        timer.config.schedule_type = "daily".into();
        timer.config.daily_times = times.iter().map(|s| s.to_string()).collect();
        timer
    }

    #[test]
    fn merged_daily_reminder_skips_only_the_included_occurrence() {
        let start = chrono::NaiveDate::from_ymd_opt(2026, 12, 21)
            .unwrap()
            .and_hms_opt(10, 29, 30)
            .unwrap();
        let mut state = TimerState::new();
        state
            .tasks
            .insert("water".into(), daily_timer(&["15:30", "10:30"]));
        assert_eq!(daily_remaining_seconds(&state.tasks["water"], start), 30);
        mark_merged_daily_tasks(&mut state, &["sit".into(), "water".into()], start);
        reset_task_timer(&mut state, "water", Instant::now());
        let water = state.tasks.get_mut("water").unwrap();
        let due = start + chrono::Duration::seconds(30);
        assert_eq!(daily_remaining_seconds(water, due), 5 * 3600);
        assert!(!take_daily_trigger(water, due));
        assert!(!take_daily_trigger(
            water,
            due + chrono::Duration::seconds(31)
        ));
        let afternoon = due + chrono::Duration::hours(5);
        assert!(take_daily_trigger(water, afternoon));
        assert!(!take_daily_trigger(
            water,
            afternoon + chrono::Duration::seconds(1)
        ));
        assert!(take_daily_trigger(water, due + chrono::Duration::days(1)));
    }

    #[test]
    fn daily_merge_across_midnight_does_not_rearm_at_zero() {
        let start = chrono::NaiveDate::from_ymd_opt(2026, 12, 31)
            .unwrap()
            .and_hms_opt(23, 59, 45)
            .unwrap();
        let mut state = TimerState::new();
        state.tasks.insert("water".into(), daily_timer(&["00:00"]));
        mark_merged_daily_tasks(&mut state, &["sit".into(), "water".into()], start);
        let timer = state.tasks.get_mut("water").unwrap();
        assert_eq!(daily_remaining_seconds(timer, start), 86_415);
        let midnight = start + chrono::Duration::seconds(15);
        assert!(!take_daily_trigger(timer, midnight));
        assert!(take_daily_trigger(
            timer,
            midnight + chrono::Duration::days(1)
        ));
    }

    #[test]
    fn secondary_screen_failure_limit_allows_a_later_retry() {
        let start = Instant::now();
        let mut failures = SecondaryFailures::default();
        for _ in 0..SecondaryFailures::LIMIT {
            assert!(!failures.cooling_down(start));
            failures.record(start);
        }
        assert!(failures.cooling_down(start + Duration::from_secs(1)));
        let retry = start + SecondaryFailures::COOLDOWN;
        assert!(!failures.cooling_down(retry));
        failures.record(retry);
        assert!(failures.cooling_down(retry));
    }

    #[test]
    fn lock_exit_does_not_compensate_a_task_reset_during_lock() {
        let lock_start = Instant::now();
        let mut state = TimerState::new();
        state.tasks.insert(
            "before-lock".to_string(),
            interval_timer(20, lock_start - Duration::from_secs(5)),
        );
        let mut during_lock = interval_timer(20, lock_start + Duration::from_secs(1));
        during_lock.reset_during_lock = true;
        state.tasks.insert("during-lock".to_string(), during_lock);

        compensate_lock_screen_timers(&mut state, Duration::from_secs(60), false);

        assert_eq!(
            state.tasks["before-lock"].reset_time,
            lock_start - Duration::from_secs(5) + Duration::from_secs(60)
        );
        assert_eq!(
            state.tasks["during-lock"].reset_time,
            lock_start + Duration::from_secs(1)
        );
    }

    #[test]
    fn lock_session_expires_when_the_frontend_stops_responding() {
        let start = Instant::now();
        let deadline = LockDeadline {
            heartbeat: start + LOCK_HEARTBEAT_TIMEOUT,
            auto_unlock: None,
        };

        assert!(!deadline.has_expired(start + Duration::from_secs(29)));
        assert!(deadline.has_expired(start + LOCK_HEARTBEAT_TIMEOUT));
    }

    #[test]
    fn heartbeats_only_extend_a_manual_lock_past_the_countdown() {
        let start = Instant::now();
        let auto_unlock_deadline = start + Duration::from_secs(50);
        let mut deadline = LockDeadline {
            heartbeat: auto_unlock_deadline + Duration::from_secs(25),
            auto_unlock: Some(auto_unlock_deadline),
        };

        assert!(deadline.has_expired(auto_unlock_deadline));
        deadline.auto_unlock = None;
        assert!(!deadline.has_expired(auto_unlock_deadline));
    }

    #[test]
    fn expired_lock_resumes_other_timers_and_rearms_the_triggering_task() {
        let start = Instant::now();
        let now = start + LOCK_HEARTBEAT_TIMEOUT;
        let mut state = TimerState::new();
        state.lock_screen_start = Some(start);
        state.lock_screen_active = true;
        let mut triggered = interval_timer(20, start - Duration::from_secs(1200));
        triggered.triggered = true;
        state.tasks.insert("sit".into(), triggered);
        let eye_reset = start - Duration::from_secs(10);
        state
            .tasks
            .insert("eye".into(), interval_timer(20, eye_reset));

        recover_lock_timers(&mut state, &["sit".into()], now);

        assert!(!state.lock_screen_active);
        assert!(state.lock_screen_start.is_none());
        assert!(!state.tasks["sit"].triggered);
        assert_eq!(state.tasks["sit"].reset_time, now);
        assert_eq!(
            state.tasks["eye"].reset_time,
            eye_reset + LOCK_HEARTBEAT_TIMEOUT
        );
    }

    #[test]
    fn pause_from_lock_rearms_merged_tasks_and_preserves_other_countdowns() {
        let start = Instant::now();
        let mut state = TimerState::new();
        state.lock_screen_start = Some(start);
        state.lock_screen_active = true;
        for (id, elapsed) in [("sit", 1200), ("water", 1180), ("eye", 10)] {
            let mut timer = interval_timer(20, start - Duration::from_secs(elapsed));
            timer.triggered = id == "sit";
            state.tasks.insert(id.into(), timer);
        }
        freeze_active_timers(&mut state, start);
        let now = start + Duration::from_secs(5);
        pause_from_lock(&mut state, &["sit".into(), "water".into()], now);
        assert!(state.paused && !state.lock_screen_active);
        assert!(!state.tasks["sit"].triggered);
        assert_eq!(state.tasks["sit"].frozen_remaining, Some(1200));
        assert_eq!(state.tasks["water"].frozen_remaining, Some(1200));
        assert_eq!(state.tasks["eye"].frozen_remaining, Some(1190));
        let resume = now + Duration::from_secs(50);
        state.set_paused(false, resume);
        assert_eq!(state.tasks["sit"].reset_time, resume);
        assert_eq!(
            state.tasks["eye"].reset_time,
            resume - Duration::from_secs(10)
        );
    }

    #[test]
    fn pending_triggers_are_deduplicated_and_acknowledged_by_task() {
        let mut state = TimerState::new();
        let sit_payload = TaskTriggeredPayload {
            id: "sit".to_string(),
            title: "Stand Up".to_string(),
            desc: String::new(),
            icon: "clock".to_string(),
        };
        let eye_payload = TaskTriggeredPayload {
            id: "eye".to_string(),
            title: "Eye Rest".to_string(),
            desc: String::new(),
            icon: "eye".to_string(),
        };

        enqueue_pending_trigger(&mut state, &sit_payload);
        enqueue_pending_trigger(&mut state, &sit_payload);
        enqueue_pending_trigger(&mut state, &eye_payload);

        assert_eq!(state.pending_triggers.len(), 2);

        clear_pending_trigger(&mut state, "sit");

        assert_eq!(state.pending_triggers.len(), 1);
        assert_eq!(state.pending_triggers[0].id, "eye");
    }

    #[test]
    fn media_pause_mode_defaults_to_none() {
        assert_eq!(parse_media_pause_mode(None), MediaPauseMode::None);
        assert_eq!(
            parse_media_pause_mode(Some("unexpected")),
            MediaPauseMode::None
        );
    }

    #[test]
    fn media_pause_mode_all_requires_explicit_value() {
        assert_eq!(parse_media_pause_mode(Some("all")), MediaPauseMode::All);
    }

    #[test]
    fn media_pause_mode_video_requires_explicit_value() {
        assert_eq!(parse_media_pause_mode(Some("video")), MediaPauseMode::Video);
    }
}

#[cfg(target_os = "windows")]
static SYSTEM_LOCKED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "windows")]
fn start_session_monitor(app_handle: tauri::AppHandle) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::RemoteDesktop::{
        WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, TranslateMessage,
        CS_HREDRAW, CS_VREDRAW, MSG, WINDOW_EX_STYLE, WM_WTSSESSION_CHANGE, WNDCLASSW,
        WS_OVERLAPPED,
    };

    const WTS_SESSION_LOCK: u32 = 0x7;
    const WTS_SESSION_UNLOCK: u32 = 0x8;

    std::thread::spawn(move || unsafe {
        let class_name = w!("DeskReminderSessionMonitor");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(session_wnd_proc),
            hInstance: std::mem::zeroed(),
            lpszClassName: class_name,
            ..std::mem::zeroed()
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            PCWSTR::null(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            HWND::default(),
            None,
            None,
            None,
        )
        .unwrap_or(HWND::default());

        if !hwnd.0.is_null() {
            let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                if msg.message == WM_WTSSESSION_CHANGE {
                    let wparam = msg.wParam.0 as u32;
                    if wparam == WTS_SESSION_LOCK {
                        SYSTEM_LOCKED.store(true, Ordering::SeqCst);
                        let _ = app_handle.emit("system-locked", ());
                    } else if wparam == WTS_SESSION_UNLOCK {
                        SYSTEM_LOCKED.store(false, Ordering::SeqCst);
                        let _ = app_handle.emit("system-unlocked", ());
                    }
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn session_wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
struct LockTaskArgs {
    title: String,
    desc: String,
    duration: i32,
    ends_at: i64,
    icon: String,
    // Slave context
    strict_mode: bool,
    allow_strict_snooze: bool,
    max_snooze_count: u32,
    snooze_minutes: u32,
    current_snooze_count: u32,
    #[serde(default)]
    bg_image: String,
    #[serde(default)]
    language: String,
}

// ============= 定时器命令 =============

#[derive(Clone, serde::Serialize)]
struct CountdownInfo {
    id: String,
    remaining: u64, // 剩余秒数
    total: u64,     // 总秒数
    enabled: bool,
    task_paused: bool,
    snoozed: bool,         // 是否推迟中
    snooze_remaining: u64, // 推迟剩余时间
    snooze_count: u32,     // 当前已推迟次数
}

#[derive(Clone, serde::Serialize)]
struct TaskTriggeredPayload {
    id: String,
    title: String,
    desc: String,
    icon: String,
}

fn rebuild_tray_menu(app: &AppHandle) {
    let state = get_timer_state().lock().unwrap();
    let is_paused = state.paused;
    let mut tasks: Vec<TaskConfig> = state.tasks.values().map(|t| t.config.clone()).collect();
    tasks.sort_by(|a, b| a.id.cmp(&b.id));
    drop(state);

    // 获取当前语言
    let lang = app.state::<LanguageState>().0.lock().unwrap().clone();

    let quit = MenuItem::with_id(
        app,
        "quit",
        get_tray_text("quit", &lang),
        true,
        None::<&str>,
    )
    .unwrap();
    let restart = MenuItem::with_id(
        app,
        "restart",
        get_tray_text("restart", &lang),
        true,
        None::<&str>,
    )
    .unwrap();
    let show = MenuItem::with_id(
        app,
        "show",
        get_tray_text("show", &lang),
        true,
        None::<&str>,
    )
    .unwrap();
    let reset_all = MenuItem::with_id(
        app,
        "reset",
        get_tray_text("reset", &lang),
        true,
        None::<&str>,
    )
    .unwrap();
    let floating = MenuItem::with_id(
        app,
        "floating",
        get_tray_text("floating", &lang),
        true,
        None::<&str>,
    )
    .unwrap();
    let pause_text = if is_paused {
        get_tray_text("resume", &lang)
    } else {
        get_tray_text("pause", &lang)
    };
    let pause = MenuItem::with_id(app, "pause", pause_text, true, None::<&str>).unwrap();

    let reset_prefix = get_tray_text("reset_prefix", &lang);
    let mut reset_items = Vec::new();
    for task in tasks {
        let id = format!("reset_task_{}", task.id);
        let display_title = get_task_display_title(&task.id, &task.title, &lang);
        let title = format!("{}{}", reset_prefix, display_title);
        let item = MenuItem::with_id(app, &id, &title, true, None::<&str>).unwrap();
        reset_items.push(item);
    }

    let reset_refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = reset_items
        .iter()
        .map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>)
        .collect();
    let reset_submenu = Submenu::with_items(
        app,
        get_tray_text("reset_submenu", &lang),
        true,
        &reset_refs,
    )
    .unwrap();

    let menu = Menu::with_items(
        app,
        &[
            &show,
            &floating,
            &pause,
            &reset_all,
            &reset_submenu,
            &restart,
            &quit,
        ],
    )
    .unwrap();

    let tray_state = app.state::<TrayState>();
    let guard = tray_state.0.lock().unwrap();
    if let Some(tray) = guard.as_ref() {
        let _ = tray.set_menu(Some(menu));
    }

    let pause_state = app.state::<PauseMenuState>();
    *pause_state.0.lock().unwrap() = Some(pause);
}

#[tauri::command]
fn sync_tasks(app: tauri::AppHandle, tasks: Vec<TaskConfig>) {
    {
        let mut state = get_timer_state().lock().unwrap();
        let now = state.timer_now(Instant::now());
        let should_freeze_new_state = state.frozen();

        // 保留现有任务的计时状态，只更新配置
        let mut new_tasks: HashMap<String, TaskTimer> = HashMap::new();

        for task in tasks {
            if let Some(existing) = state.tasks.get(&task.id) {
                // 任务已存在
                let interval_changed = existing.config.interval != task.interval
                    || existing.config.schedule_type != task.schedule_type
                    || existing.config.daily_times != task.daily_times;
                let was_disabled = !existing.config.enabled;
                let is_now_enabled = task.enabled;
                let was_enabled = existing.config.enabled;
                let is_now_disabled = !task.enabled;

                if interval_changed {
                    // interval 变了，重置计时
                    let task_id = task.id.clone();
                    let mut new_timer = TaskTimer {
                        config: task,
                        reset_time: now,
                        triggered: false,
                        disabled_at: None,
                        snoozed: false,
                        snooze_count: 0,
                        last_daily_occurrence: None,
                        frozen_remaining: None,
                        frozen_total: None,
                        reset_during_lock: false,
                    };
                    if should_freeze_new_state {
                        freeze_timer_countdown(&mut new_timer, now);
                    }
                    new_tasks.insert(task_id, new_timer);
                } else if was_disabled && is_now_enabled {
                    // 从禁用变为启用，补偿禁用期间的时间
                    let mut new_reset_time = existing.reset_time;
                    if let Some(disabled_at) = existing.disabled_at {
                        let disabled_duration = now.duration_since(disabled_at);
                        new_reset_time += disabled_duration;
                    }
                    let task_id = task.id.clone();
                    let mut new_timer = TaskTimer {
                        config: task,
                        reset_time: new_reset_time,
                        triggered: existing.triggered,
                        disabled_at: None,
                        snoozed: existing.snoozed,
                        snooze_count: existing.snooze_count,
                        last_daily_occurrence: existing.last_daily_occurrence,
                        frozen_remaining: None,
                        frozen_total: None,
                        reset_during_lock: existing.reset_during_lock,
                    };
                    if should_freeze_new_state {
                        freeze_timer_countdown(&mut new_timer, now);
                    }
                    new_tasks.insert(task_id, new_timer);
                } else if was_enabled && is_now_disabled {
                    // 从启用变为禁用，记录禁用时间点
                    let task_id = task.id.clone();
                    let mut new_timer = TaskTimer {
                        config: task,
                        reset_time: existing.reset_time,
                        triggered: existing.triggered,
                        disabled_at: Some(now),
                        snoozed: existing.snoozed,
                        snooze_count: existing.snooze_count,
                        last_daily_occurrence: existing.last_daily_occurrence,
                        frozen_remaining: existing.frozen_remaining,
                        frozen_total: existing.frozen_total,
                        reset_during_lock: existing.reset_during_lock,
                    };
                    freeze_timer_countdown(&mut new_timer, now);
                    new_tasks.insert(task_id, new_timer);
                } else {
                    // 状态没变，保留
                    new_tasks.insert(
                        task.id.clone(),
                        TaskTimer {
                            config: task,
                            reset_time: existing.reset_time,
                            triggered: existing.triggered,
                            disabled_at: existing.disabled_at,
                            snoozed: existing.snoozed,
                            snooze_count: existing.snooze_count,
                            last_daily_occurrence: existing.last_daily_occurrence,
                            frozen_remaining: existing.frozen_remaining,
                            frozen_total: existing.frozen_total,
                            reset_during_lock: existing.reset_during_lock,
                        },
                    );
                }
            } else {
                // 新任务
                let task_id = task.id.clone();
                let mut new_timer = TaskTimer {
                    config: task.clone(),
                    reset_time: now,
                    triggered: false,
                    disabled_at: if task.enabled { None } else { Some(now) },
                    snoozed: false,
                    snooze_count: 0,
                    last_daily_occurrence: None,
                    frozen_remaining: None,
                    frozen_total: None,
                    reset_during_lock: false,
                };
                if should_freeze_new_state {
                    freeze_timer_countdown(&mut new_timer, now);
                }
                new_tasks.insert(task_id, new_timer);
            }
        }

        state.tasks = new_tasks;
        let active_task_ids: HashSet<String> = state
            .tasks
            .iter()
            .filter(|(_, timer)| timer.config.enabled)
            .map(|(id, _)| id.clone())
            .collect();
        state
            .pending_triggers
            .retain(|pending| active_task_ids.contains(&pending.id));
    } // drop lock

    rebuild_tray_menu(&app);
}

#[tauri::command]
fn timer_pause() {
    get_timer_state()
        .lock()
        .unwrap()
        .set_paused(true, Instant::now());
}

#[tauri::command]
fn timer_resume() {
    get_timer_state()
        .lock()
        .unwrap()
        .set_paused(false, Instant::now());
}

#[tauri::command]
fn timer_is_paused() -> bool {
    get_timer_state().lock().unwrap().paused
}

#[tauri::command]
fn timer_toggle_task_pause(task_id: String) {
    let mut state = get_timer_state().lock().unwrap();
    if state.lock_screen_active {
        return;
    }
    let now = state.timer_now(Instant::now());
    let keep_frozen = state.frozen();
    if let Some(timer) = state.tasks.get_mut(&task_id).filter(|t| t.config.enabled) {
        if let Some(disabled_at) = timer.disabled_at.take() {
            timer.reset_time += now.saturating_duration_since(disabled_at);
            if keep_frozen {
                freeze_timer_countdown(timer, now);
            } else {
                clear_timer_freeze(timer);
            }
        } else {
            freeze_timer_countdown(timer, now);
            timer.disabled_at = Some(now);
        }
    }
}

#[tauri::command]
fn timer_reset_task(task_id: String) {
    let mut state = get_timer_state().lock().unwrap();
    reset_task_timer(&mut state, &task_id, Instant::now());
}

fn reset_task_timer(state: &mut TimerState, task_id: &str, now: Instant) {
    let now = state.timer_now(now);
    let frozen = state.frozen();
    if let Some(timer) = state.tasks.get_mut(task_id) {
        timer.reset(now, frozen, state.lock_screen_active);
    }
    clear_pending_trigger(state, task_id);
}

#[tauri::command]
fn timer_reset_all() {
    get_timer_state().lock().unwrap().reset_all(Instant::now());
}

#[tauri::command]
fn timer_snooze_task(task_id: String, minutes: u64) {
    let mut state = get_timer_state().lock().unwrap();
    let now = state.timer_now(Instant::now());
    let should_freeze = state.frozen();
    if let Some(timer) = state.tasks.get_mut(&task_id) {
        let snooze_duration = Duration::from_secs(minutes * 60);
        timer.reset_time = now + snooze_duration;
        timer.reset_during_lock = false;

        timer.triggered = false;
        timer.snoozed = true;
        timer.snooze_count += 1;
        if should_freeze {
            freeze_timer_countdown(timer, now);
        } else {
            clear_timer_freeze(timer);
        }
    }
    clear_pending_trigger(&mut state, &task_id);
}

#[tauri::command]
fn get_countdowns() -> Vec<CountdownInfo> {
    let state = get_timer_state().lock().unwrap();
    let now = Instant::now();
    let frozen_now = if state.paused || state.system_locked {
        state.pause_start.unwrap_or(now)
    } else if state.lock_screen_active {
        state.lock_screen_start.unwrap_or(now)
    } else if state.is_idle {
        state.idle_start.unwrap_or(now)
    } else {
        now
    };
    let globally_frozen = state.frozen();

    state
        .tasks
        .values()
        .map(|timer| {
            // 如果任务被禁用，使用禁用时间点计算 elapsed，这样时间就"冻结"了
            let effective_now = if let Some(disabled_at) = timer.disabled_at {
                disabled_at
            } else {
                frozen_now
            };

            let timer_frozen = globally_frozen || timer.disabled_at.is_some();
            let (remaining, total_secs, snooze_remaining) = if timer_frozen {
                if let (Some(remaining), Some(total)) = (timer.frozen_remaining, timer.frozen_total)
                {
                    let snooze_remaining = if timer.snoozed {
                        remaining
                    } else {
                        timer
                            .reset_time
                            .checked_duration_since(effective_now)
                            .map(|duration| duration.as_secs())
                            .unwrap_or(0)
                    };
                    (remaining, total, snooze_remaining)
                } else {
                    calculate_timer_countdown(timer, effective_now, false)
                }
            } else {
                calculate_timer_countdown(timer, effective_now, true)
            };

            CountdownInfo {
                id: timer.config.id.clone(),
                remaining,
                total: total_secs,
                enabled: timer.config.enabled,
                task_paused: timer.config.enabled && timer.disabled_at.is_some(),
                snoozed: timer.snoozed,
                snooze_remaining,
                snooze_count: timer.snooze_count,
            }
        })
        .collect()
}

#[tauri::command]
fn peek_triggered_tasks() -> Vec<TaskTriggeredPayload> {
    let state = get_timer_state().lock().unwrap();
    state.pending_triggers.clone()
}

#[tauri::command]
fn ack_triggered_task(task_id: String) {
    let mut state = get_timer_state().lock().unwrap();
    clear_pending_trigger(&mut state, &task_id);
}

#[tauri::command]
fn timer_set_system_locked(locked: bool) {
    get_timer_state()
        .lock()
        .unwrap()
        .set_system_locked(locked, Instant::now());
}

fn compensate_lock_screen_timers(
    state: &mut TimerState,
    lock_duration: Duration,
    keep_frozen: bool,
) {
    for timer in state.tasks.values_mut() {
        if timer.snoozed {
            continue;
        }
        // A task reset while the lock screen is active already has a reset
        // time relative to the end of the rest. Compensating it here would
        // add the rest duration to its next interval a second time.
        if !timer.reset_during_lock {
            timer.reset_time += lock_duration;
            if let Some(ref mut disabled_at) = timer.disabled_at {
                *disabled_at += lock_duration;
            }
        } else if let Some(ref mut disabled_at) = timer.disabled_at {
            // A disabled task reset during the lock keeps the reset point.
            *disabled_at = timer.reset_time;
        }
        timer.reset_during_lock = false;
        if timer.disabled_at.is_none() && keep_frozen {
            freeze_timer_countdown(timer, Instant::now());
        } else if timer.disabled_at.is_none() {
            clear_timer_freeze(timer);
        }
    }
}

fn resume_after_lock_screen(state: &mut TimerState, now: Instant) {
    let now = state.timer_now(now);
    if let Some(lock_start) = state.lock_screen_start.take() {
        let keep_frozen = state.paused || state.system_locked || state.is_idle;
        compensate_lock_screen_timers(
            state,
            now.saturating_duration_since(lock_start),
            keep_frozen,
        );
    }
    state.lock_screen_active = false;
}

fn pause_from_lock(state: &mut TimerState, task_ids: &[String], now: Instant) {
    resume_after_lock_screen(state, now);
    // Start a fresh cycle for the interrupted reminders only. Hold all other
    // countdowns where they were when the break started.
    for id in task_ids {
        reset_task_timer(state, id, now);
    }
    state.set_paused(true, now);
}

fn recover_lock_timers(state: &mut TimerState, task_ids: &[String], now: Instant) {
    for task_id in task_ids {
        if state
            .tasks
            .get(task_id)
            .is_some_and(|timer| timer.triggered)
        {
            reset_task_timer(state, task_id, now);
        }
    }
    resume_after_lock_screen(state, now);
}

#[cfg(target_os = "windows")]
fn pause_playing_media_sessions_with_gsmtc(mode: MediaPauseMode) -> Result<bool, String> {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Media::MediaPlaybackType;

    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("failed to request media session manager: {e}"))?
        .get()
        .map_err(|e| format!("failed to get media session manager: {e}"))?;
    let sessions = manager
        .GetSessions()
        .map_err(|e| format!("failed to get media sessions: {e}"))?;
    let count = sessions
        .Size()
        .map_err(|e| format!("failed to count media sessions: {e}"))?;
    let mut paused_any = false;

    for index in 0..count {
        let Ok(session) = sessions.GetAt(index) else {
            continue;
        };
        let Ok(playback_info) = session.GetPlaybackInfo() else {
            continue;
        };
        if playback_info.PlaybackStatus().ok()
            != Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        {
            continue;
        }
        if mode == MediaPauseMode::Video {
            let playback_type = session
                .TryGetMediaPropertiesAsync()
                .and_then(|op| op.get())
                .and_then(|properties| properties.PlaybackType())
                .and_then(|playback_type| playback_type.Value())
                .ok();
            if playback_type != Some(MediaPlaybackType::Video) {
                continue;
            }
        }
        let pause_enabled = playback_info
            .Controls()
            .and_then(|controls| controls.IsPauseEnabled())
            .unwrap_or(true);
        if pause_enabled
            && session
                .TryPauseAsync()
                .and_then(|op| op.get())
                .unwrap_or(false)
        {
            paused_any = true;
        }
    }

    Ok(paused_any)
}

#[cfg(target_os = "windows")]
fn send_media_pause_app_command_to_window(
    hwnd: windows::Win32::Foundation::HWND,
) -> Result<bool, String> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_APPCOMMAND,
    };

    const APPCOMMAND_MEDIA_PAUSE: isize = 47;
    const APPCOMMAND_LPARAM_SHIFT: usize = 16;

    let command = LPARAM(APPCOMMAND_MEDIA_PAUSE << APPCOMMAND_LPARAM_SHIFT);
    let mut result = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_APPCOMMAND,
            WPARAM(0),
            command,
            SMTO_ABORTIFHUNG,
            200,
            Some(&mut result),
        )
    };

    if sent.0 == 0 {
        Err("failed to send media pause app command".to_string())
    } else {
        Ok(true)
    }
}

#[cfg(target_os = "windows")]
fn active_audio_process_ids() -> Result<HashSet<u32>, String> {
    use windows::core::Interface;
    use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
        IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    const RPC_E_CHANGED_MODE: i32 = 0x80010106u32 as i32;
    const ACTIVE_AUDIO_PEAK_THRESHOLD: f32 = 0.0001;

    let coinit = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let should_uninitialize = coinit.is_ok();
    if coinit.is_err() && coinit.0 != RPC_E_CHANGED_MODE {
        return Err(format!(
            "failed to initialize COM for audio sessions: {coinit:?}"
        ));
    }

    let result = unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("failed to create audio device enumerator: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("failed to get default audio endpoint: {e}"))?;
        let session_manager: IAudioSessionManager2 = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("failed to activate audio session manager: {e}"))?;
        let sessions = session_manager
            .GetSessionEnumerator()
            .map_err(|e| format!("failed to enumerate audio sessions: {e}"))?;
        let count = sessions
            .GetCount()
            .map_err(|e| format!("failed to count audio sessions: {e}"))?;
        let mut process_ids = HashSet::new();

        for index in 0..count {
            let Ok(session) = sessions.GetSession(index) else {
                continue;
            };
            if session.GetState().ok() != Some(AudioSessionStateActive) {
                continue;
            }
            let peak = session
                .cast::<IAudioMeterInformation>()
                .and_then(|meter| meter.GetPeakValue())
                .unwrap_or(0.0);
            if peak <= ACTIVE_AUDIO_PEAK_THRESHOLD {
                continue;
            }
            let Ok(session2) = session.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(process_id) = session2.GetProcessId() else {
                continue;
            };
            if process_id != 0 {
                process_ids.insert(process_id);
            }
        }

        Ok::<_, String>(process_ids)
    };

    if should_uninitialize {
        unsafe {
            CoUninitialize();
        }
    }

    result
}

#[cfg(target_os = "windows")]
fn lower_process_name(process_id: u32) -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, BOOL};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let handle =
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, BOOL(0), process_id) }.ok()?;
    let mut buffer = vec![0u16; 32768];
    let mut len = buffer.len() as u32;
    let query_result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut len,
        )
    };
    let _ = unsafe { CloseHandle(handle) };
    if query_result.is_err() || len == 0 {
        return None;
    }

    let image_path = String::from_utf16_lossy(&buffer[..len as usize]);
    PathBuf::from(image_path)
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
}

#[cfg(target_os = "windows")]
fn lower_window_text(hwnd: windows::Win32::Foundation::HWND) -> String {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};

    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }

    let mut buffer = vec![0u16; len as usize + 1];
    let read = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    if read <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buffer[..read as usize]).to_lowercase()
    }
}

#[cfg(target_os = "windows")]
fn lower_window_class(hwnd: windows::Win32::Foundation::HWND) -> String {
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;

    let mut buffer = vec![0u16; 256];
    let read = unsafe { GetClassNameW(hwnd, &mut buffer) };
    if read <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buffer[..read as usize]).to_lowercase()
    }
}

#[cfg(target_os = "windows")]
fn looks_like_local_player(process_name: &str, title: &str, class_name: &str) -> bool {
    const PLAYER_PROCESS_MARKERS: &[&str] = &[
        "vlc",
        "potplayer",
        "mpv",
        "mpc-hc",
        "mpc-be",
        "wmplayer",
        "foobar2000",
        "musicbee",
        "aimp",
        "cloudmusic",
        "qqmusic",
        "yesplaymusic",
        "video.ui",
        "microsoft.media.player",
    ];
    const PLAYER_WINDOW_MARKERS: &[&str] = &[
        "vlc",
        "potplayer",
        "mpv",
        "media player",
        "windows media player",
        "foobar2000",
        "musicbee",
        "aimp",
        "网易云音乐",
        "qqmusic",
    ];

    PLAYER_PROCESS_MARKERS
        .iter()
        .any(|marker| process_name.contains(marker))
        || PLAYER_WINDOW_MARKERS
            .iter()
            .any(|marker| title.contains(marker) || class_name.contains(marker))
}

#[cfg(target_os = "windows")]
struct PlayerWindowSearch {
    active_process_ids: HashSet<u32>,
    windows: Vec<windows::Win32::Foundation::HWND>,
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn enum_active_local_player_windows(
    hwnd: windows::Win32::Foundation::HWND,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::BOOL {
    use windows::Win32::Foundation::BOOL;
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindowVisible};

    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }

    let mut process_id = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut process_id));
    let search = &mut *(lparam.0 as *mut PlayerWindowSearch);
    if !search.active_process_ids.contains(&process_id) {
        return BOOL(1);
    }

    let process_name = lower_process_name(process_id).unwrap_or_default();
    let title = lower_window_text(hwnd);
    let class_name = lower_window_class(hwnd);
    if looks_like_local_player(&process_name, &title, &class_name) {
        search.windows.push(hwnd);
    }

    BOOL(1)
}

#[cfg(target_os = "windows")]
fn find_active_local_player_windows(
    active_process_ids: HashSet<u32>,
) -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

    if active_process_ids.is_empty() {
        return Vec::new();
    }

    let mut search = PlayerWindowSearch {
        active_process_ids,
        windows: Vec::new(),
    };
    let _ = unsafe {
        EnumWindows(
            Some(enum_active_local_player_windows),
            LPARAM(&mut search as *mut PlayerWindowSearch as isize),
        )
    };
    search.windows
}

#[cfg(target_os = "windows")]
fn pause_active_local_player_windows() -> Result<bool, String> {
    let active_process_ids = active_audio_process_ids()?;
    let windows = find_active_local_player_windows(active_process_ids);
    let mut paused_any = false;

    for hwnd in windows {
        if send_media_pause_app_command_to_window(hwnd).unwrap_or(false) {
            paused_any = true;
        }
    }

    Ok(paused_any)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MediaPauseMode {
    None,
    Video,
    All,
}

fn parse_media_pause_mode(mode: Option<&str>) -> MediaPauseMode {
    match mode {
        Some("video") => MediaPauseMode::Video,
        Some("all") => MediaPauseMode::All,
        _ => MediaPauseMode::None,
    }
}

#[cfg(target_os = "windows")]
fn pause_playing_media_sessions_impl(mode: MediaPauseMode) -> Result<bool, String> {
    if mode == MediaPauseMode::None {
        return Ok(false);
    }

    let gsmtc_result = pause_playing_media_sessions_with_gsmtc(mode);
    if mode == MediaPauseMode::Video {
        return gsmtc_result;
    }

    let player_fallback_result = pause_active_local_player_windows();

    let paused_any = gsmtc_result.as_ref().copied().unwrap_or(false)
        || player_fallback_result.as_ref().copied().unwrap_or(false);

    if paused_any {
        Ok(true)
    } else {
        let errors: Vec<String> = [gsmtc_result.err(), player_fallback_result.err()]
            .into_iter()
            .flatten()
            .collect();
        if errors.is_empty() {
            Ok(false)
        } else {
            Err(errors.join("; "))
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn pause_playing_media_sessions_impl(_mode: MediaPauseMode) -> Result<bool, String> {
    Ok(false)
}

#[tauri::command]
fn pause_playing_media_sessions(mode: Option<String>) -> Result<bool, String> {
    let mode = parse_media_pause_mode(mode.as_deref());
    pause_playing_media_sessions_impl(mode)
}

#[tauri::command]
fn set_idle_threshold(seconds: u64) {
    let mut state = get_timer_state().lock().unwrap();
    state.idle_threshold_seconds = seconds;
}

#[tauri::command]
fn get_idle_threshold() -> u64 {
    let state = get_timer_state().lock().unwrap();
    state.idle_threshold_seconds
}

#[derive(Clone, serde::Serialize)]
struct IdleStatus {
    is_idle: bool,
    idle_seconds: u64,
    threshold: u64,
    idle_start_timestamp: Option<i64>, // 空闲开始时间戳
}

fn watch_lock_mode(app: &AppHandle, pending: &Arc<AtomicBool>, enforce_windows: bool) {
    let lock_state = app.state::<LockState>();
    let expired_generation = {
        let mut lock = lock_state.0.lock().unwrap();
        let Some(session) = lock.session.as_mut() else {
            return;
        };
        if session.expired {
            return;
        }
        let now = Instant::now();
        if session.deadline.has_expired(now) {
            session.expired = true;
            recover_lock_timers(
                &mut get_timer_state().lock().unwrap(),
                &session.task_ids,
                now,
            );
            Some(lock.generation)
        } else {
            None
        }
    };

    if let Some(generation) = expired_generation {
        log_lock_error(format_args!("lock session {generation} expired"));
        let app_for_main = app.clone();
        if let Err(error) = app.run_on_main_thread(move || {
            if finish_lock_mode(&app_for_main, generation, false) {
                let _ = app_for_main.emit_to("main", "lock-session-expired", generation);
            }
        }) {
            log_lock_error(format_args!(
                "could not queue recovery for session {generation}: {error}"
            ));
        }
        return;
    }

    if !enforce_windows || pending.swap(true, Ordering::SeqCst) {
        return;
    }

    let app_for_main = app.clone();
    let pending_for_main = Arc::clone(pending);
    if app
        .run_on_main_thread(move || {
            enforce_lock_windows(&app_for_main);
            pending_for_main.store(false, Ordering::SeqCst);
        })
        .is_err()
    {
        pending.store(false, Ordering::SeqCst);
    }
}

fn enforce_lock_windows(app: &AppHandle) {
    let windows = {
        let state = app.state::<LockState>();
        let lock = state.0.lock().unwrap();
        let Some(session) = lock.session.as_ref() else {
            return;
        };
        if session.expired {
            return;
        }
        session.windows.clone()
    };

    for window in windows {
        if matches!(window.is_visible(), Ok(false)) {
            let _ = window.show();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = window.set_fullscreen(true);
            let _ = window.set_always_on_top(true);
        }
    }

    if let Some(main) = app.get_webview_window("main") {
        if matches!(main.is_minimized(), Ok(true)) {
            let _ = main.unminimize();
        }
        if matches!(main.is_visible(), Ok(false)) {
            let _ = main.show();
        }
        if matches!(main.is_focused(), Ok(false)) {
            let _ = main.set_focus();
        }
        #[cfg(target_os = "linux")]
        let _ = main.set_always_on_top(true);
    }
}

fn start_timer_thread(app_handle: AppHandle) {
    thread::spawn(move || {
        let lock_watchdog_pending = Arc::new(AtomicBool::new(false));
        #[cfg(not(target_os = "linux"))]
        let mut last_lock_enforcement = Instant::now();

        // Linux uses shorter interval for better lock screen enforcement
        #[cfg(target_os = "linux")]
        let base_interval = Duration::from_millis(200);
        #[cfg(not(target_os = "linux"))]
        let base_interval = Duration::from_secs(1);

        #[cfg(target_os = "linux")]
        let mut tick_counter: u32 = 0;

        loop {
            thread::sleep(base_interval);

            #[cfg(target_os = "linux")]
            {
                tick_counter += 1;
            }

            // Check if we should run the full timer logic (every 1 second)
            #[cfg(target_os = "linux")]
            let should_run_timer_logic = tick_counter >= 5; // 200ms * 5 = 1 second
            #[cfg(not(target_os = "linux"))]
            let should_run_timer_logic = true;

            #[cfg(target_os = "linux")]
            let enforce_lock_windows = true;
            #[cfg(not(target_os = "linux"))]
            let enforce_lock_windows = if last_lock_enforcement.elapsed() >= Duration::from_secs(5)
            {
                last_lock_enforcement = Instant::now();
                true
            } else {
                false
            };
            watch_lock_mode(&app_handle, &lock_watchdog_pending, enforce_lock_windows);

            // Reset counter and run timer logic
            #[cfg(target_os = "linux")]
            if should_run_timer_logic {
                tick_counter = 0;
            }

            if !should_run_timer_logic {
                continue; // Skip the rest of the loop on Linux intermediate ticks
            }

            let mut tasks_to_trigger: Vec<TaskTriggeredPayload> = Vec::new();
            let mut idle_status_changed = false;
            let current_idle_status;

            {
                let mut state = get_timer_state().lock().unwrap();

                // 如果暂停、系统锁屏或锁屏模式激活，跳过检查
                if state.paused || state.system_locked || state.lock_screen_active {
                    continue;
                }

                let now = Instant::now();
                let idle_seconds = get_idle_seconds();
                let threshold = state.idle_threshold_seconds;
                let was_idle = state.is_idle;
                let is_now_idle = idle_seconds >= threshold;

                // 检测空闲状态变化
                if is_now_idle && !was_idle {
                    // 刚进入空闲状态
                    state.is_idle = true;
                    state.idle_start = Some(now);
                    let timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as i64;
                    state.idle_start_timestamp = Some(timestamp);
                    idle_status_changed = true;

                    // 重置所有勾选了「空闲重置」的任务
                    for timer in state.tasks.values_mut() {
                        if timer.config.enabled {
                            if timer.config.auto_reset_on_idle {
                                timer.reset_time = now;
                                timer.triggered = false;
                            }
                            freeze_timer_countdown(timer, now);
                        }
                    }
                } else if !is_now_idle && was_idle {
                    // 刚从空闲状态恢复
                    state.is_idle = false;

                    // 重新开始倒计时（从头开始）
                    for timer in state.tasks.values_mut() {
                        if timer.config.auto_reset_on_idle && timer.config.enabled {
                            timer.reset_time = now;
                            timer.triggered = false;
                            if timer.disabled_at.is_some() {
                                timer.disabled_at = Some(now);
                                freeze_timer_countdown(timer, now);
                            }
                        }
                        if timer.disabled_at.is_none() {
                            clear_timer_freeze(timer);
                        }
                    }

                    state.idle_start = None;
                    state.idle_start_timestamp = None;
                    idle_status_changed = true;
                }

                current_idle_status = IdleStatus {
                    is_idle: state.is_idle,
                    idle_seconds,
                    threshold,
                    idle_start_timestamp: state.idle_start_timestamp,
                };

                // 如果处于空闲状态，不检查任务触发（计时暂停）
                if state.is_idle {
                    // 空闲时不触发任何任务，但仍然发送倒计时更新
                } else {
                    // 正常检查任务触发
                    let local_now = Local::now().naive_local();
                    for timer in state.tasks.values_mut() {
                        if !timer.config.enabled {
                            continue;
                        }
                        if timer.disabled_at.is_some() {
                            continue;
                        }

                        if timer.snoozed {
                            if now >= timer.reset_time {
                                tasks_to_trigger.push(TaskTriggeredPayload {
                                    id: timer.config.id.clone(),
                                    title: timer.config.title.clone(),
                                    desc: timer.config.desc.clone(),
                                    icon: timer.config.icon.clone(),
                                });
                                timer.triggered = true;
                                timer.snoozed = false;
                            }
                            continue;
                        }

                        if is_daily_task(&timer.config) {
                            if take_daily_trigger(timer, local_now) {
                                tasks_to_trigger.push(TaskTriggeredPayload {
                                    id: timer.config.id.clone(),
                                    title: timer.config.title.clone(),
                                    desc: timer.config.desc.clone(),
                                    icon: timer.config.icon.clone(),
                                });
                                timer.triggered = true;
                            }
                        } else if !timer.triggered {
                            let elapsed = now.saturating_duration_since(timer.reset_time).as_secs();
                            let total_secs = timer.config.interval * 60;

                            if elapsed >= total_secs {
                                // 触发提醒
                                tasks_to_trigger.push(TaskTriggeredPayload {
                                    id: timer.config.id.clone(),
                                    title: timer.config.title.clone(),
                                    desc: timer.config.desc.clone(),
                                    icon: timer.config.icon.clone(),
                                });

                                // 标记为已触发，等待用户操作（重置或推迟）
                                timer.triggered = true;
                            }
                        }
                    }
                }
            }

            if !tasks_to_trigger.is_empty() {
                let mut state = get_timer_state().lock().unwrap();
                for task in &tasks_to_trigger {
                    enqueue_pending_trigger(&mut state, task);
                }
            }

            // 发送触发事件到前端
            for task in tasks_to_trigger {
                if let Some(window) = app_handle.get_webview_window("main") {
                    if let Ok(payload) = serde_json::to_string(&task) {
                        let script = format!(
                            "window.__HEALTH_REMINDER_HANDLE_TRIGGER__ && window.__HEALTH_REMINDER_HANDLE_TRIGGER__({});",
                            payload
                        );
                        let _ = window.eval(&script);
                    }
                }
                let _ = app_handle.emit("task-triggered", task);
            }

            // 发送空闲状态更新（只在状态变化时发送，或每 5 秒发送一次状态）
            if idle_status_changed {
                let _ = app_handle.emit("idle-status-changed", current_idle_status.clone());
            }

            // 发送倒计时更新
            let countdowns = get_countdowns();
            let _ = app_handle.emit("countdown-update", countdowns);
        }
    });
}

fn get_settings_path() -> PathBuf {
    let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    config_dir.join("desk-reminder").join("settings.json")
}

#[tauri::command]
fn load_settings() -> String {
    let path = get_settings_path();
    fs::read_to_string(path).unwrap_or_default()
}

#[tauri::command]
fn save_settings(settings: String) -> Result<(), String> {
    let path = get_settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, settings).map_err(|e| e.to_string())
}

#[tauri::command]
fn was_started_silent() -> bool {
    std::env::args().any(|arg| arg == "--silent")
}

fn play_custom_audio_file(file_path: &str) -> Result<(), String> {
    use rodio::{Decoder, OutputStreamBuilder, Sink};
    use std::fs::File;

    let stream_handle = OutputStreamBuilder::open_default_stream()
        .map_err(|e| format!("Failed to create audio output stream: {}", e))?;
    let sink = Sink::connect_new(stream_handle.mixer());
    let file = File::open(file_path).map_err(|e| format!("Failed to open audio file: {}", e))?;
    let source = Decoder::try_from(BufReader::new(file))
        .map_err(|e| format!("Failed to decode audio file: {}", e))?;

    sink.append(source);
    sink.sleep_until_end();
    Ok(())
}

fn play_custom_audio_async(file_path: String) {
    thread::spawn(move || {
        let _ = play_custom_audio_file(&file_path);
    });
}

fn play_system_notification_sound() {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        let _ = Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "Add-Type -AssemblyName System.Sound; [System.Media.SystemSounds]::Beep.Play();",
            ])
            .creation_flags(0x08000000)
            .output();
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let _ = Command::new("afplay")
            .args(["/System/Library/Sounds/Glass.aiff"])
            .output();
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        // 尝试多种 Linux 系统声音命令
        if Command::new("paplay")
            .args(["/usr/share/sounds/alsa/Front_Left.wav"])
            .output()
            .is_ok()
        {
            return;
        }

        if Command::new("aplay")
            .args(["/usr/share/sounds/alsa/Front_Left.wav"])
            .output()
            .is_ok()
        {
            return;
        }

        // 最后尝试系统提示音
        let _ = Command::new("echo").args(["\u{0007}"]).output();
    }
}

#[tauri::command]
fn play_notification_sound(custom_sound_path: Option<String>) -> Result<(), String> {
    if let Some(path) = custom_sound_path {
        if !path.trim().is_empty() && std::path::Path::new(&path).exists() {
            play_custom_audio_async(path);
            return Ok(());
        }
    }

    play_system_notification_sound();
    Ok(())
}

#[tauri::command]
fn test_custom_sound(file_path: String) -> Result<(), String> {
    if file_path.trim().is_empty() {
        return Err("No sound file selected".to_string());
    }

    if !std::path::Path::new(&file_path).exists() {
        return Err("Sound file does not exist".to_string());
    }

    play_custom_audio_async(file_path);
    Ok(())
}

#[tauri::command]
fn show_notification(app: tauri::AppHandle, title: String, body: String) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn show_main_window(app: AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    window.unminimize().map_err(|e| e.to_string())?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn hide_main_window(window: tauri::Window) {
    let _ = window.hide();
}

fn ensure_floating_window(
    app: &AppHandle,
    visible_on_create: bool,
) -> Result<WebviewWindow, String> {
    if let Some(window) = app.get_webview_window("floating-window") {
        return Ok(window);
    }

    let builder = WebviewWindowBuilder::new(
        app,
        "floating-window",
        WebviewUrl::App(PathBuf::from("index.html?mode=floating")),
    )
    .title("Reminder")
    .inner_size(260.0, 88.0)
    .min_inner_size(180.0, 70.0)
    .resizable(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(visible_on_create);

    #[cfg(target_os = "windows")]
    let builder = builder
        .transparent(true)
        .background_color(tauri::utils::config::Color(0, 0, 0, 0))
        .shadow(false);

    builder.build().map_err(|e| e.to_string())
}

fn show_floating_window_now(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("floating-window") {
        if !window.is_visible().unwrap_or(false) {
            window.show().map_err(|e| e.to_string())?;
        }
    } else {
        let _ = ensure_floating_window(app, true)?;
    }
    Ok(())
}

#[tauri::command]
fn show_floating_window(app: AppHandle, state: State<FloatingState>) -> Result<(), String> {
    *state.0.lock().unwrap() = true;
    let app_for_window = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = show_floating_window_now(&app_for_window);
    });
    Ok(())
}

#[tauri::command]
fn hide_floating_window(app: AppHandle, state: State<FloatingState>) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("floating-window") {
        window.hide().map_err(|e| e.to_string())?;
    }
    *state.0.lock().unwrap() = false;
    Ok(())
}

#[cfg(target_os = "windows")]
fn get_global_cursor_position() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    unsafe {
        let mut point = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut point).is_ok() {
            Some((point.x, point.y))
        } else {
            None
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn get_global_cursor_position() -> Option<(i32, i32)> {
    None
}

fn cursor_should_reveal_floating(
    edge: &str,
    watch: &FloatingRevealWatch,
    cursor: (i32, i32),
) -> bool {
    let (cursor_x, cursor_y) = cursor;
    let left = watch.monitor.x;
    let top = watch.monitor.y;
    let right = left + watch.monitor.width as i32;
    let bottom = top + watch.monitor.height as i32;
    let padding = watch.reveal_band.max(48);
    let restore_left = watch.restore.x;
    let restore_top = watch.restore.y;
    let restore_right = restore_left + watch.restore.width as i32;
    let restore_bottom = restore_top + watch.restore.height as i32;
    let in_vertical = cursor_y >= restore_top - padding && cursor_y <= restore_bottom + padding;
    let in_horizontal = cursor_x >= restore_left - padding && cursor_x <= restore_right + padding;

    match edge {
        "left" => cursor_x >= left - padding && cursor_x <= left + padding && in_vertical,
        "right" => cursor_x >= right - padding && cursor_x <= right + padding && in_vertical,
        "top" => cursor_y >= top - padding && cursor_y <= top + padding && in_horizontal,
        "bottom" => cursor_y >= bottom - padding && cursor_y <= bottom + padding && in_horizontal,
        _ => false,
    }
}

fn reveal_floating_window_from_watch(app: &AppHandle, watch: &FloatingRevealWatch) {
    if let Some(window) = app.get_webview_window("floating-window") {
        let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            watch.restore.x,
            watch.restore.y,
        )));
        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
            watch.restore.width,
            watch.restore.height,
        )));
        let _ = window.show();
        let _ = window.eval(
            "window.__HEALTH_REMINDER_FLOATING_REVEALED__ && window.__HEALTH_REMINDER_FLOATING_REVEALED__();",
        );
    }
    let _ = app.emit("floating-window-revealed", ());
}

#[tauri::command]
fn start_floating_reveal_watch(
    app: AppHandle,
    state: State<FloatingRevealState>,
    watch: FloatingRevealWatch,
) -> Result<(), String> {
    let shared_state = state.0.clone();
    let generation = {
        let mut guard = shared_state.lock().unwrap();
        guard.generation = guard.generation.wrapping_add(1);
        guard.watch = Some(watch);
        guard.generation
    };
    let app_for_thread = app.clone();

    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(80));
        let current_watch = {
            let guard = shared_state.lock().unwrap();
            if guard.generation != generation {
                return;
            }
            guard.watch.clone()
        };
        let Some(watch) = current_watch else {
            return;
        };
        let Some(cursor) = get_global_cursor_position() else {
            continue;
        };

        if cursor_should_reveal_floating(&watch.edge, &watch, cursor) {
            {
                let mut guard = shared_state.lock().unwrap();
                if guard.generation == generation {
                    guard.watch = None;
                }
            }
            reveal_floating_window_from_watch(&app_for_thread, &watch);
            return;
        }
    });

    Ok(())
}

#[tauri::command]
fn stop_floating_reveal_watch(state: State<FloatingRevealState>) {
    let mut guard = state.0.lock().unwrap();
    guard.generation = guard.generation.wrapping_add(1);
    guard.watch = None;
}

#[tauri::command]
fn set_floating_task_menu_open(
    app: AppHandle,
    open: bool,
    width: Option<f64>,
    closed_height: Option<f64>,
    open_height: Option<f64>,
) -> Result<(), String> {
    let window = app
        .get_webview_window("floating-window")
        .ok_or_else(|| "floating window not found".to_string())?;
    let scale = window.scale_factor().unwrap_or(1.0);
    let logical_width = width.unwrap_or(260.0).clamp(180.0, 420.0);
    let logical_closed_height = closed_height.unwrap_or(88.0).clamp(70.0, 116.0);
    let logical_open_height = open_height
        .unwrap_or(logical_closed_height + 128.0)
        .clamp(logical_closed_height, 320.0);
    let target_height = if open {
        (logical_open_height * scale).round() as u32
    } else {
        (logical_closed_height * scale).round() as u32
    };
    let target_width = (logical_width * scale).round() as u32;
    let current_size = window.outer_size().map_err(|e| e.to_string())?;

    if current_size.height == target_height && current_size.width == target_width {
        return Ok(());
    }

    let current_position = window.outer_position().map_err(|e| e.to_string())?;
    let delta = target_height as i32 - current_size.height as i32;
    if delta != 0 {
        window
            .set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
                current_position.x,
                current_position.y - delta,
            )))
            .map_err(|e| e.to_string())?;
    }
    window
        .set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
            target_width,
            target_height,
        )))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn set_floating_window_always_on_top(app: AppHandle, always_on_top: bool) -> Result<(), String> {
    let window = ensure_floating_window(&app, false)?;
    window
        .set_always_on_top(always_on_top)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_tray_tooltip(state: State<TrayState>, tooltip: String) {
    if let Some(tray) = state.0.lock().unwrap().as_ref() {
        let _ = tray.set_tooltip(Some(&tooltip));
    }
}

#[tauri::command]
fn update_pause_menu(state: State<PauseMenuState>, lang_state: State<LanguageState>, paused: bool) {
    if let Some(menu_item) = state.0.lock().unwrap().as_ref() {
        let lang = lang_state.0.lock().unwrap();
        let text = if paused {
            get_tray_text("resume", &lang)
        } else {
            get_tray_text("pause", &lang)
        };
        let _ = menu_item.set_text(text);
    }
}

#[tauri::command]
fn update_tray_language(app: AppHandle, lang_state: State<LanguageState>, language: String) {
    // 更新语言状态
    *lang_state.0.lock().unwrap() = language.clone();

    // 重新构建托盘菜单以应用新语言
    rebuild_tray_menu(&app);

    // 更新托盘提示文本
    let tray_state = app.state::<TrayState>();
    let guard = tray_state.0.lock().unwrap();
    if let Some(tray) = guard.as_ref() {
        let _ = tray.set_tooltip(Some(get_tray_text("tooltip", &language)));
    }
}

fn log_lock_error(message: std::fmt::Arguments<'_>) {
    eprintln!("{message}");
    let path = get_settings_path().with_file_name("lock-screen.log");
    if let Some(directory) = path.parent() {
        let _ = fs::create_dir_all(directory);
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {message}", Local::now().to_rfc3339());
    }
}

fn destroy_lock_window(window: &WebviewWindow) {
    let _ = window.hide();
    if let Err(error) = window.destroy() {
        log_lock_error(format_args!(
            "could not destroy {}: {error}",
            window.label()
        ));
    }
}

fn create_secondary_lock_window(
    app: &AppHandle,
    monitor: &tauri::Monitor,
    task: &LockTaskArgs,
    label: &str,
) -> tauri::Result<WebviewWindow> {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("title", &task.title)
        .append_pair("desc", &task.desc)
        .append_pair("duration", &task.duration.to_string())
        .append_pair("ends_at", &task.ends_at.to_string())
        .append_pair("language", &task.language)
        .append_pair("icon", &task.icon)
        .append_pair("strict_mode", &task.strict_mode.to_string())
        .append_pair("allow_strict_snooze", &task.allow_strict_snooze.to_string())
        .append_pair("max_snooze_count", &task.max_snooze_count.to_string())
        .append_pair("snooze_minutes", &task.snooze_minutes.to_string())
        .append_pair(
            "current_snooze_count",
            &task.current_snooze_count.to_string(),
        )
        .append_pair("bg_image", &task.bg_image)
        .finish();
    let url = WebviewUrl::App(PathBuf::from(format!("index.html?mode=lock_slave&{query}")));
    let window = WebviewWindowBuilder::new(app, label, url)
        .title("Lock Screen")
        .always_on_top(true)
        .closable(false)
        .minimizable(false)
        .decorations(false)
        .resizable(false)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .build()?;

    let configure = || -> tauri::Result<()> {
        // Wry can return a handle before it has created the native window and WebView.
        window.inner_size()?;
        window.set_position(*monitor.position())?;
        window.set_size(*monitor.size())?;
        window.set_fullscreen(true)
    };

    if let Err(error) = configure() {
        destroy_lock_window(&window);
        return Err(error);
    }

    Ok(window)
}

fn open_secondary_lock_windows(
    app: AppHandle,
    generation: u64,
    monitors: Vec<tauri::Monitor>,
    task: LockTaskArgs,
) {
    let state = app.state::<LockState>();
    for (index, monitor) in monitors.iter().enumerate() {
        let geometry = monitor_geometry(monitor);
        {
            let lock = state.0.lock().unwrap();
            if lock.generation != generation
                || lock.session.as_ref().is_none_or(|session| session.expired)
            {
                break;
            }
            if lock
                .secondary_failures
                .get(&geometry)
                .is_some_and(|failures| failures.cooling_down(Instant::now()))
            {
                continue;
            }
        }

        let label = format!("lock-slave-{generation}-{index}");
        match create_secondary_lock_window(&app, monitor, &task, &label) {
            Ok(window) => {
                {
                    let mut lock = state.0.lock().unwrap();
                    lock.secondary_failures.remove(&geometry);
                    if lock.generation == generation {
                        if let Some(session) =
                            lock.session.as_mut().filter(|session| !session.expired)
                        {
                            session.windows.push(window.clone());
                            drop(lock);
                            let app_for_main = app.clone();
                            let _ = app.run_on_main_thread(move || {
                                let active = {
                                    let state = app_for_main.state::<LockState>();
                                    let lock = state.0.lock().unwrap();
                                    lock.generation == generation
                                        && lock
                                            .session
                                            .as_ref()
                                            .is_some_and(|session| !session.expired)
                                };
                                if active {
                                    if let Err(error) = window.show() {
                                        log_lock_error(format_args!(
                                            "could not show {}: {error}",
                                            window.label()
                                        ));
                                    }
                                }
                            });
                            continue;
                        }
                    }
                }
                destroy_lock_window(&window);
            }
            Err(error) => {
                let failures = {
                    let mut lock = state.0.lock().unwrap();
                    let failures = lock.secondary_failures.entry(geometry).or_default();
                    failures.record(Instant::now());
                    failures.count
                };
                log_lock_error(format_args!(
                    "could not open {label} on {geometry:?} ({failures}/{}): {error}",
                    SecondaryFailures::LIMIT
                ));
            }
        }
    }
    state.0.lock().unwrap().building_secondary = false;
}

#[tauri::command]
fn enter_lock_mode(
    app: AppHandle,
    state: State<LockState>,
    task: LockTaskArgs,
    task_ids: Vec<String>,
    auto_unlock: bool,
    restore_floating: bool,
) -> Result<u64, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    let restore_main = window.is_visible().unwrap_or(false);
    let current_monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    let mut seen = HashSet::new();
    seen.extend(current_monitor.as_ref().map(monitor_geometry));
    let monitors: Vec<_> = window
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .filter(|monitor| seen.insert(monitor_geometry(monitor)))
        .collect();

    let now = Instant::now();
    let (generation, start_secondary) = {
        let mut lock = state.0.lock().unwrap();
        if lock.session.is_some() {
            return Err("another lock session is active".into());
        }
        let mut timers = get_timer_state().lock().unwrap();
        mark_merged_daily_tasks(&mut timers, &task_ids, Local::now().naive_local());
        let timer_now = timers.timer_now(now);
        freeze_active_timers(&mut timers, timer_now);
        timers.lock_screen_active = true;
        timers.lock_screen_start = Some(timer_now);
        lock.generation += 1;
        lock.session = Some(LockSession {
            windows: Vec::new(),
            task_ids,
            strict_mode: task.strict_mode,
            deadline: LockDeadline {
                heartbeat: now + LOCK_HEARTBEAT_TIMEOUT,
                auto_unlock: auto_unlock.then(|| {
                    now + Duration::from_secs(task.duration.max(1) as u64) + LOCK_HEARTBEAT_TIMEOUT
                }),
            },
            expired: false,
            restore_main,
            restore_floating,
        });
        let start_secondary = !monitors.is_empty() && !lock.building_secondary;
        lock.building_secondary |= start_secondary;
        (lock.generation, start_secondary)
    };

    if let Some(floating) = app.get_webview_window("floating-window") {
        let _ = floating.hide();
    }

    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_fullscreen(true);
    let _ = window.set_always_on_top(true);
    let _ = window.set_closable(false);
    let _ = window.set_minimizable(false);
    let _ = window.set_focus();

    if start_secondary {
        // WebView2 creation must be dispatched from outside the UI thread and IPC handler.
        thread::spawn(move || open_secondary_lock_windows(app, generation, monitors, task));
    }

    Ok(generation)
}

#[tauri::command]
fn lock_screen_heartbeat(state: State<LockState>, generation: u64) -> bool {
    let mut lock = state.0.lock().unwrap();
    if lock.generation != generation {
        return false;
    }
    let now = Instant::now();
    let Some(session) = lock.session.as_mut() else {
        return false;
    };
    if !session.expired && !session.deadline.has_expired(now) {
        session.deadline.heartbeat = now + LOCK_HEARTBEAT_TIMEOUT;
    }
    true
}

#[tauri::command]
fn exit_lock_mode(app: AppHandle, generation: u64, pause: bool) -> bool {
    finish_lock_mode(&app, generation, pause)
}

fn finish_lock_mode(app: &AppHandle, generation: u64, pause: bool) -> bool {
    let state = app.state::<LockState>();
    let session = {
        let mut lock = state.0.lock().unwrap();
        if lock.generation != generation {
            return false;
        }
        if pause
            && lock
                .session
                .as_ref()
                .is_some_and(|s| s.strict_mode || s.expired)
        {
            return false;
        }
        let Some(session) = lock.session.take() else {
            return false;
        };
        let mut timers = get_timer_state().lock().unwrap();
        if pause {
            pause_from_lock(&mut timers, &session.task_ids, Instant::now());
        } else {
            resume_after_lock_screen(&mut timers, Instant::now());
        }
        session
    };
    for window in session.windows {
        destroy_lock_window(&window);
    }

    if let Some(window) = app.get_webview_window("main") {
        if !session.restore_main {
            let _ = window.hide();
        }
        let _ = window.set_fullscreen(false);
        let _ = window.set_always_on_top(false);
        let _ = window.set_closable(true);
        let _ = window.set_minimizable(true);

        if session.restore_main {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }

    if session.restore_floating && *app.state::<FloatingState>().0.lock().unwrap() {
        if let Some(window) = app.get_webview_window("floating-window") {
            let _ = window.show();
        }
    }
    true
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--silent"]),
        ))
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            was_started_silent,
            play_notification_sound,
            test_custom_sound,
            show_notification,
            show_main_window,
            hide_main_window,
            show_floating_window,
            hide_floating_window,
            start_floating_reveal_watch,
            stop_floating_reveal_watch,
            set_floating_task_menu_open,
            set_floating_window_always_on_top,
            update_tray_tooltip,
            update_pause_menu,
            update_tray_language,
            enter_lock_mode,
            exit_lock_mode,
            shortcuts::set_global_shortcuts,
            pause_playing_media_sessions,
            sync_tasks,
            timer_pause,
            timer_resume,
            timer_is_paused,
            timer_toggle_task_pause,
            timer_reset_task,
            timer_reset_all,
            timer_snooze_task,
            get_countdowns,
            peek_triggered_tasks,
            ack_triggered_task,
            timer_set_system_locked,
            lock_screen_heartbeat,
            set_idle_threshold,
            get_idle_threshold,
        ])
        .manage(shortcuts::RegisteredShortcuts::default())
        .manage(TrayState(Mutex::new(None)))
        .manage(FloatingState(Mutex::new(false)))
        .manage(FloatingRevealState(Arc::new(Mutex::new(
            FloatingRevealInner {
                generation: 0,
                watch: None,
            },
        ))))
        .manage(LockState(Mutex::new(LockStateInner {
            generation: 0,
            session: None,
            building_secondary: false,
            secondary_failures: HashMap::new(),
        })))
        .manage(PauseMenuState(Mutex::new(None)))
        .manage(LanguageState(Mutex::new("zh-CN".to_string())))
        .setup(|app| {
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
            let floating =
                MenuItem::with_id(app, "floating", "显示/隐藏悬浮窗", true, None::<&str>)?;
            let reset = MenuItem::with_id(app, "reset", "重置所有任务", true, None::<&str>)?;
            let pause = MenuItem::with_id(app, "pause", "暂停", true, None::<&str>)?;
            let restart = MenuItem::with_id(app, "restart", "重启软件", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &floating, &pause, &reset, &restart, &quit])?;

            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("健康提醒助手")
                .on_menu_event(|app, event| {
                    let id_str = event.id.as_ref();
                    if id_str == "quit" {
                        app.exit(0);
                    } else if id_str == "restart" {
                        app.restart();
                    } else if id_str == "show" {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    } else if id_str == "floating" {
                        let state = app.state::<FloatingState>();
                        let visible = *state.0.lock().unwrap();
                        if visible {
                            let _ = hide_floating_window(app.clone(), state);
                        } else {
                            let _ = show_floating_window(app.clone(), state);
                        }
                    } else if id_str == "reset" {
                        let _ = app.emit("reset-all-tasks", ());
                    } else if id_str == "pause" {
                        let _ = app.emit("toggle-pause", ());
                    } else if id_str.starts_with("reset_task_") {
                        let task_id = id_str.trim_start_matches("reset_task_");
                        reset_task_timer(
                            &mut get_timer_state().lock().unwrap(),
                            task_id,
                            Instant::now(),
                        );
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            *app.state::<TrayState>().0.lock().unwrap() = Some(tray);
            *app.state::<PauseMenuState>().0.lock().unwrap() = Some(pause);

            // 启动后端定时器线程
            start_timer_thread(app.handle().clone());

            #[cfg(target_os = "windows")]
            start_session_monitor(app.handle().clone());

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app_handle, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                if let Some(window) = _app_handle.get_webview_window("main") {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        });
}
