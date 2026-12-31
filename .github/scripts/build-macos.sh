#!/usr/bin/env bash
set -euo pipefail

target=${1:?Expected a macOS Rust target}
case "$target" in
  aarch64-apple-darwin) arch=arm64; suffix=aarch64 ;;
  x86_64-apple-darwin)  arch=x86_64; suffix=x64 ;;
  *) echo "Unsupported macOS target: $target" >&2; exit 1 ;;
esac

# Tauri distinguishes an unset variable from an empty string. Let Tauri
# derive the identity from a P12 when only a certificate is configured.
if [[ -z ${APPLE_CERTIFICATE:-} ]]; then
  unset APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD
  if [[ -z ${APPLE_SIGNING_IDENTITY:-} ]]; then
    export APPLE_SIGNING_IDENTITY=-
  fi
elif [[ -z ${APPLE_SIGNING_IDENTITY:-} ]]; then
  unset APPLE_SIGNING_IDENTITY
fi

# Tauri distinguishes an unset variable from an empty string for updater keys too.
if [[ -z ${TAURI_SIGNING_PRIVATE_KEY:-} ]]; then
  unset TAURI_SIGNING_PRIVATE_KEY
fi
if [[ -z ${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-} ]]; then
  unset TAURI_SIGNING_PRIVATE_KEY_PASSWORD
fi

version=$(node -p "require('./package.json').version")
dmg="src-tauri/target/$target/release/bundle/dmg/health-reminder_${version}_${suffix}.dmg"
updater_dir="src-tauri/target/$target/release/bundle/macos"
# Both macOS architectures produce the same default archive name, so copy the
# updater bundle to a versioned, architecture-specific name before uploading.
updater="$updater_dir/health-reminder_${version}_${suffix}.app.tar.gz"
updater_sig="$updater.sig"
npm run tauri -- build --ci --target "$target" --bundles dmg,app

# Inspect the copy users will actually drag into Applications. A linker-only
# signature on the Mach-O executable does not seal the bundle resources.
mount=$(mktemp -d)
cleanup() {
  hdiutil detach "$mount" -quiet || true
  rmdir "$mount" 2>/dev/null || true
}
trap cleanup EXIT
hdiutil attach "$dmg" -readonly -nobrowse -noautoopen -mountpoint "$mount"
app="$mount/health-reminder.app"
lipo "$app/Contents/MacOS/health-reminder" -verify_arch "$arch"
[[ $(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist") == "$version" ]]
codesign --verify --deep --strict --verbose=2 "$app"
test -s "$app/Contents/_CodeSignature/CodeResources"
details=$(codesign --display --verbose=4 "$app" 2>&1)
printf '%s\n' "$details"
if grep -Eq 'linker-signed|Info.plist=not bound|Sealed Resources=none' <<<"$details"; then
  echo 'Incomplete macOS application bundle signature' >&2
  exit 1
fi
echo "Verified macOS bundle $version ($arch)"
# Verify the update archive users will install in place, not just the DMG copy.
test -s "$updater_dir/health-reminder.app.tar.gz"
test -s "$updater_dir/health-reminder.app.tar.gz.sig"
cp "$updater_dir/health-reminder.app.tar.gz" "$updater"
cp "$updater_dir/health-reminder.app.tar.gz.sig" "$updater_sig"

updater_extract=$(mktemp -d)
tar -xzf "$updater" -C "$updater_extract"
updater_app=$(find "$updater_extract" -maxdepth 3 -name '*.app' -type d -print -quit)
if [[ -z "$updater_app" ]]; then
  echo "No .app bundle found in updater archive" >&2
  exit 1
fi
lipo "$updater_app/Contents/MacOS/health-reminder" -verify_arch "$arch"
[[ $(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$updater_app/Contents/Info.plist") == "$version" ]]
codesign --verify --deep --strict --verbose=2 "$updater_app"
test -s "$updater_app/Contents/_CodeSignature/CodeResources"
rm -rf "$updater_extract"
echo "Verified macOS updater archive $updater"

if [[ -n ${GITHUB_OUTPUT:-} ]]; then
  echo "dmg=$dmg" >> "$GITHUB_OUTPUT"
  echo "updater=$updater" >> "$GITHUB_OUTPUT"
  echo "updater_sig=$updater_sig" >> "$GITHUB_OUTPUT"
fi
