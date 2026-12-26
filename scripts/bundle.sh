#!/bin/bash
# 打包成可双击运行的 dist/银山打字通.app，并生成 Release 用的 zip 与 sha256
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')
ZIP_NAME="yinshan-dazitong.zip"

cargo build --release

APP="dist/银山打字通.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp target/release/yinshan-dazitong "$APP/Contents/MacOS/yinshan-dazitong"
cp assets/Info.plist "$APP/Contents/Info.plist"
cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"

/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$APP/Contents/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $VERSION" "$APP/Contents/Info.plist"

codesign --force --sign - "$APP"

rm -f "dist/$ZIP_NAME" "dist/$ZIP_NAME.sha256"
ditto -c -k --sequesterRsrc --keepParent "$APP" "dist/$ZIP_NAME"
(cd dist && shasum -a 256 "$ZIP_NAME" > "$ZIP_NAME.sha256")

echo "版本: $VERSION"
echo "已生成 $APP"
echo "已生成 dist/$ZIP_NAME 与 dist/$ZIP_NAME.sha256"
echo "运行: open $APP"
