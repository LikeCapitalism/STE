#!/bin/sh
set -eu

cd "$(dirname "$0")"

QML="${QML:-qml}"
SVG="$(pwd)/ste.svg"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-offscreen}" \
    "$QML" render.qml -- "$SVG" "$WORK" 16,32,48,64,128,256,512,1024

ICONSET="$WORK/ste.iconset"
mkdir "$ICONSET"
for size in 16 32 128 256 512; do
    cp "$WORK/$size.png" "$ICONSET/icon_${size}x${size}.png"
    cp "$WORK/$((size * 2)).png" "$ICONSET/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$ICONSET" -o ../macos/ste.icns

mkdir -p ../windows
python3 make_ico.py ../windows/ste.ico \
    "$WORK/16.png" "$WORK/32.png" "$WORK/48.png" "$WORK/256.png"

cp ste.svg ../linux/ste.svg
