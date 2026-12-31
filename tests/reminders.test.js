import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { build } from 'vite';

let browser;
const assets = new Map();
const altKey = process.platform === 'darwin' ? 'Option' : 'Alt';

before(async () => {
  const { output } = await build({
    build: { write: false },
    logLevel: 'error',
    plugins: [{
      name: 'mock-tauri',
      transformIndexHtml: {
        order: 'pre',
        handler() {
          return [{ tag: 'script', attrs: { type: 'module', src: '/tests/tauri-mock.js' }, injectTo: 'head-prepend' }];
        },
      },
    }],
  });
  for (const file of output) assets.set('/' + file.fileName, file.code ?? file.source);
  browser = await chromium.launch();
});

after(() => browser?.close());

async function openMain(t, options = {}, platform = {}) {
  const context = await browser.newContext({ baseURL: 'http://localhost' });
  const errors = [];
  context.on('weberror', event => errors.push(event.error().message));
  context.on('console', message => {
    if (message.type() === 'error') errors.push(message.text());
  });
  t.after(async () => {
    await context.close();
    assert.deepEqual(errors, []);
  });
  // Intercept the whole origin. Tests need no listening port or external services.
  await context.route('**/*', route => {
    const { pathname } = new URL(route.request().url());
    const name = pathname === '/' ? '/index.html' : pathname;
    const contentType = { html: 'text/html', js: 'text/javascript', css: 'text/css' }[name.split('.').pop()];
    if (!assets.has(name)) return route.abort();
    return route.fulfill({ contentType: contentType + '; charset=utf-8', body: assets.get(name) });
  });
  context.setDefaultTimeout(5000);
  const page = await context.newPage();
  await page.clock.install({ time: new Date('2026-01-01T10:00:00Z') });
  await page.clock.pauseAt(new Date('2026-01-01T10:00:05Z'));
  await page.addInitScript(settings => {
    if (!localStorage.getItem('settings')) localStorage.setItem('settings', JSON.stringify(settings));
  }, { floatingWindowEnabled: true, advancedSettingsOpen: true, lockFadeInMs: 0, lockFadeOutMs: 0, ...options });
  await page.addInitScript(value => { window.testPlatform = value; }, platform);
  await page.goto('/');
  await page.waitForFunction(() => window.backend?.ready);
  return page;
}

async function startBreak(page, water) {
  await page.evaluate(async update => {
    backend.timers = [
      { id: 'sit', remaining: 0, enabled: true },
      { id: 'water', remaining: 30, enabled: true, ...update },
    ];
    await window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'sit' });
  }, water);
  await page.waitForFunction(() => backend.session);
}

for (const [name, water, include] of [
  ['paused', { task_paused: true }, false],
  ['snoozed', { snoozed: true }, false],
  ['disabled', { enabled: false }, false],
  ['due soon', {}, true],
  ['at the merge threshold', { remaining: 60 }, true],
  ['outside merge window', { remaining: 61 }, false],
]) {
  test(`merging a break with a water timer: ${name}`, async t => {
    const page = await openMain(t);
    // Simulate a change from the floating window since the last countdown tick.
    await page.evaluate(() => backend.emit('countdown-update', [
      { id: 'water', enabled: true, remaining: 30 },
    ]));
    await startBreak(page, water);
    const ids = include ? ['sit', 'water'] : ['sit'];
    assert.deepEqual(await page.evaluate(() => backend.session.taskIds), ids);
    await page.clock.fastForward(61_000);
    await page.waitForFunction(() => !backend.session);
    assert.deepEqual(await page.evaluate(() => backend.resets), ids);
    const stats = await page.evaluate(() => JSON.parse(localStorage.getItem('reminder_stats')).stats);
    assert.equal(stats.waterCups, include ? 1 : 0);
  });
}

const mergeTasks = [
  { id: 'sit', title: 'Stand up', icon: 'sit', interval: 45, enabled: true, lockDuration: 120, snoozeMinutes: 5 },
  { id: 'eye', title: 'Rest eyes', icon: 'eye', interval: 20, enabled: true, lockDuration: 20, snoozeMinutes: 2 },
];

async function startEyeBreak(page, otherTimers = []) {
  await page.evaluate(async others => {
    backend.timers = [
      { id: 'eye', enabled: true, remaining: 0 },
      { id: 'sit', enabled: true, remaining: 30 },
      ...others,
    ];
    await window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'eye' });
  }, otherTimers);
  return page.evaluate(() => backend.session);
}

test('a merged eye break uses the first task by default, even when the list starts with a longer task', async t => {
  const page = await openMain(t, { tasks: mergeTasks });
  const { taskIds, task } = await startEyeBreak(page);
  assert.deepEqual(taskIds, ['eye', 'sit']);
  assert.equal(task.duration, 20);
  await page.clock.fastForward(20_000);
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.resets), taskIds);
});

test('the longest merged break shares a two-minute deadline and progress ring across both screens', async t => {
  const main = await openMain(t, { tasks: mergeTasks, mergeDurationStrategy: 'longest' });
  const { taskIds, task } = await startEyeBreak(main);
  assert.deepEqual(taskIds, ['eye', 'sit']);
  assert.equal(task.duration, 120);
  assert.equal(task.ends_at - (await main.evaluate(() => Date.now())), 120_000);
  assert.equal(task.icon, 'eye');
  assert.equal(task.snooze_minutes, 2);
  const other = await main.context().newPage();
  await other.goto('/?mode=lock_slave&' + new URLSearchParams(task));
  await other.locator('.lock-screen.show').waitFor();
  await main.clock.fastForward(60_000);
  for (const page of [main, other]) {
    assert.equal(await page.locator('.lock-seconds').innerText(), '1:00');
    const offset = await page.locator('.lock-timer-ring .progress').evaluate(el => parseFloat(el.style.strokeDashoffset));
    assert.equal(offset, 282.5);
  }
  assert.deepEqual(await main.evaluate(() => backend.resets), []);
  await main.clock.fastForward(60_000);
  await main.waitForFunction(() => !backend.session);
  assert.deepEqual(await main.evaluate(() => backend.resets), taskIds);
});

