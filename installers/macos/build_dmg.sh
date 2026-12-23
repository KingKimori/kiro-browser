#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
APP_NAME="Kiro.app"
VOL_NAME="Kiro Web Browser"
DMG_NAME="Kiro-v1.2-macOS.dmg"

if [[ "${1:-}" == "--test" ]]; then
  APP_NAME="Kiro Test.app"
  VOL_NAME="Kiro Test Browser"
  DMG_NAME="Kiro-Test-v1.2-macOS.dmg"
fi

APP_PATH="$ROOT_DIR/$APP_NAME"
OUT_DIR="$ROOT_DIR/installers/macos"
BG_IMG="$OUT_DIR/dmg_background.png"
DMG_PATH="$OUT_DIR/$DMG_NAME"
RW_DMG="$(mktemp -u /tmp/kiro_dmg_rw.XXXXXX).dmg"
STAGE_DIR="$(mktemp -d /tmp/kiro_dmg_stage.XXXXXX)"
MOUNT_DIR=""

cleanup() {
  if [[ -n "$MOUNT_DIR" && -d "$MOUNT_DIR" ]]; then
    hdiutil detach "$MOUNT_DIR" -force >/dev/null 2>&1 || true
  fi
  rm -rf "$STAGE_DIR" "$RW_DMG"
}
trap cleanup EXIT

if [[ ! -d "$APP_PATH" ]]; then
  echo "Error: $APP_PATH not found. Build and package $APP_NAME first." >&2
  exit 1
fi

# Verify app bundle signature before packaging (macOS includes WKWebView natively — no extra runtime download needed)
if [[ -f "$APP_PATH/Contents/MacOS/kiro" ]]; then
  codesign --verify --deep --strict "$APP_PATH" 2>/dev/null || codesign --force --deep --sign - "$APP_PATH"
fi

mkdir -p "$OUT_DIR"
rm -f "$DMG_PATH" "$RW_DMG"

echo "Staging $APP_NAME..."
cp -R "$APP_PATH" "$STAGE_DIR/$APP_NAME"
ln -s /Applications "$STAGE_DIR/Applications"

mkdir -p "$STAGE_DIR/.background"
if [[ -f "$BG_IMG" ]]; then
  cp "$BG_IMG" "$STAGE_DIR/.background/dmg_background.png"
fi

if [[ -f "$APP_PATH/Contents/Resources/Kiro.icns" ]]; then
  cp "$APP_PATH/Contents/Resources/Kiro.icns" "$STAGE_DIR/.VolumeIcon.icns"
elif [[ -f "$APP_PATH/Contents/Resources/KiroTest.icns" ]]; then
  cp "$APP_PATH/Contents/Resources/KiroTest.icns" "$STAGE_DIR/.VolumeIcon.icns"
else
  FIRST_ICNS="$(find "$APP_PATH/Contents/Resources" -maxdepth 1 -name '*.icns' 2>/dev/null | head -n 1 || true)"
  if [[ -n "$FIRST_ICNS" && -f "$FIRST_ICNS" ]]; then
    cp "$FIRST_ICNS" "$STAGE_DIR/.VolumeIcon.icns"
  fi
fi

# Calculate size (app size + 35 MB headroom)
APP_MB=$(du -sm "$APP_PATH" | awk '{print $1}')
DMG_MB=$((APP_MB + 35))

echo "Creating styled read-write DMG (${DMG_MB} MB)..."
hdiutil create \
  -volname "$VOL_NAME" \
  -srcfolder "$STAGE_DIR" \
  -ov \
  -size "${DMG_MB}m" \
  -format UDRW \
  "$RW_DMG"

# Detach any previously mounted volume with the same name so Finder never styles the wrong disk
for old_vol in "/Volumes/$VOL_NAME" "/Volumes/$VOL_NAME "[0-9]*; do
  if [[ -d "$old_vol" ]]; then
    hdiutil detach "$old_vol" -force >/dev/null 2>&1 || true
  fi
done

echo "Mounting DMG to apply Kiro Gold layout..."
MOUNT_DIR="$(hdiutil attach -readwrite -noverify -noautoopen "$RW_DMG" | awk 'END{print substr($0, index($0, "/Volumes/"))}')"
echo "Mounted at: $MOUNT_DIR"

if [[ -f "$MOUNT_DIR/.VolumeIcon.icns" ]]; then
  SetFile -c icnC "$MOUNT_DIR/.VolumeIcon.icns" 2>/dev/null || true
  SetFile -a C "$MOUNT_DIR" 2>/dev/null || true
fi

# Hide background folder
chflags hidden "$MOUNT_DIR/.background" 2>/dev/null || true

BG_POSIX="$MOUNT_DIR/.background/dmg_background.png"
if [[ -f "$BG_POSIX" ]]; then
  echo "Applying Finder window styling via AppleScript..."
  if ! osascript <<EOF
tell application "Finder"
  activate
  set targetFolder to POSIX file "$MOUNT_DIR" as alias
  delay 0.6
  tell folder (POSIX file "$MOUNT_DIR" as alias)
    open
    delay 1
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    try
      set pathbar visible of container window to false
    end try
    try
      set sidebar width of container window to 0
    end try
    set the bounds of container window to {260, 180, 940, 628}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 112
    set text size of viewOptions to 13
    set background picture of viewOptions to (POSIX file "$BG_POSIX" as alias)
    set position of item "$APP_NAME" of container window to {175, 190}
    set position of item "Applications" of container window to {505, 190}
    update without registering applications
    delay 2
    close
    open
    delay 2
    update without registering applications
    delay 1
    close
  end tell
end tell
EOF
  then
    echo "" >&2
    echo "WARNING: Finder AppleScript styling failed!" >&2
    echo "If macOS blocked Automation access, enable Terminal in:" >&2
    echo "  System Settings -> Privacy & Security -> Automation -> Terminal -> Finder" >&2
    echo "Then re-run this script." >&2
    exit 1
  fi
fi

# Verify .DS_Store was actually written
if [[ -s "$MOUNT_DIR/.DS_Store" ]]; then
  echo "Verified Finder layout saved (.DS_Store: $(wc -c < "$MOUNT_DIR/.DS_Store" | tr -d ' ') bytes)."
else
  echo "Note: Finder has not flushed .DS_Store yet (it may still be saved during unmount)."
fi

sync
sleep 1
hdiutil detach "$MOUNT_DIR" -quiet || hdiutil detach "$MOUNT_DIR" -force
MOUNT_DIR=""

echo "Compressing final DMG -> $DMG_PATH..."
hdiutil convert "$RW_DMG" -format UDZO -imagekey zlib-level=9 -ov -o "$DMG_PATH"

echo "Done: $DMG_PATH"
