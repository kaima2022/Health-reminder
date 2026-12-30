import { normalizeShortcuts } from './shortcuts.js';

const FORMAT = 'health-reminder';
const VERSION = 1;
// These values refer to the local computer or can include proxy credentials.
const local = new Set([
  'autoStart',
  'hideDockIcon',
  'updateProxyEnabled',
  'updateProxyUrl',
  'customSoundPath',
  'lockScreenBgImage',
]);
const ranges = {
  lockDuration: [1, 3600],
  idleThreshold: [60, 3600],
  snoozeMinutes: [1, 60],
  maxSnoozeCount: [0, 10],
  mergeThreshold: [5, 300],
  floatingWindowWidth: [180, 420],
  floatingWindowFontScale: [80, 140],
  floatingWindowOpacity: [0, 100],
  lockFadeInMs: [0, 5000],
  lockFadeOutMs: [0, 5000],
};
const choices = {
  language: ['zh-CN', 'en-US'],
  theme: ['light', 'dark'],
  lockMediaMode: ['none', 'video', 'all'],
  mergeDurationStrategy: ['first', 'longest'],
  floatingWindowMode: ['nextReminder', 'customCountdown'],
  floatingWindowTheme: ['blue', 'green', 'teal', 'slate', 'transparent', 'custom'],
};
const valid = condition => {
  if (!condition) throw new Error('invalid');
};
const record = value => value && typeof value === 'object' && !Array.isArray(value);
function integer(value, min, max) {
  valid(Number.isInteger(value) && value >= min && value <= max);
  return value;
}

function readTasks(tasks, defaults) {
  valid(Array.isArray(tasks) && tasks.length > 0);
  const ids = new Set();
  return tasks.map(task => {
    valid(record(task) && typeof task.id === 'string' && /^[a-zA-Z0-9_-]{1,128}$/.test(task.id));
    valid(!ids.has(task.id) && !(task.id in Object.prototype));
    ids.add(task.id);
    const builtin = defaults.find(item => item.id === task.id);
    const { id, title, desc = '', interval, enabled, scheduleType = 'interval', dailyTimes = [] } = task;
    valid(typeof title === 'string' && typeof desc === 'string' && typeof enabled === 'boolean');
    valid(['interval', 'daily'].includes(scheduleType) && Array.isArray(dailyTimes));
    valid(dailyTimes.every(s => typeof s === 'string' && /^(?:[01]\d|2[0-3]):[0-5]\d$/.test(s)));
    valid(scheduleType !== 'daily' || dailyTimes.length);
    const item = {
      id,
      title,
      desc,
      enabled,
      scheduleType,
      dailyTimes: [...new Set(dailyTimes)].sort(),
      interval: integer(interval, 1, 1440),
      icon: builtin?.icon ?? 'bell',
      lockDuration: integer(task.lockDuration ?? 60, 1, 3600),
      preNotificationSeconds: integer(task.preNotificationSeconds ?? 5, 0, 120),
      snoozeMinutes: integer(task.snoozeMinutes ?? builtin?.snoozeMinutes ?? 5, 1, 60),
      autoResetOnIdle: task.autoResetOnIdle !== false,
    };
    if (task.titleKey === 'tasks.newTask.title') item.titleKey = task.titleKey;
    if (task.descKey === 'tasks.newTask.desc') item.descKey = task.descKey;
    return item;
  });
}

function portable(source, defaults) {
  valid(record(source));
  const data = {};
  for (const [name, fallback] of Object.entries(defaults)) {
    if (local.has(name) || name === 'tasks' || name === 'shortcuts') continue;
    const value = Object.hasOwn(source, name) ? source[name] : fallback;
    valid(typeof value === typeof fallback);
    if (ranges[name]) integer(value, ...ranges[name]);
    if (choices[name]) valid(choices[name].includes(value));
    if (name.endsWith('Color') || name.endsWith('Color2')) valid(/^#[0-9a-f]{6}$/i.test(value));
    if (name === 'floatingCountdownTarget' && value) valid(Number.isFinite(Date.parse(value)));
    data[name] = value;
  }
  if (!Object.hasOwn(source, 'lockScreenEnabled') && source.strictMode === true) data.lockScreenEnabled = true;
  data.tasks = readTasks(source.tasks, defaults.tasks);
  if (!data.tasks.some(t => t.id === data.floatingSelectedTaskId)) data.floatingSelectedTaskId = '';
  const keys = source.shortcuts ?? defaults.shortcuts;
  valid(typeof keys.enabled === 'boolean' && record(keys.bindings));
  data.shortcuts = normalizeShortcuts(keys, data.tasks);
  valid(Object.keys(data.shortcuts.bindings).length === Object.keys(keys.bindings).length);
  return data;
}

export function serializeConfig(settings, defaults) {
  return JSON.stringify({ format: FORMAT, version: VERSION, settings: portable(settings, defaults) }, null, 2);
}

export function parseConfig(text, current, defaults) {
  const raw = JSON.parse(text.replace(/^\uFEFF/, ''));
  valid(record(raw));
  if ('format' in raw || 'version' in raw) {
    valid(raw.format === FORMAT && raw.version === VERSION);
  }
  const result = portable(raw.format === FORMAT ? raw.settings : raw, defaults);
  for (const key of local) result[key] = current[key];
  return result;
}
