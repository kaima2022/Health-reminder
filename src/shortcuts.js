import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { t } from './i18n/index.js';

// Keep the native shortcut parser's canonical order. Use physical key codes
// so changing the input method or holding Shift doesn't change a binding.
const keyPattern = /^(?:shift\+)?(?=control\+|alt\+|super\+)(?:control\+)?(?:alt\+)?(?:super\+)?(?:Key[A-Z]|Digit[0-9]|F(?:[1-9]|1[0-2]))$/;
const isMac = navigator.platform.startsWith('Mac');
const labels = { control: 'Ctrl', alt: isMac ? 'Option' : 'Alt', shift: 'Shift', super: isMac ? '⌘' : 'Win' };

export function shortcutFromEvent(event) {
  if (event.isComposing || event.getModifierState?.('AltGraph')) return '';
  const key = [event.shiftKey && 'shift', event.ctrlKey && 'control', event.altKey && 'alt',
    event.metaKey && 'super', event.code].filter(Boolean).join('+');
  return keyPattern.test(key) ? key : '';
}

export function formatShortcut(key) {
  return key.split('+').map(part => labels[part] || part.replace(/^(Key|Digit)/, '')).join(' + ');
}

export function normalizeShortcuts(config, tasks) {
  const bindings = {};
  const seen = new Set();
  for (const action of ['toggle', 'main', 'floating', 'snooze', 'unlock', ...tasks.map(task => 'task:' + task.id)]) {
    const key = config?.bindings?.[action];
    if (typeof key === 'string' && keyPattern.test(key) && !seen.has(key)) {
      bindings[action] = key;
      seen.add(key);
    }
  }
  return { enabled: config?.enabled === true, bindings };
}

// Only global actions reserve OS keys. Rest controls use the focused break page.
export async function registerShortcuts(config, tasks) {
  const global = {};
  if (config.enabled) {
    const actions = ['toggle', 'main', 'floating', ...tasks.filter(task => task.enabled).map(task => 'task:' + task.id)];
    for (const action of actions) {
      const key = config.bindings[action];
      if (key) global[action] = key;
    }
  }
  const shortcuts = Object.values(global);
  const hints = Object.fromEntries(Object.entries(global).map(([action, key]) => [action, formatShortcut(key)]));
  cancelShortcutPresses();
  try {
    await invoke('set_global_shortcuts', { shortcuts, hints });
  } catch (key) {
    throw new Error(shortcuts.includes(key)
      ? t('shortcuts.unavailable', { key: formatShortcut(key) })
      : t('shortcuts.failed'));
  }
}

let editor = null;
const held = new Map();

export function cancelShortcutPresses() {
  for (const press of held.values()) clearTimeout(press.timer);
  held.clear();
}

// A tap and a three-second hold are mutually exclusive. Resolve taps on key-up
// so even an uninterrupted hold never transiently pauses or resumes anything.
export function dispatchShortcut({ key, pressed }, config, perform) {
  if (!key || !config.enabled) return;
  const pending = held.get(key);
  if (!pressed) {
    if (!pending) return;
    held.delete(key);
    clearTimeout(pending.timer);
    if (!pending.done) return perform(pending.action, performance.now() - pending.start >= 3000);
    return;
  }
  if (pending) return;
  if (editor) {
    editor.record(key);
    return;
  }
  const action = Object.keys(config.bindings).find(id => config.bindings[id] === key);
  if (!action) return;
  const instant = action === 'main' || action === 'floating';
  const press = { start: performance.now(), action, done: instant };
  held.set(key, press);
  if (instant) return perform(action, false);
  press.timer = setTimeout(() => {
    press.done = true;
    perform(action, true);
  }, 3000);
}

export function notifyShortcut(text) {
  return invoke('show_shortcut_notice', { text }).catch(error => console.warn('Shortcut feedback failed', error));
}

export async function initShortcutNotice() {
  document.body.classList.add('shortcut-notice');
  const label = document.getElementById('app');
  label.setAttribute('role', 'status');
  let current = 0;
  let timeout;
  const show = async ({ serial, text }) => {
    if (serial <= current) return;
    current = serial;
    clearTimeout(timeout);
    label.textContent = text;
    await invoke('set_notice_visible', { serial, visible: true });
    if (serial !== current) return;
    timeout = setTimeout(() => {
      invoke('set_notice_visible', { serial, visible: false }).catch(console.error);
    }, 2000);
  };
  await listen('shortcut-notice', event => show(event.payload).catch(console.error));
  await show(await invoke('current_shortcut_notice'));
}

export function closeShortcutEditor() {
  editor?.dialog.close();
  editor = null;
}

