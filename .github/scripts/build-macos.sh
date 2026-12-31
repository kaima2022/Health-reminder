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

# Verification builds supply a disposable key. Never silently skip update signing.
: "${TAURI_SIGNING_PRIVATE_KEY:?Missing Tauri updater signing key}"

version=$(node -p "require('./package.json').version")
dmg="src-tauri/target/$target/release/bundle/dmg/health-reminder_${version}_${suffix}.dmg"
updater_dir="src-tauri/target/$target/release/bundle/macos"
# Both macOS architectures produce the same default archive name, so copy the
# updater bundle to a versioned, architecture-specific name before uploading.
updater="$updater_dir/health-reminder_${version}_${suffix}.app.tar.gz"
archive="$updater_dir/health-reminder.app.tar.gz"
npm run tauri -- build --ci --target "$target" --bundles app,dmg
test -s "$archive"
test -s "$archive.sig"
cp "$archive" "$updater"
cp "$archive.sig" "$updater.sig"

# A linker-only signature does not seal the bundle resources. Check both
# distribution formats, including the exact root expected by Tauri's updater.
verify_app() {
  local app=$1 details
  lipo "$app/Contents/MacOS/health-reminder" -verify_arch "$arch"
  [[ $(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist") == "$version" ]]
  codesign --verify --deep --strict --verbose=2 "$app"
  test -s "$app/Contents/_CodeSignature/CodeResources"
  details=$(codesign --display --verbose=4 "$app" 2>&1)
  printf '%s\n' "$details"
  if grep -Eq 'linker-signed|Info.plist=not bound|Sealed Resources=none' <<<"$details"; then
    echo "Incomplete macOS application bundle signature: $app" >&2
    exit 1
  fi
}

mount=$(mktemp -d)
updater_extract=$(mktemp -d)
cleanup() {
  hdiutil detach "$mount" -quiet || true
  rmdir "$mount" 2>/dev/null || true
  rm -rf "$updater_extract"
}
trap cleanup EXIT
hdiutil attach "$dmg" -readonly -nobrowse -noautoopen -mountpoint "$mount"
verify_app "$mount/health-reminder.app"
tar -xzf "$updater" -C "$updater_extract"
verify_app "$updater_extract/health-reminder.app"
cmp "$mount/health-reminder.app/Contents/MacOS/health-reminder" \
    "$updater_extract/health-reminder.app/Contents/MacOS/health-reminder"
echo "Verified macOS DMG and updater archive $version ($arch)"

if [[ -n ${GITHUB_OUTPUT:-} ]]; then
  echo "dmg=$dmg" >> "$GITHUB_OUTPUT"
  echo "updater=$updater" >> "$GITHUB_OUTPUT"
fi