test('only eligible reminders affect the longest duration and snooze still follows the trigger', async t => {
  const extra = ['daily', 'paused', 'snoozed', 'disabled', 'later'].map(id => ({
    id, title: id, icon: 'bell', interval: 10, enabled: true, lockDuration: 300,
  }));
  Object.assign(extra[0], { scheduleType: 'daily', dailyTimes: ['10:01'], lockDuration: 180 });
  const page = await openMain(t, { tasks: [...mergeTasks, ...extra], mergeDurationStrategy: 'longest' });
  const { taskIds, task } = await startEyeBreak(page, [
    { id: 'daily', enabled: true, remaining: 60 },
    { id: 'paused', enabled: true, remaining: 20, task_paused: true },
    { id: 'snoozed', enabled: true, remaining: 10, snoozed: true },
    { id: 'disabled', enabled: false, remaining: 0 },
    { id: 'later', enabled: true, remaining: 61 },
  ]);
  assert.deepEqual(taskIds, ['eye', 'sit', 'daily']);
  assert.equal(task.duration, 180);
  await page.locator('#lockSnoozeBtn').click();
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.snoozed), taskIds.map(taskId => ({ taskId, minutes: 2 })));
  assert.deepEqual(await page.evaluate(() => backend.resets), []);
});

test('disabling merge hides the strategy and a short task still gets its own duration', async t => {
  const page = await openMain(t, { tasks: mergeTasks, mergeDurationStrategy: 'longest', enableMerge: false });
  assert.equal(await page.locator('[name="mergeDurationStrategy"]').count(), 0);
  const { taskIds, task } = await startEyeBreak(page);
  assert.deepEqual(taskIds, ['eye']);
  assert.equal(task.duration, 20);
});

test('the strategy survives toggling, restart and settings transfers, including legacy backups', async t => {
  const page = await openMain(t, { language: 'en-US', theme: 'dark' });
  await page.setViewportSize({ width: 420, height: 720 });
  const first = page.getByRole('radio', { name: 'First reminder to trigger (default)' });
  const longest = page.getByRole('radio', { name: 'Longest break among merged tasks' });
  assert.equal(await first.isChecked(), true);
  await longest.check();
  await page.locator('#enableMergeToggle').click();
  assert.equal(await longest.count(), 0);
  await page.locator('#enableMergeToggle').click();
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.equal(await longest.isChecked(), true);
  await page.locator('#exportConfig').click();
  const backup = await page.evaluate(() => JSON.parse(backend.exported));
  assert.equal(backup.settings.mergeDurationStrategy, 'longest');
  await page.evaluate(() => { backend.approve = true; });
  for (const value of [undefined, 'longest', 'invalid']) {
    backup.settings.mergeDurationStrategy = value;
    await page.evaluate(data => { backend.imported = data; }, JSON.stringify(backup));
    await page.locator('#importConfig').click();
    if (value === 'invalid') await page.locator('.toast-message.warning').waitFor();
    assert.equal(await (value ? longest : first).isChecked(), true);
  }
});

test('the longest option never shortens the first task and uses its own manual confirmation deadline', async t => {
  const page = await openMain(t, { tasks: mergeTasks, mergeDurationStrategy: 'longest', autoUnlock: false });
  await page.evaluate(async () => {
    backend.timers = [{ id: 'eye', enabled: true, remaining: 10 }];
    await window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'sit' });
  });
  assert.equal(await page.evaluate(() => backend.session.task.duration), 120);
  await page.clock.fastForward(119_000);
  assert.equal(await page.locator('#confirmBtn').count(), 0);
  await page.clock.fastForward(1000);
  await page.locator('#confirmBtn').click();
  assert.deepEqual(await page.evaluate(() => backend.resets), ['sit', 'eye']);
});

const shortcuts = {
  enabled: true,
  bindings: {
    toggle: 'control+alt+KeyP',
    'task:water': 'control+alt+KeyW',
    snooze: 'control+alt+KeyS',
    unlock: 'control+alt+KeyU',
  },
};

async function pressGlobal(page, action = 'toggle') {
  await keyEvent(page, shortcuts.bindings[action], true);
  await keyEvent(page, shortcuts.bindings[action], false);
}

async function keyEvent(page, key, pressed) {
  await page.evaluate(payload => backend.emit('global-shortcut', payload), { key, pressed });
}

test('shortcuts are opt-in, editable, persistent, and conflict safe', async t => {
  const page = await openMain(t);
  await page.setViewportSize({ width: 420, height: 720 });
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), []);
  await page.locator('#shortcutSettingsBtn').click();
  await page.locator('#shortcutEnabled').check();
  const toggle = page.locator('[data-action="toggle"]');
  const water = page.locator('[data-action="task:water"]');
  const save = page.locator('#shortcutSave');
  const error = page.locator('.shortcut-error');
  await toggle.click();
  await page.keyboard.press('p');
  assert.match(await error.textContent(), /组合键/);
  await page.keyboard.press('Control+Alt+p');
  assert.equal(await toggle.innerText(), `Ctrl + ${altKey} + P`);
  await water.click();
  await page.keyboard.press('Control+Alt+p');
  assert.match(await error.textContent(), /已用于/);
  await page.keyboard.press('Control+Alt+w');
  await save.click();
  await page.waitForFunction(() => JSON.parse(localStorage.settings).shortcuts?.enabled);
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  const registered = [shortcuts.bindings.toggle, shortcuts.bindings['task:water']];
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), registered);
  await page.locator('#shortcutSettingsBtn').click();
  await water.click();
  await pressGlobal(page);
  assert.match(await error.textContent(), /已用于/);
  assert.equal(await page.evaluate(() => backend.paused), false);
  await page.keyboard.press('Alt+F8');
  await page.evaluate(() => { backend.occupied = 'alt+F8'; });
  await save.click();
  assert.ok((await error.textContent()).includes(`${altKey} + F8`));
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), registered);
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.settings).shortcuts.bindings['task:water']), registered[1]);
  await water.click();
  await page.keyboard.press('Backspace');
  await page.locator('#shortcutEnabled').uncheck();
  await save.click();
  await page.waitForFunction(() => !JSON.parse(localStorage.settings).shortcuts.enabled);
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), []);
  assert.deepEqual(await page.evaluate(() => JSON.parse(localStorage.settings).shortcuts.bindings), { toggle: registered[0] });
  await pressGlobal(page);
  assert.equal(await page.evaluate(() => backend.paused), false);
});

