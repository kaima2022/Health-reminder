import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';

// Run with node --test tests/updater-manifest.test.js on a host with minisign.
test('the release manifest serves both Macs and preserves all Windows and Linux targets', t => {
  const cwd = mkdtempSync(join(tmpdir(), 'health-reminder-release-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true }));
  const env = { ...process.env, GITHUB_REPOSITORY: 'example/reminder', GITHUB_REF_NAME: 'v1.2.3' };
  delete env.TAURI_SIGNING_PRIVATE_KEY;
  delete env.TAURI_SIGNING_PRIVATE_KEY_PATH;
  delete env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD;
  const cli = resolve('node_modules/@tauri-apps/cli/tauri.js');
  const signer = (...args) => execFileSync(process.execPath, [cli, 'signer', ...args], { cwd, env });
  signer('generate', '--ci', '-w', 'test.key', '-p', 'ci-only');
  const pubkey = readFileSync(join(cwd, 'test.key.pub'), 'utf8').trim();
  mkdirSync(join(cwd, 'src-tauri'));
  writeFileSync(join(cwd, 'package.json'), JSON.stringify({ version: '1.2.3' }));
  writeFileSync(join(cwd, 'src-tauri/tauri.conf.json'), JSON.stringify({
    version: '1.2.3', productName: 'health-reminder', plugins: { updater: { pubkey } },
  }));
  const files = {
    'windows-x86_64': 'x64-setup.exe',
    'windows-x86_64-nsis': 'x64-setup.exe',
    'linux-x86_64': 'amd64.AppImage',
    'linux-x86_64-appimage': 'amd64.AppImage',
    'linux-x86_64-deb': 'amd64.deb',
    'darwin-aarch64': 'aarch64.app.tar.gz',
    'darwin-aarch64-app': 'aarch64.app.tar.gz',
    'darwin-x86_64': 'x64.app.tar.gz',
    'darwin-x86_64-app': 'x64.app.tar.gz',
  };
  const filename = suffix => `health-reminder_1.2.3_${suffix}`;
  const asset = suffix => join(cwd, filename(suffix));
  for (const suffix of new Set(Object.values(files))) {
    writeFileSync(asset(suffix), suffix);
    signer('sign', '-f', 'test.key', '-p', 'ci-only', filename(suffix));
  }
  for (const suffix of ['aarch64.dmg', 'x64.dmg']) writeFileSync(asset(suffix), suffix);

  const output = join(cwd, 'latest.json');
  const run = () => spawnSync(process.execPath, [resolve('.github/scripts/updater-manifest.mjs'), cwd],
    { cwd, env, encoding: 'utf8' });
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  const manifest = JSON.parse(readFileSync(output));
  assert.equal(manifest.version, '1.2.3');
  assert.ok(Number.isFinite(Date.parse(manifest.pub_date)));
  assert.deepEqual(Object.keys(manifest.platforms).sort(), Object.keys(files).sort());
  for (const [platform, suffix] of Object.entries(files)) {
    assert.deepEqual(manifest.platforms[platform], {
      url: `https://github.com/example/reminder/releases/download/v1.2.3/${filename(suffix)}`,
      signature: readFileSync(asset(suffix + '.sig'), 'utf8').trim(),
    });
  }
  rmSync(output);
  const mustReject = reason => {
    assert.notEqual(run().status, 0, reason);
    assert.equal(existsSync(output), false, reason);
  };
  env.GITHUB_REF_NAME = 'v1.2.4';
  mustReject('wrong tag');
  env.GITHUB_REF_NAME = 'v1.2.3';
  for (const [suffix, replacement] of [
    ['aarch64.app.tar.gz', null],
    ['x64.app.tar.gz.sig', ''],
    ['aarch64.app.tar.gz.sig', '!' + readFileSync(asset('aarch64.app.tar.gz.sig'), 'utf8')],
    ['x64.app.tar.gz.sig', readFileSync(asset('aarch64.app.tar.gz.sig'))],
    ['aarch64.app.tar.gz', 'modified'],
    ['x64.dmg', null],
    ['amd64.deb.sig', null],
    ['x64-setup.exe', 'modified'],
  ]) {
    const original = readFileSync(asset(suffix));
    if (replacement === null) rmSync(asset(suffix));
    else writeFileSync(asset(suffix), replacement);
    mustReject(suffix);
    writeFileSync(asset(suffix), original);
  }
});
