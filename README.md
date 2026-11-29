# STE

STE is a simple text editor. It opens fast, stays out of your way and has a
dark look that is easy on the eyes.

## Features

- Syntax highlighting that matches the file you open. A YAML file looks like
  YAML, a Rust file looks like Rust, and so on. Over 200 languages are
  supported.
- Markdown files open side by side with a live preview. Turn it off with
  `Ctrl+Shift+M`
- Click the file name tab to rename the file
- Line numbers with the current line highlighted
- Keeps your indentation when you press Enter
- Find text with `Ctrl+F`
- Zoom in and out with `Ctrl +`, `Ctrl -` and `Ctrl 0`
- Files are saved with the same line endings and encoding they had
- Warns you before closing a file with unsaved changes
- Open a file by dropping it on the window or from the terminal
- Runs on Linux, macOS and Windows

## Usage

```sh
ste notes.txt
```

If the file does not exist yet, STE creates it when you save.

## Building

See [BUILDING.md](BUILDING.md).
