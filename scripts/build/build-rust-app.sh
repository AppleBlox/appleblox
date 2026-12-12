#!/bin/sh
set -eu

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
HOST_ARCH="$(uname -m)"

case "$HOST_ARCH" in
    arm64|aarch64)
        APP_ARCH="arm64"
        ;;
    x86_64)
        APP_ARCH="x64"
        ;;
    *)
        printf 'Unsupported macOS architecture: %s\n' "$HOST_ARCH" >&2
        exit 1
        ;;
esac

APP_BUNDLE="$ROOT_DIR/dist/AppleBlox-Rust-Preview-$APP_ARCH.app"
ZIP_PATH="$ROOT_DIR/dist/AppleBlox-Rust-Preview-macos-$APP_ARCH.zip"
EXECUTABLE="$APP_BUNDLE/Contents/MacOS/AppleBlox"

cargo build --release --manifest-path "$ROOT_DIR/src-rust/Cargo.toml"
mkdir -p "$APP_BUNDLE/Contents/MacOS"
cp "$ROOT_DIR/src-rust/target/release/appleblox-rust" "$EXECUTABLE"
chmod 755 "$EXECUTABLE"

cat > "$APP_BUNDLE/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>AppleBlox</string>
    <key>CFBundleIdentifier</key>
    <string>com.appleblox.rust-preview</string>
    <key>CFBundleName</key>
    <string>AppleBlox Rust Preview</string>
    <key>CFBundleDisplayName</key>
    <string>AppleBlox Rust Preview</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.9.0-preview.1</string>
    <key>CFBundleVersion</key>
    <string>0.9.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

/usr/bin/plutil -lint "$APP_BUNDLE/Contents/Info.plist"
/usr/bin/codesign --force --deep --sign - "$APP_BUNDLE"
rm -f "$ZIP_PATH"
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "$APP_BUNDLE" "$ZIP_PATH"

printf '\nBuilt app: %s\nArchive:   %s\n' "$APP_BUNDLE" "$ZIP_PATH"
