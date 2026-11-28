# Building STE

You need a Rust toolchain (edition 2024) and Qt 6 with Qt Quick, Qt Quick
Controls and Qt Quick Dialogs. The build finds Qt through `qmake`, so make sure
`qmake` (or `qmake6`) is on your `PATH`, or point the `QMAKE` environment
variable at it.

## Linux

Arch:

```sh
sudo pacman -S qt6-base qt6-declarative qt6-wayland
```

Debian / Ubuntu:

```sh
sudo apt install qt6-base-dev qt6-declarative-dev qt6-wayland \
    qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs \
    qml6-module-qtquick-layouts qml6-module-qtquick-templates \
    qml6-module-qtquick-window qml6-module-qtqml-workerscript
```

Fedora:

```sh
sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtwayland
```

Then build and install:

```sh
cargo build --release
install -Dm755 target/release/ste ~/.local/bin/ste
install -Dm644 packaging/linux/ste.desktop ~/.local/share/applications/ste.desktop
install -Dm644 packaging/linux/ste.svg ~/.local/share/icons/hicolor/scalable/apps/ste.svg
```

On Wayland the window's app id (class) is `ste`, so Hyprland window rules
can match it by that class.

## macOS

```sh
brew install qt
cargo build --release
```

To build a self-contained `STE.app` and `STE.dmg` that run without Qt
installed, use the official Qt build (it ships universal binaries for Intel and
Apple Silicon, macOS 12+):

```sh
pip3 install --user aqtinstall
python3 -m aqt install-qt mac desktop 6.8.3 clang_64 --outputdir ~/Qt
rustup target add x86_64-apple-darwin
QMAKE=~/Qt/6.8.3/macos/bin/qmake ./packaging/macos/bundle.sh
```

Qt 6.8.3 still links the AGL framework, which recent macOS SDKs no longer
ship. If linking fails with `framework 'AGL' not found`, remove it from Qt's
link metadata once and rebuild:

```sh
grep -rl "framework AGL" --include='*.prl' ~/Qt/6.8.3/macos | while IFS= read -r f; do
    sed -i '' 's/ *-framework AGL//g' "$f"
done
cargo clean
```

The result is in `target/macos/`. With Homebrew's Qt the bundle only runs on
Apple Silicon with the macOS version Homebrew targets:

```sh
TARGETS=aarch64-apple-darwin MACOSX_DEPLOYMENT_TARGET=14.4 ./packaging/macos/bundle.sh
```

## Windows

Install Qt 6 for MSVC with the Qt online installer, then:

```powershell
$env:QMAKE = "C:\Qt\6.x.x\msvc2022_64\bin\qmake.exe"
cargo build --release
C:\Qt\6.x.x\msvc2022_64\bin\windeployqt.exe --qmldir qml target\release\ste.exe
```
