#!/bin/sh
# Builds a universal (Apple Silicon + Intel) PaintCraft.app and zips it into dist/.
# Usage (from the app/ folder): sh scripts/package-macos.sh
set -eu

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
DIST=dist
APP="$DIST/PaintCraft.app"

rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

mkdir -p "$DIST"
# Start from a clean bundle each time (only inside dist/).
if [ -d "$APP" ]; then rm -r "$APP"; fi
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

lipo -create \
  target/aarch64-apple-darwin/release/paintcraft \
  target/x86_64-apple-darwin/release/paintcraft \
  -output "$APP/Contents/MacOS/PaintCraft"
chmod +x "$APP/Contents/MacOS/PaintCraft"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>PaintCraft</string>
  <key>CFBundleDisplayName</key><string>PaintCraft</string>
  <key>CFBundleIdentifier</key><string>io.github.paintcraft</string>
  <key>CFBundleExecutable</key><string>PaintCraft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Ad-hoc signature so Apple Silicon Macs will start it.
codesign --force --deep --sign - "$APP"

ZIP="$DIST/PaintCraft-$VERSION-macos-universal.zip"
if [ -f "$ZIP" ]; then rm "$ZIP"; fi
ditto -c -k --keepParent "$APP" "$ZIP"
echo "Created $ZIP"
