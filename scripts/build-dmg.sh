#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

APP_NAME="Servolio"
BIN_NAME="Servolio"
BUNDLE_ID="com.servolio.app"

VERSION="${1:-$(grep -m1 '^version = ' Cargo.toml | sed -E 's/version = "(.*)"/\1/')}"
TARGET="${TARGET:-}"

if [[ -n "$TARGET" ]]; then
  ARCH="${TARGET%%-*}"
  [[ "$ARCH" == "aarch64" ]] && ARCH="arm64"
  CARGO_ARGS=(--release --target "$TARGET")
  BIN_PATH="$ROOT_DIR/target/$TARGET/release/$BIN_NAME"
else
  ARCH="$(uname -m)"
  CARGO_ARGS=(--release)
  BIN_PATH="$ROOT_DIR/target/release/$BIN_NAME"
fi

DIST_DIR="$ROOT_DIR/dist"
STAGING_DIR="$ROOT_DIR/target/dmg-staging"
APP_BUNDLE="$STAGING_DIR/${APP_NAME}.app"
DMG_ROOT="$STAGING_DIR/dmg-root"
ICONSET_DIR="$STAGING_DIR/AppIcon.iconset"
ICON_SRC_DIR="$ROOT_DIR/src/assets/icon"

DMG_NAME="${APP_NAME}-${VERSION}-${ARCH}.dmg"
DMG_PATH="$DIST_DIR/$DMG_NAME"

echo "==> Building ${APP_NAME} v${VERSION} (${ARCH}) release binary..."
cargo build "${CARGO_ARGS[@]}"

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Error: Release binary not found at $BIN_PATH" >&2
  exit 1
fi

echo "==> Preparing app bundle at $APP_BUNDLE..."
rm -rf "$STAGING_DIR"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources" "$ICONSET_DIR" "$DMG_ROOT" "$DIST_DIR"

cp "$BIN_PATH" "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"

echo "==> Generating AppIcon.icns..."
cp "$ICON_SRC_DIR/16-icon.png"   "$ICONSET_DIR/icon_16x16.png"
cp "$ICON_SRC_DIR/32-icon.png"   "$ICONSET_DIR/icon_16x16@2x.png"
cp "$ICON_SRC_DIR/32-icon.png"   "$ICONSET_DIR/icon_32x32.png"
cp "$ICON_SRC_DIR/64-icon.png"   "$ICONSET_DIR/icon_32x32@2x.png"
cp "$ICON_SRC_DIR/128-icon.png"  "$ICONSET_DIR/icon_128x128.png"
cp "$ICON_SRC_DIR/256-icon.png"  "$ICONSET_DIR/icon_128x128@2x.png"
cp "$ICON_SRC_DIR/256-icon.png"  "$ICONSET_DIR/icon_256x256.png"
cp "$ICON_SRC_DIR/512-icon.png"  "$ICONSET_DIR/icon_256x256@2x.png"
cp "$ICON_SRC_DIR/512-icon.png"  "$ICONSET_DIR/icon_512x512.png"
cp "$ICON_SRC_DIR/1024-icon.png" "$ICONSET_DIR/icon_512x512@2x.png"

iconutil -c icns "$ICONSET_DIR" -o "$APP_BUNDLE/Contents/Resources/AppIcon.icns"

echo "==> Writing Info.plist..."
cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
EOF

echo "==> Ad-hoc code signing ${APP_NAME}.app..."
codesign --force --deep --sign - "$APP_BUNDLE"
codesign --verify --deep --strict "$APP_BUNDLE"

echo "==> Creating DMG at $DMG_PATH..."
cp -R "$APP_BUNDLE" "$DMG_ROOT/${APP_NAME}.app"
ln -s /Applications "$DMG_ROOT/Applications"

rm -f "$DMG_PATH" "${DMG_PATH}.sha256"
hdiutil create \
  -volname "$APP_NAME" \
  -srcfolder "$DMG_ROOT" \
  -ov \
  -format UDZO \
  "$DMG_PATH"

(
  cd "$DIST_DIR"
  shasum -a 256 "$DMG_NAME" > "${DMG_NAME}.sha256"
)

echo "==> Done!"
echo "    DMG:    $DMG_PATH"
echo "    SHA256: ${DMG_PATH}.sha256"