test('a failed settings write restores the active global shortcuts', async t => {
  const page = await openMain(t, { shortcuts });
  await page.locator('#shortcutSettingsBtn').click();
  await page.locator('#shortcutEnabled').uncheck();
  await page.evaluate(() => { backend.writeFailed = true; });
  await page.locator('#shortcutSave').click();
  await page.locator('.shortcut-error').waitFor({ state: 'visible' });
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['control+alt+KeyP', 'control+alt+KeyW']);
  assert.deepEqual(await page.evaluate(() => JSON.parse(localStorage.settings).shortcuts), shortcuts);
});

test('global and individual pause are independent and disabled tasks release their keys', async t => {
  const page = await openMain(t, { shortcuts });
  await page.evaluate(() => {
    backend.timers = ['sit', 'water'].map(id => ({ id, remaining: 45, enabled: true, task_paused: false }));
  });
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['control+alt+KeyP', 'control+alt+KeyW']);
  await pressGlobal(page, 'task:water');
  await page.waitForFunction(() => backend.timers[1].task_paused);
  assert.match(await page.locator('.reminder-card[data-id="water"] .time-remaining').innerText(), /暂停/);
  await pressGlobal(page);
  await page.waitForFunction(() => backend.paused);
  await pressGlobal(page);
  await page.waitForFunction(() => !backend.paused);
  assert.deepEqual(await page.evaluate(() => backend.timers.map(t => t.task_paused)), [false, true]);
  await pressGlobal(page, 'task:water');
  await page.waitForFunction(() => !backend.timers[1].task_paused);
  await page.locator('[data-toggle-id="water"]').click();
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['control+alt+KeyP']);
  await page.locator('[data-toggle-id="water"]').click();
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['control+alt+KeyP', 'control+alt+KeyW']);
});

test('removing a custom task removes only its shortcut', async t => {
  const page = await openMain(t, {
    tasks: [{ id: 'custom', title: 'Walk', enabled: true, interval: 30, icon: 'bell' }],
    shortcuts: { enabled: true, bindings: { toggle: 'alt+KeyP', 'task:custom': 'alt+Digit1', 'task:missing': 'alt+Digit2' } },
  });
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['alt+KeyP', 'alt+Digit1']);
  await page.locator('.remove-btn[data-id="custom"]').click();
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['alt+KeyP']);
  assert.deepEqual(await page.evaluate(() => JSON.parse(localStorage.settings).shortcuts.bindings), { toggle: 'alt+KeyP' });
});

for (const method of ['button', 'shortcut']) {
  test(`break ${method} pauses without counting a completion or losing the next queued reminder`, async t => {
    const page = await openMain(t, method === 'shortcut' ? { shortcuts } : {});
    await startBreak(page);
    await page.evaluate(() => window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'eye' }));
    await page.clock.runFor(500);
    if (method === 'button') {
      assert.equal(await page.locator('.lock-actions kbd').count(), 0);
      await page.locator('#lockPauseBtn').click();
    } else {
      assert.equal(await page.locator('.lock-actions kbd').count(), 3);
      await pressGlobal(page);
    }
    await page.waitForFunction(() => !backend.session && backend.paused);
    await page.clock.runFor(1000);
    assert.equal(await page.evaluate(() => backend.session), null);
    assert.equal(await page.evaluate(() => localStorage.getItem('reminder_stats')), null);
    assert.deepEqual(await page.evaluate(() => backend.resets), []);
    await page.locator('#pauseBtn').click();
    await page.waitForFunction(() => !backend.paused && backend.session);
    assert.deepEqual(await page.evaluate(() => backend.session.taskIds), ['eye']);
  });
}

test('a pause requested while the break opens is applied once to that session', async t => {
  const page = await openMain(t, { shortcuts });
  await page.evaluate(() => {
    backend.waitForLock = new Promise(resolve => { backend.finishEntering = resolve; });
    window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'sit' });
  });
  await page.waitForFunction(() => backend.session);
  await pressGlobal(page);
  await page.evaluate(() => backend.finishEntering(1));
  await page.waitForFunction(() => !backend.session && backend.paused);
  await page.clock.fastForward(61_000);
  assert.deepEqual(await page.evaluate(() => backend.resets), []);
  assert.equal(await page.evaluate(() => backend.paused), true);
});

test('force rest blocks pause and early unlock, but snooze still follows the task settings', async t => {
  const page = await openMain(t, { shortcuts, lockScreenEnabled: true });
  await startBreak(page);
  assert.equal(await page.locator('#lockPauseBtn, #unlockBtn').count(), 0);
  await pressGlobal(page);
  await page.keyboard.press('Control+Alt+u', { delay: 10 });
  await page.clock.runFor(3500);
  assert.equal(await page.evaluate(() => backend.paused), false);
  await page.keyboard.press('Control+Alt+s');
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.snoozed), [
    { taskId: 'sit', minutes: 5 }, { taskId: 'water', minutes: 5 },
  ]);
  assert.deepEqual(await page.evaluate(() => backend.resets), []);
});

test('lock hotkeys respect snooze limit, hold time, release and window blur', async t => {
  const page = await openMain(t, { shortcuts, maxSnoozeCount: 0 });
  await startBreak(page, { remaining: 90 });
  assert.equal(await page.locator('#lockSnoozeBtn').count(), 0);
  await page.keyboard.press('Control+Alt+s');
  assert.deepEqual(await page.evaluate(() => backend.snoozed), []);
  await page.keyboard.down('Control');
  await page.keyboard.down('Alt');
  await page.keyboard.down('u');
  await page.clock.runFor(2900);
  await page.keyboard.up('u');
  await page.clock.runFor(200);
  await page.keyboard.down('u');
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  await page.clock.runFor(3100);
  assert.equal(await page.evaluate(() => !!backend.session), true);
  await page.keyboard.up('u');
  await page.keyboard.down('u');
  await page.clock.runFor(3100);
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.resets), ['sit']);
});

