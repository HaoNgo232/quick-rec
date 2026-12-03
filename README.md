# quick-rec

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20X11-orange.svg)](#)

A minimal region and fullscreen screen recorder with a built-in Vault for Windows and Linux (X11), built with Pure Rust and Slint.

When triggered, it captures a selected Capture Region or the full screen, encodes H.264 MP4 video via `ffmpeg`, and hands off to Deskboard—copying the resulting Clip path directly to the clipboard with brief start/stop audio feedback. Recorded Clips are indexed in a local SQLite Vault with thumbnail previews, search, and in-app playback.

---

## Features

- **Region & fullscreen capture**:
  - **Windows**: Interactive Slint region-selection Overlay and `ffmpeg` (`gdigrab`) capture.
  - **Linux (X11)**: Capture Region selection via `slop` and `ffmpeg` (`x11grab`) capture.
- **Non-intrusive Overlay & Floating Control Pill**: Click-through red bounding Overlay frames the active Capture Region without appearing in the recorded Clip (`WDA_EXCLUDEFROMCAPTURE` on Windows, `X11_BYPASS_WM` on Linux). A compact Floating Control Pill displays the elapsed `MM:SS` timer and a Stop button (also excluded from capture on Windows).
- **Immediate clipboard handoff (Deskboard)**: Copies the absolute `.mp4` path to the system clipboard on stop (`arboard` on Windows and Linux, with `xclip` support on Linux) and plays start/stop audio cues (`PlaySound` on Windows, `paplay` on Linux).
- **Vault**: Local SQLite-backed catalog (`vault.db`) of recorded Clips with live search, thumbnail previews, in-app playback, path copying, and deletion.
- **Global Hotkey Bindings & Settings**: Configurable Region and Fullscreen Hotkey Bindings via the in-app Settings modal (`settings.json`), with automatic fallback from `Win+Shift+R`/`F` (or `Super+Shift+R`/`F`) to `Ctrl+Shift+R`/`F` when the primary binding is reserved.
- **Single-instance daemon & System Tray**: Background daemon controlled via Windows Named Pipe (`\\.\pipe\quick-rec-<user>`) or Linux Unix domain socket (`quick-rec-<uid>.sock`). System tray menu provides **Show Vault**, **Record Region**, **Record Fullscreen**, **Start on Windows Startup** (Windows) / **Launch at Startup** (Linux), and **Quit**, with active Hotkey Bindings shown in the tray tooltip.
- **Standard encoding**: H.264 (`yuv420p`, `ultrafast`) MP4 output compatible with web browsers, Slack, Discord, and Telegram.

---

## Usage

### Hotkey Bindings

| Action | Default Binding | Fallback |
|---|---|---|
| Toggle region Recording Session | <kbd>Win</kbd> / <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> |
| Toggle fullscreen Recording Session | <kbd>Win</kbd> / <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>F</kbd> | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F</kbd> |
| Stop active Recording Session | Click **Stop** on the Floating Control Pill, click **Stop Recording** in the Vault, or press the active Hotkey Binding again | — |
| Open Vault | Click the system tray icon, select **Show Vault**, or launch `quick-rec` | — |

You can customize Hotkey Bindings in the **Settings** modal inside the Vault window.

### Command Line Interface (Single-Instance Commands)

Secondary invocations forward Single-Instance Commands to the running daemon over the Windows Named Pipe (`\\.\pipe\quick-rec-<user>`) or Linux Unix domain socket (`quick-rec-<uid>.sock`):

```bash
# Toggle a region Recording Session (select Capture Region -> record -> stop)
quick-rec --toggle

# Toggle a fullscreen Recording Session
quick-rec --toggle-fullscreen

# Focus or open the Vault window
quick-rec
```

---

## Quick Install (Windows)

```powershell
irm https://raw.githubusercontent.com/HaoNgo232/quick-rec/main/install.ps1 | iex
```

Requires `ffmpeg` in `PATH` (`winget install Gyan.FFmpeg`).

---

## Building from Source

### Requirements

- Rust toolchain (`cargo` and `rustc`)
- `ffmpeg` available on `PATH`
- **Windows**: MSVC build tools (for `windows-sys` and Slint)
- **Linux (X11)**: `slop`, `xclip`, `paplay` (PulseAudio/PipeWire), and standard C/X11/Slint development libraries

### Build & Verification

```bash
# Clone repository
git clone https://github.com/HaoNgo232/quick-rec.git
cd quick-rec

# Typecheck
cargo check --all-targets

# Lint
cargo clippy --all-targets -- -D warnings

# Run tests
cargo test

# Build release binary
cargo build --release
```

The release binary is output to `target/release/quick-rec` on Linux or `target\release\quick-rec.exe` on Windows.

---

## Troubleshooting

- **Reserved Hotkey Bindings on Windows**: Windows may reserve <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> or <kbd>F</kbd>. When registration fails, `quick-rec` automatically falls back to <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd> / <kbd>F</kbd>. You can also set custom bindings in the Settings modal.
- **Wayland environments (Linux)**: `quick-rec` targets X11 sessions (`x11grab` and `slop`). On Wayland systems, select an X11 / Xorg session at login.
- **`ffmpeg` not found**: Ensure `ffmpeg` is installed and accessible on your system `PATH`.

---

## License

MIT License. See [LICENSE](LICENSE).
