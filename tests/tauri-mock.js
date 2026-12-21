import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { version } from '../package.json';

const floating = new URLSearchParams(location.search).get('mode') === 'floating';
mockWindows(floating ? 'floating-window' : 'main');

const screenBounds = { position: { x: 0, y: 0 }, size: { width: 1024, height: 576 } };
const monitor = { ...screenBounds, scaleFactor: 1, workArea: screenBounds };
const backend = window.backend = {
  timers: [],
  resets: [],
  session: null,
  ready: false,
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
    case 'timer_is_paused':
    case 'was_started_silent':
    case 'plugin:autostart|is_enabled': return false;
    case 'load_settings': return localStorage.getItem('settings');
    case 'save_settings':
      localStorage.setItem('settings', args.settings);
      break;
    case 'peek_triggered_tasks': return [];
    case 'get_countdowns': return backend.timers;
    case 'enter_lock_mode':
      backend.session = args;
      return 1;
    case 'lock_screen_heartbeat': return !!backend.session;
    case 'timer_reset_task':
      backend.resets.push(args.taskId);
      break;
    case 'exit_lock_mode':
      backend.session = null;
      break;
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