test('a break dismisses shortcut recording and still accepts the normal completion key', async t => {
  const page = await openMain(t, { shortcuts, autoUnlock: false, language: 'en-US' });
  await page.locator('#shortcutSettingsBtn').click();
  await page.locator('[data-action="unlock"]').click();
  await startBreak(page);
  assert.equal(await page.locator('#shortcutDialog[open]').count(), 0);
  await page.clock.fastForward(61_000);
  await page.keyboard.press('Control+Alt+s');
  assert.deepEqual(await page.evaluate(() => backend.snoozed), []);
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.resets), ['sit', 'water']);
});

test('export and import transfer tasks, bindings and preferences but preserve device-only settings', async t => {
  const page = await openMain(t, {
    shortcuts,
    idleThreshold: 600,
    updateProxyEnabled: true,
    updateProxyUrl: 'http://name:secret@127.0.0.1:8080',
    customSoundPath: 'C:/local.wav',
  });
  await page.locator('#exportConfig').click();
  const backup = await page.evaluate(() => JSON.parse(backend.exported));
  assert.equal(backup.format, 'health-reminder');
  assert.equal(backup.version, 1);
  assert.deepEqual(backup.settings.shortcuts, shortcuts);
  assert.equal(backup.settings.tasks.length, 3);
  for (const key of [
    'autoStart',
    'hideDockIcon',
    'customSoundPath',
    'lockScreenBgImage',
    'updateProxyUrl',
    'updateProxyEnabled',
  ]) {
    assert.ok(!Object.hasOwn(backup.settings, key), key);
  }
  const next = backup.settings;
  next.language = 'en-US';
  next.theme = 'dark';
  next.idleThreshold = 900;
  next.tasks.reverse();
  next.tasks[1].dailyTimes = ['10:30', '15:30'];
  next.tasks[1].scheduleType = 'daily';
  next.floatingWindowEnabled = false;
  next.lockFadeInMs = 750;
  next.updateProxyUrl = 'https://ignored.invalid/';
  next.autoStart = true;
  next.hideDockIcon = true;
  await page.evaluate(file => {
    backend.imported = '\uFEFF' + JSON.stringify(file);
    backend.approve = true;
  }, backup);
  await page.locator('#importConfig').click();
  await page.waitForFunction(() => backend.trayLanguage === 'en-US' && !backend.floatingVisible);
  const saved = await page.evaluate(() => JSON.parse(localStorage.settings));
  assert.deepEqual(
    saved.tasks.map(t => t.id),
    ['eye', 'water', 'sit']
  );
  assert.equal(saved.autoStart, false);
  assert.equal(saved.hideDockIcon, false);
  assert.equal(saved.customSoundPath, 'C:/local.wav');
  assert.match(saved.updateProxyUrl, /secret/);
  assert.equal(await page.locator('body').getAttribute('data-theme'), 'dark');
  assert.equal(await page.evaluate(() => backend.idleThreshold), 900);
  assert.equal(await page.locator('#lockFadeInMs').inputValue(), '0.75');
  assert.deepEqual(await page.evaluate(() => backend.tasks[1].daily_times), ['10:30', '15:30']);
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.equal(await page.locator('.reminder-card').first().getAttribute('data-id'), 'eye');
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), [
    shortcuts.bindings.toggle,
    shortcuts.bindings['task:water'],
  ]);
});

test('invalid imports, cancelled dialogs, hotkey conflicts and write failures preserve the previous configuration', async t => {
  const page = await openMain(t, { shortcuts });
  const before = await page.evaluate(() => localStorage.settings);
  const task = { id: 'sit', interval: 30, title: 'Sit', enabled: true };
  async function attempt(data, options = {}) {
    await page.evaluate(
      ({ data, options }) => {
        backend.imported = data;
        backend.approve = true;
        backend.prompt = null;
        Object.assign(backend, options);
      },
      { data, options }
    );
    await page.locator('#importConfig').click();
    assert.equal(await page.evaluate(() => localStorage.settings), before);
    assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['control+alt+KeyP', 'control+alt+KeyW']);
  }
  await attempt(null);
  for (const data of [
    '{',
    {},
    { format: 'health-reminder', version: 9, settings: { tasks: [task] } },
    { tasks: [task, task] },
    { tasks: [{ ...task, interval: -1 }] },
    { tasks: [{ ...task, id: '__proto__' }] },
    { tasks: [{ ...task, scheduleType: 'daily', dailyTimes: ['25:99'] }] },
    { tasks: [task], shortcuts: { enabled: true, bindings: { toggle: 'KeyA' } } },
    { tasks: [task], lockFadeOutMs: 99999999 },
  ]) {
    await attempt(typeof data === 'string' ? data : JSON.stringify(data));
    assert.equal(await page.evaluate(() => backend.prompt), null);
  }
  await attempt(JSON.stringify({ tasks: [task] }), { approve: false });
  assert.ok(await page.evaluate(() => backend.prompt));
  const config = JSON.stringify({ tasks: [task], shortcuts: { enabled: true, bindings: { toggle: 'alt+F8' } } });
  await attempt(config, { occupied: 'alt+F8' });
  await attempt(config, { occupied: null, writeFailed: true });
  await pressGlobal(page);
  assert.equal(await page.evaluate(() => backend.paused), true);
});

test('legacy settings are imported as data, including plain text task names and a zero snooze limit', async t => {
  const page = await openMain(t);
  const title = '<img src=x onerror=alert(1)>';
  await page.evaluate(title => {
    backend.imported = JSON.stringify({
      tasks: [{ id: 'custom', title, interval: 25, enabled: true }],
      maxSnoozeCount: 0,
    });
    backend.approve = true;
  }, title);
  await page.locator('#importConfig').click();
  await page.locator('.reminder-card[data-id="custom"]').waitFor();
  assert.equal(await page.locator('.reminder-card .title').textContent(), title);
  assert.equal(await page.locator('.reminder-card img').count(), 0);
  assert.equal(await page.locator('#maxSnoozeCountInput').inputValue(), '0');
  await page.evaluate(() => window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'custom' }));
  assert.equal(await page.locator('.lock-title').innerText(), title);
  assert.equal(await page.locator('.lock-title img').count(), 0);
});

