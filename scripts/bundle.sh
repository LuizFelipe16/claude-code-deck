#!/usr/bin/env bash
# Assemble a macOS .app bundle for the claude-deck desktop GUI.
#
# Usage: scripts/bundle.sh [output-dir]
# Builds the release binary and packages it as <output-dir>/claude-deck.app
# (default output-dir: dist/). No external tooling required.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/dist}"
APP="$OUT/claude-deck.app"
VERSION="$(grep -m1 '^version' "$ROOT/Cargo.toml" | cut -d'"' -f2)"

cargo build --release --bin claude-deck-gui

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/release/claude-deck-gui" "$APP/Contents/MacOS/claude-deck-gui"
cp "$ROOT/assets/claude-deck.icns" "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>claude-deck</string>
  <key>CFBundleDisplayName</key><string>claude-deck</string>
  <key>CFBundleIdentifier</key><string>co.codeleap.claude-deck</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>claude-deck-gui</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>claude-deck uses the microphone to transcribe dictated prompts on-device.</string>
  <key>NSSpeechRecognitionUsageDescription</key><string>claude-deck uses on-device speech recognition to transcribe dictated prompts.</string>
</dict>
</plist>
PLIST

# Ad-hoc code sign so macOS lets the app post native notifications with its
# own icon (no Apple account needed; valid for local use only).
codesign --force --deep -s - "$APP" 2>/dev/null && echo "ad-hoc signed"

# Register with LaunchServices so the bundle id resolves to this icon.
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
[ -x "$LSREGISTER" ] && "$LSREGISTER" -f "$APP" && echo "registered with LaunchServices"

echo "built $APP (v${VERSION})"
