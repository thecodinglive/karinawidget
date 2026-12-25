#!/bin/zsh
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release
APP="KarinaWidgetRust.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
cp "target/release/karinawidget" "$APP/Contents/MacOS/KarinaWidgetRust"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>KarinaWidgetRust</string>
  <key>CFBundleIdentifier</key><string>local.karina-widget-rust</string>
  <key>CFBundleName</key><string>KarinaWidgetRust</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
echo "완성: $APP"