test('press, repeat, release and hold choose exactly one action, preserving a paused timer', async t => {
  const page = await openMain(t, { shortcuts });
  const { toggle, 'task:water': water } = shortcuts.bindings;
  await page.evaluate(() => {
    backend.timers = [{ id: 'water', enabled: true, remaining: 10, task_paused: false }];
  });
  await keyEvent(page, toggle, true);
  await page.clock.runFor(2999);
  assert.equal(await page.evaluate(() => backend.paused), false);
  await keyEvent(page, toggle, false);
  assert.equal(await page.evaluate(() => backend.paused), true);
  await keyEvent(page, toggle, true);
  await page.clock.runFor(1500);
  await keyEvent(page, toggle, true);
  await page.clock.runFor(1500);
  assert.equal(await page.evaluate(() => backend.resetAllCount), 1);
  await page.clock.runFor(3000);
  await keyEvent(page, toggle, false);
  assert.equal(await page.evaluate(() => backend.resetAllCount), 1);
  assert.equal(await page.evaluate(() => backend.paused), true);
  await keyEvent(page, water, true);
  await page.clock.runFor(3001);
  await keyEvent(page, water, false);
  assert.deepEqual(await page.evaluate(() => backend.resets), ['water']);
  assert.equal(await page.evaluate(() => backend.timers[0].task_paused), false);
  assert.deepEqual(await page.evaluate(() => backend.notices), [
    '已暂停全部提醒',
    '已重置全部计时',
    '已重置 · 喝水提醒',
  ]);
});

test('window bindings toggle once per press and update the floating setting and tray labels', async t => {
  const bindings = { ...shortcuts.bindings, main: 'alt+F8', floating: 'shift+control+KeyF' };
  const page = await openMain(t, { shortcuts: { enabled: true, bindings }, language: 'en-US' });
  assert.deepEqual(await page.evaluate(() => backend.hints), {
    toggle: `Ctrl + ${altKey} + P`,
    main: `${altKey} + F8`,
    floating: 'Shift + Ctrl + F',
    'task:water': `Ctrl + ${altKey} + W`,
  });
  for (const key of [bindings.main, bindings.floating]) {
    await keyEvent(page, key, true);
    await keyEvent(page, key, true);
    await keyEvent(page, key, false);
  }
  assert.deepEqual(await page.evaluate(() => backend.notices), ['Main window hidden', 'Floating timer hidden']);
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.settings).floatingWindowEnabled), false);
  for (const key of [bindings.main, bindings.floating]) {
    await keyEvent(page, key, true);
    await keyEvent(page, key, false);
  }
  assert.deepEqual(await page.evaluate(() => backend.notices.slice(2)), [
    'Main window shown',
    'Floating timer shown',
  ]);
  assert.equal(await page.evaluate(() => backend.mainVisible && backend.floatingVisible), true);
});

test('the desktop notice stays for two seconds after the latest action and ignores stale events', async t => {
  const main = await openMain(t);
  const page = await main.context().newPage();
  await page.goto('/?mode=shortcut-notice');
  await page.waitForFunction(() => backend.noticeVisibility.length);
  await page.clock.runFor(1500);
  await page.evaluate(() => backend.emit('shortcut-notice', { serial: 2, text: '<new>' }));
  await page.evaluate(() => backend.emit('shortcut-notice', { serial: 1, text: 'Old' }));
  assert.equal(await page.locator('#app').innerText(), '<new>');
  await page.clock.runFor(1999);
  assert.deepEqual(await page.evaluate(() => backend.noticeVisibility.map(s => s.visible)), [true, true]);
  await page.clock.runFor(1);
  assert.deepEqual(await page.evaluate(() => backend.noticeVisibility.at(-1)), { serial: 2, visible: false });
});

test('dragging the task handle updates the main list, persistent order and tray input together', async t => {
  const page = await openMain(t);
  await page.setViewportSize({ width: 420, height: 720 });
  await page.locator('.reminder-cards').evaluate(el => el.scrollIntoView({ block: 'center' }));
  const grips = page.locator('.task-grip');
  const start = await grips.nth(0).boundingBox();
  const end = await grips.nth(2).boundingBox();
  await page.mouse.move(start.x + 10, start.y + 36);
  await page.mouse.down();
  await page.mouse.move(end.x + 10, end.y + 74, { steps: 5 });
  await page.clock.runFor(120);
  await page.mouse.up();
  const ids = () => page.evaluate(() => backend.tasks.map(t => t.id));
  assert.deepEqual(await ids(), ['water', 'eye', 'sit']);
  await grips.nth(1).press('ArrowUp');
  assert.deepEqual(await ids(), ['eye', 'water', 'sit']);
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.deepEqual(await ids(), ['eye', 'water', 'sit']);
  await page.locator('[data-toggle-id="water"]').click();
  assert.deepEqual(await page.evaluate(() => backend.tasks.filter(t => t.enabled).map(t => t.id)), ['eye', 'sit']);
});

test('independent fades run once on both monitors and never delay a stale session', async t => {
  const page = await openMain(t, { lockFadeInMs: 700, lockFadeOutMs: 1250, shortcuts });
  await startBreak(page);
  const task = await page.evaluate(() => backend.session.task);
  assert.equal(task.fade_in_ms, 700);
  assert.equal(task.fade_out_ms, 1250);
  const other = await page.context().newPage();
  await other.goto('/?mode=lock_slave&' + new URLSearchParams({ ...task, generation: 1 }));
  await other.locator('.lock-screen.show').waitFor();
  for (const view of [page, other]) {
    assert.equal(await view.locator('#app').evaluate(el => getComputedStyle(el).transitionDuration), '0.7s');
    assert.equal(await view.locator('.header').isVisible(), false);
  }
  await page.evaluate(() => backend.emit('lock-fade-out', 99));
  assert.equal(await other.locator('#app').evaluate(el => el.style.opacity), '1');
  await page.keyboard.press('Control+Alt+s');
  await other.waitForFunction(() => document.querySelector('#app').style.opacity === '0');
  await page.keyboard.press('Control+Alt+s');
  await page.clock.runFor(1249);
  assert.equal(await page.evaluate(() => !!backend.session), true);
  await page.clock.runFor(1);
  await page.waitForFunction(() => !backend.session);
  assert.equal(await page.evaluate(() => backend.snoozed.length), 2);
  assert.deepEqual(await page.evaluate(() => backend.notices), ['已推迟 5 分钟']);
  assert.equal(await page.locator('#app').evaluate(el => el.style.opacity), '');
});

