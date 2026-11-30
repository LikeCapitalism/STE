<div align="center">

<img width="96" src="packaging/linux/ste.svg" alt="STE icon">

# STE

**STE is a simple text editor.**

It opens fast, stays out of your way and has a dark look that is easy on the eyes.

[![Release](https://img.shields.io/gitea/v/release/LikeCapitalism/STE?gitea_url=https%3A%2F%2Fcodeberg.org&style=flat&color=98c379&label=release)](https://codeberg.org/LikeCapitalism/STE/releases)
[![Platforms](https://img.shields.io/badge/platforms-Linux_|_macOS_|_Windows-61afef?style=flat)](#download)
[![Built with](https://img.shields.io/badge/built_with-Rust_+_Qt_6-c678dd?style=flat&logo=rust&logoColor=white)](BUILDING.md)

</div>

## Download

Releases are published on [Codeberg](https://codeberg.org/LikeCapitalism/STE/releases).

| Platform | File |
|---|---|
| Linux | `ste-VERSION-linux-x86_64.tar.gz` |
| macOS | `ste-VERSION-macos-universal.dmg`, Intel and Apple Silicon |
| Windows | `ste-VERSION-windows-x86_64.zip` |

Or [build it yourself](BUILDING.md) with Rust and Qt 6.

## Usage

```sh
ste notes.txt
```

If the file does not exist yet, STE creates it when you save. You can also drop a file on the window.

Syntax highlighting matches the file you open: a YAML file looks like YAML, a Rust file looks like Rust, and over 200 languages are supported. STE also shows line numbers with the current line highlighted and keeps your indentation when you press <kbd>Enter</kbd>. Files are saved with the line endings and encoding they had, and it asks before closing a file with unsaved changes.

## Shortcuts

| Keys | |
|---|---|
| <kbd>Ctrl</kbd> <kbd>N</kbd> / <kbd>O</kbd> / <kbd>S</kbd> | New, open, save |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>S</kbd> | Save as |
| <kbd>Ctrl</kbd> <kbd>F</kbd> | Find, <kbd>Esc</kbd> closes the find bar |
| <kbd>Ctrl</kbd> <kbd>+</kbd> / <kbd>-</kbd> / <kbd>0</kbd> | Zoom in, out, reset |
| <kbd>Ctrl</kbd> <kbd>Z</kbd> | Undo, redo with <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Z</kbd> (<kbd>Ctrl</kbd> <kbd>Y</kbd> on Windows) |

On macOS, <kbd>Cmd</kbd> replaces <kbd>Ctrl</kbd>.

On Wayland the window's app id is `ste`, so window rules (Hyprland and others) can match it.
