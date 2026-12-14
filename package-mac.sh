#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked --release
app="${APP_PATH:-../Black Ice.app}"
bundle="$app/Contents"
mkdir -p "$bundle/MacOS" "$bundle/Resources"
cp "${CARGO_TARGET_DIR:-target}/release/black_ice" "$bundle/MacOS/"
cp -R assets "$bundle/Resources/"
cat > "$bundle/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>game.nullcathedral.blackice</string>
<key>CFBundleName</key><string>Black Ice</string>
<key>CFBundleDisplayName</key><string>Black Ice</string>
<key>CFBundleExecutable</key><string>black_ice</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.10.1</string>
<key>CFBundleVersion</key><string>11</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