test('a lock arriving during a hold cancels the old action and blocks window shortcuts', async t => {
  const bindings = { ...shortcuts.bindings, main: 'control+KeyM' };
  const page = await openMain(t, { shortcuts: { enabled: true, bindings }, lockScreenEnabled: true });
  await keyEvent(page, bindings.toggle, true);
  await startBreak(page);
  await page.clock.runFor(3200);
  await keyEvent(page, bindings.toggle, false);
  await keyEvent(page, bindings.main, true);
  await keyEvent(page, bindings.main, false);
  await pressGlobal(page);
  assert.equal(
    await page.evaluate(
      () => backend.mainVisible && !!backend.session && !backend.paused && !backend.resetAllCount
    ),
    true
  );
  assert.equal(await page.evaluate(() => backend.notices.at(-1)), '休息期间无法执行此操作');
});

test('a failed runtime apply rolls back the saved file, language and shortcut registrations', async t => {
  const page = await openMain(t, { shortcuts });
  await page.locator('#exportConfig').click();
  await page.evaluate(() => {
    const incoming = JSON.parse(backend.exported);
    incoming.settings.language = 'en-US';
    incoming.settings.idleThreshold = backend.invalidThreshold = 120;
    incoming.settings.shortcuts.bindings.toggle = 'alt+KeyD';
    backend.approve = true;
    backend.imported = JSON.stringify(incoming);
  });
  await page.locator('#importConfig').click();
  await page.locator('.toast-message.warning').waitFor();
  const state = await page.evaluate(() => ({
    settings: JSON.parse(localStorage.settings),
    lang: backend.trayLanguage,
    keys: backend.shortcuts,
  }));
  assert.equal(state.lang, 'zh-CN');
  assert.equal(state.settings.language, 'zh-CN');
  assert.equal(state.settings.idleThreshold, 300);
  assert.deepEqual(state.keys, ['control+alt+KeyP', 'control+alt+KeyW']);
});

test('fade controls persist independently and accept instant transitions', async t => {
  const page = await openMain(t);
  for (const [id, value] of [
    ['lockFadeInMs', '0'],
    ['lockFadeOutMs', '1.8'],
  ]) {
    await page.locator('#' + id).fill(value);
    await page.locator('#' + id).press('Tab');
  }
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.equal(await page.locator('#lockFadeOutMs').inputValue(), '1.8');
  await startBreak(page);
  assert.equal(await page.evaluate(() => backend.session.task.fade_in_ms), 0);
  assert.equal(await page.evaluate(() => backend.session.task.fade_out_ms), 1800);
  await page.clock.fastForward(61_000);
  await page.clock.runFor(1799);
  assert.ok(await page.evaluate(() => backend.session));
  await page.clock.runFor(1);
  await page.waitForFunction(() => !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.resets), ['sit', 'water']);
});

test('the lock overlay actually interpolates in and out and blocks clicks until hidden', async t => {
  const page = await openMain(t, { lockFadeInMs: 2000, lockFadeOutMs: 3000 });
  await startBreak(page);
  async function halfOpacity() {
    return page.locator('#app').evaluate(root => {
      const animation = root.getAnimations().find(a => a.transitionProperty === 'opacity');
      if (!animation) return -1;
      animation.pause();
      animation.currentTime = animation.effect.getComputedTiming().duration / 2;
      const opacity = Number(getComputedStyle(root).opacity);
      animation.finish();
      return opacity;
    });
  }
  assert.ok(Math.abs((await halfOpacity()) - 0.5) < 0.05);
  await page.locator('#lockPauseBtn').click();
  assert.ok(Math.abs((await halfOpacity()) - 0.5) < 0.05);
  await page.keyboard.press('Enter');
  assert.ok(await page.evaluate(() => !!backend.session));
  await page.clock.runFor(3000);
  await page.waitForFunction(() => backend.paused && !backend.session);
  assert.deepEqual(await page.evaluate(() => backend.resets), []);
  assert.equal(await page.locator('body').evaluate(el => el.classList.contains('resting')), false);
});

test('release after holding for a reset is ignored when a task is disabled mid-press', async t => {
  const page = await openMain(t, { shortcuts });
  await keyEvent(page, shortcuts.bindings['task:water'], true);
  await page.locator('[data-toggle-id="water"]').click();
  await page.clock.runFor(3200);
  await keyEvent(page, shortcuts.bindings['task:water'], false);
  assert.deepEqual(await page.evaluate(() => backend.resets), []);
  assert.deepEqual(await page.evaluate(() => backend.notices), []);
  assert.deepEqual(await page.evaluate(() => backend.hints), { toggle: `Ctrl + ${altKey} + P` });
});

test('shortcuts for both windows can be recorded and cleared in the editor', async t => {
  const page = await openMain(t);
  await page.locator('#shortcutSettingsBtn').click();
  await page.locator('#shortcutEnabled').check();
  await page.locator('[data-action="main"]').click();
  await page.keyboard.press('Alt+F8');
  await page.locator('[data-action="floating"]').click();
  await page.keyboard.press('Control+Shift+f');
  await page.locator('#shortcutSave').click();
  await page.waitForFunction(() => backend.shortcuts.length === 2);
  assert.deepEqual(await page.evaluate(() => backend.shortcuts), ['alt+F8', 'shift+control+KeyF']);
  await page.locator('#shortcutSettingsBtn').click();
  await page.locator('[data-action="main"]').click();
  await page.keyboard.press('Delete');
  await page.locator('#shortcutSave').click();
  await page.waitForFunction(() => backend.shortcuts.length === 1);
  assert.deepEqual(await page.evaluate(() => backend.hints), { floating: 'Shift + Ctrl + F' });
});

