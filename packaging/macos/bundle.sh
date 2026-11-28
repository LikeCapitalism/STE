#!/bin/sh
set -eu

cd "$(dirname "$0")/../.."

QMAKE="$(command -v "${QMAKE:-qmake}")"
export QMAKE
QT_BIN="$("$QMAKE" -query QT_INSTALL_BINS)"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"
TARGETS="${TARGETS:-aarch64-apple-darwin x86_64-apple-darwin}"
export CXXFLAGS_aarch64_apple_darwin="${CXXFLAGS_aarch64_apple_darwin:--include arm_acle.h}"

OUT=target/macos
APP="$OUT/STE.app"

binaries=""
for target in $TARGETS; do
    cargo build --release --target "$target"
    binaries="$binaries target/$target/release/ste"
done

rm -rf "$APP" "$OUT/STE.dmg"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/ste" $binaries
sed "s|<string>12.0</string>|<string>$MACOSX_DEPLOYMENT_TARGET</string>|" \
    packaging/macos/Info.plist > "$APP/Contents/Info.plist"
cp packaging/macos/ste.icns "$APP/Contents/Resources/ste.icns"

"$QT_BIN/macdeployqt" "$APP" -qmldir=qml -always-overwrite
rm -rf "$APP/Contents/PlugIns/sqldrivers"

find "$APP" -type f | while read -r file; do
    file -b "$file" | grep -q Mach-O || continue
    otool -l "$file" | awk '/cmd LC_RPATH/ { getline; getline; print $2 }' | while read -r rpath; do
        case "$rpath" in
            @*) ;;
            *) install_name_tool -delete_rpath "$rpath" "$file" 2>/dev/null || true ;;
        esac
    done
done
codesign --force --deep --sign - "$APP"

hdiutil create -volname STE -srcfolder "$APP" -ov -format UDZO "$OUT/STE.dmg" >/dev/null
echo "$APP"
echo "$OUT/STE.dmg"
