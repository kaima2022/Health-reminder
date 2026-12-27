import assert from 'node:assert/strict';
import { after, before, test } from 'node:test';
import { chromium } from 'playwright';
import { build } from 'vite';

let browser;
const assets = new Map();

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

async function openMain(t, options = {}) {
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
  }, { floatingWindowEnabled: true, advancedSettingsOpen: true, ...options });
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
  await page.evaluate(key => backend.emit('global-shortcut', key), shortcuts.bindings[action]);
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
  assert.equal(await toggle.innerText(), 'Ctrl + Alt + P');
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
  assert.match(await error.textContent(), /Alt \+ F8/);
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