test('rapid taps observe the previous pause even when the first OS call is delayed', async t => {
  const page = await openMain(t, { shortcuts });
  await page.evaluate(() => {
    backend.pauseBlocked = new Promise(resolve => {
      backend.unblock = resolve;
    });
  });
  await pressGlobal(page);
  await pressGlobal(page);
  assert.deepEqual(await page.evaluate(() => backend.notices), []);
  await page.evaluate(() => backend.unblock());
  await page.waitForFunction(() => backend.notices.length === 2);
  assert.equal(await page.evaluate(() => backend.paused), false);
  assert.deepEqual(await page.evaluate(() => backend.notices), ['已暂停全部提醒', '已继续全部提醒']);
});

test('if a reorder cannot be saved, cards and tray keep their original order', async t => {
  const page = await openMain(t);
  await page.evaluate(() => {
    backend.writeFailed = true;
  });
  await page.locator('.task-grip').first().press('ArrowDown');
  await page.locator('.toast-message.warning').waitFor();
  assert.deepEqual(await page.locator('.reminder-card').evaluateAll(rows => rows.map(el => el.dataset.id)), [
    'sit',
    'water',
    'eye',
  ]);
  assert.deepEqual(await page.evaluate(() => backend.tasks.map(task => task.id)), ['sit', 'water', 'eye']);
});

test('a stalled merge lookup cannot block the triggering reminder', async t => {
  const page = await openMain(t);
  await page.evaluate(() => {
    backend.timers = new Promise(() => {});
    window.__HEALTH_REMINDER_HANDLE_TRIGGER__({ id: 'sit' });
  });
  await page.clock.runFor(1000);
  assert.deepEqual(await page.evaluate(() => backend.session.taskIds), ['sit']);
});

test('English break units stay localized on both screens', async t => {
  const main = await openMain(t, { language: 'en-US' });
  await startBreak(main, { remaining: 120 });
  const task = await main.evaluate(() => backend.session.task);
  assert.equal(task.language, 'en-US');
  const secondary = await main.context().newPage();
  await secondary.goto('/?mode=lock_slave&' + new URLSearchParams(task));
  for (const page of [main, secondary]) {
    assert.equal(await page.locator('.lock-unit').innerText(), 'min');
  }
  await main.clock.fastForward(2000);
  for (const page of [main, secondary]) {
    assert.equal(await page.locator('.lock-unit').innerText(), 'sec');
  }
});

test('floating size and task survive edge auto-hide and a main-window preference change', async t => {
  const main = await openMain(t, { floatingWindowAutoHide: true });
  const floating = await main.context().newPage();
  await floating.goto('/?mode=floating');
  await floating.clock.runFor(600);
  await floating.waitForFunction(() => backend.ready);
  await floating.clock.fastForward(500);
  await floating.evaluate(() => {
    backend.position.x = 1024 - backend.size.width;
    return backend.emit('tauri://move', backend.position);
  });
  await floating.clock.runFor(1300);
  assert.equal(await floating.evaluate(() => backend.position.x), 1024 - 18);
  await floating.evaluate(() => { backend.cursor.x = 1020; });
  await floating.clock.runFor(650);
  assert.equal(await floating.evaluate(() => backend.position.x), 1024 - 260);
  await floating.evaluate(() => backend.emit('tauri://resize', { width: 330, height: 99 }));
  await floating.clock.fastForward(300);
  await main.waitForFunction(() => document.querySelector('#floatingWidthInput').value === '330');
  await floating.locator('#floatingTaskCycleBtn').click();
  await floating.locator('[data-task-id="eye"]').click();
  await main.waitForFunction(() => JSON.parse(localStorage.settings).floatingSelectedTaskId === 'eye');
  await main.locator('#soundToggle').click();
  await main.waitForFunction(() => JSON.parse(localStorage.settings).soundEnabled === false);
  const saved = await main.evaluate(() => JSON.parse(localStorage.settings));
  assert.equal(saved.floatingWindowWidth, 330);
  assert.equal(saved.floatingWindowFontScale, 113);
  assert.equal(saved.floatingSelectedTaskId, 'eye');
  await main.reload();
  await main.waitForFunction(() => backend.ready);
  assert.equal(await main.locator('#floatingWidthInput').inputValue(), '330');
  assert.equal(await main.locator('#floatingFontScaleInput').inputValue(), '113');
});

test('hide Dock icon toggle applies immediately, survives reload and rolls back failures cleanly', async t => {
  const page = await openMain(t, {}, { macOS: true });
  const toggle = page.locator('#dockIconToggle');
  await toggle.waitFor();
  assert.equal(await toggle.evaluate(el => el.classList.contains('active')), false);
  await page.evaluate(() => { backend.dockCalls = []; });

  await toggle.click();
  await page.waitForFunction(() => JSON.parse(localStorage.settings).hideDockIcon === true);
  assert.equal(await toggle.evaluate(el => el.classList.contains('active')), true);
  assert.deepEqual(await page.evaluate(() => backend.dockCalls), [true]);
  assert.equal(await page.evaluate(() => backend.mainHideCount), 0);
  await page.locator('.toast-message.success').waitFor();

  // Write failure must restore both the previous setting and the native policy.
  await page.evaluate(() => { backend.writeFailed = true; });
  await toggle.click();
  await page.locator('.toast-message.warning').waitFor();
  await page.waitForFunction(() => backend.dockCalls.length === 3);
  assert.deepEqual(await page.evaluate(() => backend.dockCalls), [true, false, true]);
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.settings).hideDockIcon), true);
  assert.equal(await toggle.evaluate(el => el.classList.contains('active')), true);

  await page.evaluate(() => { backend.writeFailed = false; });
  await toggle.click();
  await page.waitForFunction(() => JSON.parse(localStorage.settings).hideDockIcon === false);
  assert.equal(await toggle.evaluate(el => el.classList.contains('active')), false);

  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.equal(await page.locator('#dockIconToggle').evaluate(el => el.classList.contains('active')), false);

});

