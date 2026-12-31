import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { version } from '../package.json';

const floating = new URLSearchParams(location.search).get('mode') === 'floating';
mockWindows(floating ? 'floating-window' : 'main');

const screenBounds = { position: { x: 0, y: 0 }, size: { width: 1024, height: 576 } };
const monitor = { ...screenBounds, scaleFactor: 1, workArea: screenBounds };
const backend = window.backend = {
  timers: [],
  resets: [],
  paused: false,
  shortcuts: [],
  notices: [],
  resetAllCount: 0,
  mainVisible: true,
  noticeVisibility: [],
  snoozed: [],
  session: null,
  ready: false,
  dockCalls: [],
  mainHideCount: 0,
  position: { x: 300, y: 100 },
  size: { width: 260, height: 88 },
  cursor: { x: 100, y: 140 },
};

mockIPC((command, args) => {
  switch (command) {
    case 'plugin:app|version': return version;
    case 'plugin:notification|is_permission_granted': return true;
    case 'plugin:window|scale_factor': return 1;
    case 'plugin:window|current_monitor': return monitor;
    case 'plugin:window|available_monitors': return [monitor];
    case 'plugin:window|outer_position': return backend.position;
    case 'plugin:window|outer_size': return backend.size;
    case 'plugin:window|cursor_position': return backend.cursor;
    case 'plugin:window|set_position':
      backend.position = args.value.position;
      break;
    case 'plugin:window|set_size':
      backend.size = args.value.size;
      break;
    case 'plugin:updater|check': return null;
    case 'timer_is_paused': return backend.paused;
    case 'timer_pause':
      if (backend.pauseBlocked) return backend.pauseBlocked.then(() => { backend.paused = true; });
      backend.paused = true;
      break;
    case 'timer_resume': backend.paused = false; break;
    case 'timer_reset_all': backend.resetAllCount++; break;
    case 'toggle_main_window':
      backend.mainVisible = !backend.mainVisible;
      return backend.mainVisible;
    case 'hide_floating_window': backend.floatingVisible = false; break;
    case 'show_floating_window': backend.floatingVisible = true; break;
    case 'show_shortcut_notice': backend.notices.push(args.text); break;
    case 'current_shortcut_notice':
      backend.ready = true;
      return { serial: 1, text: 'First' };
    case 'set_notice_visible': backend.noticeVisibility.push(args); break;
    case 'timer_toggle_task_pause': {
      const timer = backend.timers.find(timer => timer.id === args.taskId);
      if (timer?.enabled) timer.task_paused = !timer.task_paused;
      break;
    }
    case 'set_global_shortcuts':
      if (args.shortcuts.includes(backend.occupied)) return Promise.reject(backend.occupied);
      backend.shortcuts = args.shortcuts;
      backend.hints = args.hints;
      break;
    case 'was_started_silent': return !!window.testPlatform?.silent;
    case 'plugin:autostart|is_enabled': return false;
    case 'supports_dock_icon_hiding': return !!window.testPlatform?.macOS;
    case 'set_dock_icon_hidden':
      if (backend.dockFailed) return Promise.reject('Dock update failed');
      backend.dockCalls.push(args.hidden);
      return backend.dockBlocked;
    case 'hide_main_window':
      backend.mainHideCount++;
      backend.mainVisible = false;
      backend.ready = true;
      break;
    case 'load_settings': return localStorage.getItem('settings');
    case 'export_settings':
      backend.exported = args.data;
      return !backend.cancelExport;
    case 'import_settings': return backend.imported ?? null;
    case 'plugin:dialog|ask':
      backend.prompt = args.message;
      return !!backend.approve;
    case 'set_idle_threshold':
      if (args.seconds === backend.invalidThreshold) return Promise.reject('Unavailable');
      backend.idleThreshold = args.seconds;
      break;
    case 'update_tray_language': backend.trayLanguage = args.language; break;
    case 'save_settings':
      if (backend.writeFailed) return Promise.reject('Settings file is read-only');
      localStorage.setItem('settings', args.settings);
      break;
    case 'sync_tasks':
      backend.tasks = args.tasks;
      break;
    case 'peek_triggered_tasks': return [];
    case 'get_countdowns': return backend.timers;
    case 'enter_lock_mode':
      backend.session = args;
      if (backend.waitForLock) return backend.waitForLock;
      return 1;
    case 'lock_screen_heartbeat': return !!backend.session;
    case 'timer_reset_task':
      backend.resets.push(args.taskId);
      break;
    case 'timer_snooze_task':
      backend.snoozed.push(args);
      break;
    case 'exit_lock_mode':
      if (!backend.session || (args.pause && backend.session.task.strict_mode)) return false;
      if (args.pause) {
        backend.paused = true;
        for (const timer of backend.timers) {
          if (backend.session.taskIds.includes(timer.id)) {
            timer.remaining = backend.tasks.find(task => task.id === timer.id).interval * 60;
          }
        }
      }
      backend.session = null;
      return true;
    case 'show_main_window':
    case 'set_floating_task_menu_open':
      backend.ready = true;
      break;
  }
}, { shouldMockEvents: true });

// Tauri broadcasts events between webviews. The built-in mock is local to each page.
const channel = new BroadcastChannel('tauri-events');
const invoke = window.__TAURI_INTERNALS__.invoke;
channel.onmessage = event => invoke('plugin:event|emit', event.data);
window.__TAURI_INTERNALS__.invoke = (command, args, options) => {
  if (command === 'plugin:event|emit') channel.postMessage(args);
  return invoke(command, args, options);
};
backend.emit = (event, payload) => invoke('plugin:event|emit', { event, payload });