export function openShortcutEditor(config, tasks, onSave, initialError) {
  cancelShortcutPresses();
  const draft = { ...config.bindings };
  const dialog = document.createElement('dialog');
  dialog.id = 'shortcutDialog';
  dialog.setAttribute('aria-labelledby', 'shortcutTitle');
  dialog.innerHTML = `
    <header>
      <h2 id="shortcutTitle">${t('shortcuts.title')}</h2>
      <label><input id="shortcutEnabled" type="checkbox"> ${t('shortcuts.enable')}</label>
    </header>
    <p class="shortcut-help">${t('shortcuts.help', { meta: labels.super })}</p>
    <p class="shortcut-hold">${t('shortcuts.hold')}</p>
    <fieldset>
      <h3>${t('shortcuts.global')}</h3>
      <div id="shortcutGlobal"></div>
      <h3>${t('shortcuts.tasks')}</h3>
      <div id="shortcutTasks"></div>
      <h3>${t('shortcuts.break')}</h3>
      <div id="shortcutBreak"></div>
    </fieldset>
    <p class="shortcut-error" role="alert"></p>
    <footer>
      <button class="btn btn-secondary" id="shortcutCancel">${t('shortcuts.cancel')}</button>
      <button class="btn btn-primary" id="shortcutSave">${t('shortcuts.save')}</button>
    </footer>`;
  const enabled = dialog.querySelector('#shortcutEnabled');
  const fields = dialog.querySelector('fieldset');
  const error = dialog.querySelector('[role="alert"]');
  const save = dialog.querySelector('#shortcutSave');
  const rows = new Map();
  let recording = null;
  enabled.checked = config.enabled;

  function addRow(group, action, title) {
    const row = document.createElement('div');
    row.className = 'shortcut-row';
    row.innerHTML = '<span></span><button class="shortcut-key"></button><button class="shortcut-clear">×</button>';
    const [label, button, clear] = row.children;
    label.textContent = label.title = title;
    button.dataset.action = action;
    button.setAttribute('aria-label', title);
    clear.setAttribute('aria-label', t('buttons.clear') + ' ' + title);
    button.onclick = () => select(recording === action ? null : action);
    button.onblur = () => { if (recording === action) select(null); };
    clear.onclick = () => {
      delete draft[action];
      select(null);
      button.focus();
    };
    rows.set(action, { title, button, clear });
    dialog.querySelector(group).append(row);
  }

  function select(action) {
    recording = action;
    fields.disabled = !enabled.checked;
    error.textContent = '';
    for (const [id, { button, clear }] of rows) {
      const active = recording === id;
      button.classList.toggle('recording', active);
      button.textContent = active ? t('shortcuts.recording') :
        draft[id] ? formatShortcut(draft[id]) : t('shortcuts.set');
      clear.disabled = !draft[id];
    }
  }

  function record(key) {
    if (!recording) return;
    if (!keyPattern.test(key)) {
      error.textContent = t('shortcuts.invalid');
      return;
    }
    const duplicate = Object.keys(draft).find(id => id !== recording && draft[id] === key);
    if (duplicate) {
      error.textContent = t('shortcuts.duplicate', { name: rows.get(duplicate).title });
      return;
    }
    draft[recording] = key;
    select(null);
  }

  addRow('#shortcutGlobal', 'toggle', t('shortcuts.toggle'));
  addRow('#shortcutGlobal', 'main', t('shortcuts.main'));
  addRow('#shortcutGlobal', 'floating', t('shortcuts.floating'));
  for (const task of tasks) addRow('#shortcutTasks', 'task:' + task.id, task.title);
  addRow('#shortcutBreak', 'snooze', t('shortcuts.snooze'));
  addRow('#shortcutBreak', 'unlock', t('lockScreen.emergencyUnlock'));
  enabled.onchange = () => select(null);
  dialog.onkeydown = event => {
    if (!recording || event.key === 'Tab') return;
    event.preventDefault();
    if (event.repeat || ['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) return;
    if (event.key === 'Escape') return select(null);
    if (event.key === 'Backspace' || event.key === 'Delete') {
      delete draft[recording];
      return select(null);
    }
    record(shortcutFromEvent(event));
  };
  dialog.querySelector('#shortcutCancel').onclick = () => dialog.close();
  save.onclick = async () => {
    save.disabled = true;
    try {
      await onSave({ enabled: enabled.checked, bindings: { ...draft } });
      dialog.close();
    } catch (e) {
      error.textContent = e.message;
      save.disabled = false;
    }
  };
  dialog.onclose = () => {
    if (editor?.dialog === dialog) editor = null;
    dialog.remove();
  };
  editor = { dialog, record };
  select(null);
  error.textContent = initialError || '';
  document.body.append(dialog);
  dialog.showModal();
}