test('only macOS offers Dock settings, including on silent startup', async t => {
  const persisted = await openMain(t, { hideDockIcon: true }, { macOS: true, silent: true });
  assert.equal(await persisted.locator('#dockIconToggle').evaluate(el => el.classList.contains('active')), true);
  assert.deepEqual(await persisted.evaluate(() => backend.dockCalls), [true]);
  assert.equal(await persisted.evaluate(() => backend.mainVisible), false);
  const malformed = await openMain(t, { hideDockIcon: 'true' }, { macOS: true });
  assert.equal(await malformed.locator('#dockIconToggle').evaluate(el => el.classList.contains('active')), false);
  assert.deepEqual(await malformed.evaluate(() => backend.dockCalls), [false]);

  const unsupported = await openMain(t, { hideDockIcon: true });
  assert.equal(await unsupported.locator('#dockIconToggle').count(), 0);
  assert.deepEqual(await unsupported.evaluate(() => backend.dockCalls), []);
});

test('a rejected Dock change never persists a false success', async t => {
  const page = await openMain(t, { language: 'en-US', hideDockIcon: false }, { macOS: true });
  const toggle = page.getByRole('switch', { name: 'Hide Dock Icon' });
  await page.evaluate(() => { backend.dockFailed = true; });
  await toggle.click();
  await page.locator('.toast-message.warning').waitFor();
  assert.match(await page.locator('.toast-message.warning').innerText(), /Dock/);
  assert.equal(await toggle.getAttribute('aria-checked'), 'false');
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.settings).hideDockIcon), false);
  assert.equal(await page.locator('.toast-message.success').count(), 0);
  assert.equal(await toggle.isEnabled(), true);
});

test('rapid Dock clicks cannot race the native update or the saved setting', async t => {
  const page = await openMain(t, {}, { macOS: true });
  await page.evaluate(() => {
    backend.dockBlocked = new Promise(resolve => { backend.finishDock = resolve; });
    document.getElementById('dockIconToggle').click();
    document.getElementById('dockIconToggle').click();
  });
  assert.equal(await page.locator('#dockIconToggle').isDisabled(), true);
  assert.deepEqual(await page.evaluate(() => backend.dockCalls), [false, true]);
  await page.evaluate(() => backend.finishDock());
  await page.waitForFunction(() => JSON.parse(localStorage.settings).hideDockIcon === true);
  await page.reload();
  await page.waitForFunction(() => backend.ready);
  assert.equal(await page.locator('#dockIconToggle').getAttribute('aria-checked'), 'true');
  assert.deepEqual(await page.evaluate(() => backend.dockCalls), [true]);
});

test('an import cannot unhide a Dock icon on a Mac that keeps it hidden', async t => {
  const page = await openMain(t, { hideDockIcon: true }, { macOS: true });
  await page.locator('#exportConfig').click();
  const backup = await page.evaluate(() => JSON.parse(backend.exported));
  assert.ok(!Object.hasOwn(backup.settings, 'hideDockIcon'));
  backup.settings.hideDockIcon = false;
  backup.settings.language = 'en-US';
  await page.evaluate(file => {
    backend.approve = true;
    backend.imported = JSON.stringify(file);
  }, backup);
  await page.locator('#importConfig').click();
  await page.waitForFunction(() => backend.trayLanguage === 'en-US');
  assert.equal(await page.locator('#dockIconToggle').getAttribute('aria-checked'), 'true');
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.settings).hideDockIcon), true);
  assert.deepEqual(await page.evaluate(() => backend.dockCalls), [true]);
});

async function checkBreakViewport(page) {
  await page.locator('.lock-screen.show').waitFor();
  const during = await page.evaluate(() => {
    window.scrollTo(200, 500);
    const rect = document.querySelector('.lock-screen').getBoundingClientRect();
    return {
      overflowY: getComputedStyle(document.body).overflowY,
      scrollX, scrollY,
      scrollWidth: document.scrollingElement.scrollWidth,
      scrollHeight: document.scrollingElement.scrollHeight,
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
      left: rect.left,
      right: rect.right,
      top: rect.top,
      bottom: rect.bottom,
    };
  });
  assert.equal(during.overflowY, 'hidden');
  assert.deepEqual([during.scrollX, during.scrollY], [0, 0]);
  assert.ok(during.scrollWidth <= during.innerWidth);
  assert.ok(during.scrollHeight <= during.innerHeight, `document overflows viewport: ${during.scrollHeight} > ${during.innerHeight}`);
  assert.deepEqual([during.left, during.top, during.right, during.bottom], [0, 0, during.innerWidth, during.innerHeight]);
}

test('a break covers both displays and restores a scrollable dashboard on snooze and timeout', async t => {
  const page = await openMain(t, {}, { macOS: true });
  await page.setViewportSize({ width: 420, height: 720 });
  await page.evaluate(() => window.scrollTo(0, 500));
  assert.ok(await page.evaluate(() => scrollY > 0));
  await startBreak(page);
  await checkBreakViewport(page);
  await page.setViewportSize({ width: 1920, height: 1080 });
  await checkBreakViewport(page);
  const task = await page.evaluate(() => backend.session.task);
  const other = await page.context().newPage();
  await other.setViewportSize({ width: 1280, height: 720 });
  await other.goto('/?mode=lock_slave&' + new URLSearchParams({ ...task, generation: 1 }));
  await checkBreakViewport(other);
  await other.close();
  await page.locator('#lockSnoozeBtn').click();
  await page.waitForFunction(() => !document.body.classList.contains('resting'));
  assert.ok(await page.locator('.header').isVisible());
  await page.clock.fastForward(300_000);
  await startBreak(page);
  await checkBreakViewport(page);
  await page.clock.fastForward(61_000);
  await page.waitForFunction(() => !document.body.classList.contains('resting'));
  await page.setViewportSize({ width: 420, height: 720 });
  assert.ok(await page.locator('.header').isVisible());
  assert.equal(await page.locator('.lock-screen.show').count(), 0);
  await page.evaluate(() => window.scrollTo(0, 500));
  assert.ok(await page.evaluate(() => scrollY > 0));
});
