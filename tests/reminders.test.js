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
