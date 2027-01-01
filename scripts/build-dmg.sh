#!/bin/sh
# Builds target/dmg/Emberfall-<version>-<arch>.dmg for the kind of Mac it runs on.
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
: "${version:?no version in Cargo.toml}"
export MACOSX_DEPLOYMENT_TARGET=11.0
cargo build --release --locked -p emberfall

out=target/dmg
content=$out/content
app=$content/Emberfall.app
dmg=$out/Emberfall-$version-$(uname -m).dmg
rm -rf "$out"
mkdir -p "$app/Contents/MacOS"
cp target/release/emberfall "$app/Contents/MacOS/emberfall"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Emberfall</string>
    <key>CFBundleDisplayName</key><string>Emberfall</string>
    <key>CFBundleIdentifier</key><string>io.github.janmarkuslanger.emberfall</string>
    <key>CFBundleExecutable</key><string>emberfall</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.role-playing-games</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint -s "$app/Contents/Info.plist"

# An ad-hoc signature: enough to run, but not the notarized one Apple wants for downloads.
codesign --force --sign - "$app"
codesign --verify --strict "$app"

ln -s /Applications "$content/Applications"
hdiutil create -quiet -volname Emberfall -srcfolder "$content" -format UDZO "$dmg"
echo "$dmg"
