import { execFileSync } from 'node:child_process';
import { readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

// Build once, after all four runners have finished uploading to the draft.
// A platform's default entry and its installer-specific alias share one asset.
const targets = [
  ['x64-setup.exe', 'windows-x86_64', 'windows-x86_64-nsis'],
  ['amd64.AppImage', 'linux-x86_64', 'linux-x86_64-appimage'],
  ['amd64.deb', 'linux-x86_64-deb'],
  ['aarch64.app.tar.gz', 'darwin-aarch64', 'darwin-aarch64-app'],
  ['x64.app.tar.gz', 'darwin-x86_64', 'darwin-x86_64-app'],
];

const dir = process.argv[2];
const { GITHUB_REPOSITORY: repo, GITHUB_REF_NAME: tag } = process.env;
const config = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
const { version, productName } = config;
const packageVersion = JSON.parse(readFileSync('package.json', 'utf8')).version;
if (!dir || !repo || tag !== `v${version}` || version !== packageVersion) {
  throw new Error('Expected an asset directory, GitHub repository and matching release versions');
}

function asset(suffix) {
  const path = join(dir, `${productName}_${version}_${suffix}`);
  const stat = statSync(path);
  if (!stat.isFile() || !stat.size) throw new Error(`Missing or empty release asset: ${path}`);
  return path;
}

// Node accepts stray characters in base64 that the updater will reject.
function decode(value) {
  const bytes = Buffer.from(value, 'base64');
  if (!bytes.length || bytes.toString('base64') !== value) throw new Error('Invalid Tauri base64 data');
  return bytes;
}

asset('aarch64.dmg');
asset('x64.dmg');
const key = join(dir, 'updater.pub');
writeFileSync(key, decode(config.plugins.updater.pubkey));
const platforms = {};
for (const [suffix, ...names] of targets) {
  const file = asset(suffix);
  const signature = readFileSync(asset(suffix + '.sig'), 'utf8').trim();
  // Tauri wraps both the minisign public key and the detached signature in base64.
  const detached = file + '.minisig';
  writeFileSync(detached, decode(signature));
  execFileSync('minisign', ['-V', '-m', file, '-p', key, '-x', detached], { stdio: 'inherit' });
  const url = `https://github.com/${repo}/releases/download/${tag}/${productName}_${version}_${suffix}`;
  for (const name of names) platforms[name] = { url, signature };
}

const manifest = { version, notes: '', pub_date: new Date().toISOString(), platforms };
writeFileSync(join(dir, 'latest.json'), JSON.stringify(manifest, null, 2) + '\n');
console.log('Verified update targets:', Object.keys(platforms).join(', '));
