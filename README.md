# STE - Simple Text Editor

A small, fast text editor with a dark interface and syntax highlighting that
follows the file type: YAML is highlighted as YAML, Rust as Rust, and so on.

Built in Rust with Qt 6 (Qt Quick) through [cxx-qt](https://github.com/KDAB/cxx-qt).
Runs on Linux (X11 and Wayland, including Hyprland), macOS and Windows.

## Features

- Dark theme everywhere, with editor colors taken from the syntax theme
- Syntax highlighting for 200+ languages, detected from the file name,
  extension or shebang line
- Line numbers, current line highlight and auto indent
- Find (`Ctrl+F`), zoom (`Ctrl +` / `Ctrl -` / `Ctrl 0`)
- Keeps a file's line endings (LF/CRLF) and UTF-8 BOM when saving
- Atomic saves, so a failed write never truncates your file
- Asks before closing or replacing a document with unsaved changes
- Open files from the command line or by dropping them on the window

## Building

You need a Rust toolchain (edition 2024) and Qt 6 with Qt Quick, Qt Quick
Controls and Qt Quick Dialogs. The build finds Qt through `qmake`, so make sure
`qmake` (or `qmake6`) is on your `PATH`, or point the `QMAKE` environment
variable at it.

### Linux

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
```

On Wayland the window's app id (class) is `ste`, so Hyprland window rules
can match it by that class.

### macOS

```sh
brew install qt
cargo build --release
```

### Windows

Install Qt 6 for MSVC with the Qt online installer, then:

```powershell
$env:QMAKE = "C:\Qt\6.x.x\msvc2022_64\bin\qmake.exe"
cargo build --release
C:\Qt\6.x.x\msvc2022_64\bin\windeployqt.exe --qmldir qml target\release\ste.exe
```

## Usage

```sh
ste [FILE]
```

A file that does not exist yet opens as an empty document and is created on
first save.

## Style

STE uses the Qt Quick Controls Fusion style by default. Set
`QT_QUICK_CONTROLS_STYLE` to use another one.

## Project layout

```
src/
  main.rs              application start up
  core/                toolkit independent logic
    document.rs        loading and saving files
    syntax.rs          language detection and line highlighting
    theme.rs           colors
  bridge/              Rust <-> Qt glue
    backend.rs         file operations exposed to QML
    highlighter.rs     QSyntaxHighlighter implemented in Rust
    qt.rs              shared Qt types
qml/                   user interface
packaging/linux/       desktop entry
```
