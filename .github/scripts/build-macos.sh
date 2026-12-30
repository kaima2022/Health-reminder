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

version=$(node -p "require('./package.json').version")
dmg="src-tauri/target/$target/release/bundle/dmg/health-reminder_${version}_${suffix}.dmg"
npm run tauri -- build --ci --target "$target" --bundles dmg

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
if [[ -n ${GITHUB_OUTPUT:-} ]]; then
  echo "dmg=$dmg" >> "$GITHUB_OUTPUT"
fi
