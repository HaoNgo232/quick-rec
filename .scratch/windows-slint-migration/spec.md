# Windows + Slint Migration Spec

**Status:** ready-for-agent

## Problem Statement

Quick Rec currently runs on Tauri v2 with a React/TypeScript frontend and Linux X11-specific backend primitives (`slop`, `x11grab`, `paplay`, `xclip`, Unix domain sockets, and a Python GTK3 overlay). On Windows, the application fails to build or run reliably due to unconditional Unix dependencies, a hardcoded region fallback, an unsafe process kill during stop that can corrupt MP4 output, and missing Windows audio/single-instance/overlay implementations. Additionally, bundling a WebView runtime and Node-based frontend adds unnecessary memory and startup overhead for a minimal desktop utility.

## Solution

Migrate Quick Rec to a single Pure Rust + Slint native desktop binary while preserving 1-1 behavioral parity with the existing Vault, Deskboard, and Recording Session workflows, and making Windows a first-class, stable platform behind a `platform` abstraction seam that keeps Linux X11 working. Add a Settings modal so users can view and customize their global Hotkey Bindings, with automatic fallback if Windows reserves the default `Win+Shift` combination.

## User Stories

1. As a Windows user, I want to launch Quick Rec as a lightweight native binary without WebView2 overhead, so that the Vault opens quickly and consumes minimal memory in the background.
2. As a Windows user, I want to trigger a region Recording Session via a global Hotkey Binding or the Vault header button, so that I can capture any screen area on demand.
3. As a Windows user, I want a fullscreen transparent Overlay with crosshair selection and live dimension readout when picking a Capture Region, so that I can precisely frame what I record or press Escape to cancel.
4. As a Windows user, I want to trigger a fullscreen Recording Session via a global Hotkey Binding or the Vault header button, so that I can capture my entire display in one action.
5. As a Windows user, I want a non-intrusive, click-through red Overlay around my active Capture Region that never appears in the recorded Clip, so that I always know what is being captured without polluting the output.
6. As a Windows user, I want to stop an active Recording Session cleanly via the Hotkey Binding, tray menu, or Stop button, so that the resulting MP4 Clip is properly finalized and playable.
7. As a Windows user, I want brief audio feedback when a Recording Session starts and stops without needing external Linux audio tools, so that I get immediate confirmation.
8. As a user, I want my newly finalized Clip's file path copied to the system clipboard automatically via Deskboard and highlighted in the Vault for 3 seconds with a confirmation toast, so that I can paste it immediately.
9. As a user, I want to search Clips in the Vault by filename or timestamp and clear the search query, so that I can find past recordings quickly.
10. As a user, I want to copy a Clip's path, open it externally, or delete individual Clips (or clear the entire Vault) with a 5-second Undo toast, so that accidental deletions are recoverable.
11. As a user, I want to preview a Clip directly inside the Slint app with Play/Pause (`Space`), `Esc` to close, `Reveal in folder`, and an external player fallback button, so that I can verify recordings without leaving the Vault.
12. As a Windows user, I want the app to automatically fall back to `Ctrl+Shift+R` / `Ctrl+Shift+F` if Windows reserves `Win+Shift+R` / `Win+Shift+F`, and show me which Hotkey Binding is active, so that global shortcuts always work.
13. As a user, I want a Settings modal in the Vault to customize and persist my region and fullscreen Hotkey Bindings (or reset to defaults), so that I can resolve shortcut conflicts with other apps.
14. As a Windows user, I want launching a second instance (or running with `--toggle` / `--fullscreen`) to forward a Single-Instance Command to the running background instance via a Windows Named Pipe, so that CLI/tray/shortcut invocations never spawn duplicate processes.
15. As a Linux X11 user, I want existing Linux capture, tray, single-instance, and Deskboard behavior preserved behind the `platform` seam, so that Windows support does not regress Linux.

## Implementation Decisions

- **Pure Rust + Slint Architecture (ADR-0001)**: Remove Tauri v2, Vite, React, and TypeScript. Move the Rust crate to the repository root with Slint for declarative UI, `tray-icon` for the system tray, and `global-hotkey` for global Hotkey Bindings.
- **App Controller & Platform Seam**: Isolate application state (`Vault`, `Settings`, `Recording Session` lifecycle, `Deskboard`, and `Single-Instance Command` handling) into testable Rust modules decoupled from the Slint window shell, delegating OS-specific operations to a `platform` module (`windows` and `linux` implementations).
- **Windows Capture & Graceful Stop (ADR-0003)**: Use a fullscreen transparent Slint Overlay for Capture Region selection on Windows. Capture via `ffmpeg` (`ddagrab` with automatic fallback to `gdigrab`, or `gdigrab` default). Stop `ffmpeg` gracefully by writing `q\n` to its piped `stdin` and waiting with a timeout before force-killing, ensuring valid MP4 `moov` atoms.
- **Windows Recording Overlay & Audio**: Render the active recording border as an always-on-top, click-through Win32 layered window (`WS_EX_TRANSPARENT | WS_EX_LAYERED`) marked with `WDA_EXCLUDEFROMCAPTURE` so it never leaks into the captured Clip. Play start/stop chimes via Win32 `PlaySoundW` / `MessageBeep`.
- **In-App Clip Preview (ADR-0002)**: Stream decoded raw RGBA frames from `ffmpeg` into `slint::Image` inside the Preview modal, supporting Play/Pause (`Space`), `Esc` to close, `Reveal in folder`, and an `Open External` fallback button, ensuring child `ffmpeg` processes are terminated on close or clip switch.
- **Settings Persistence & Hotkey Fallback**: Persist `Settings` (region and fullscreen Hotkey Bindings) as JSON in the user config directory. Attempt to register the configured Hotkey Bindings on startup and after Settings save; if `Win+Shift+R`/`F` is rejected by Windows, fall back to `Ctrl+Shift+R`/`F` and surface the active bindings in the Header, Tray menu, and Settings modal.
- **Single-Instance Command**: Use a Windows Named Pipe on Windows and a Unix domain socket on Linux to forward `show`, `toggle`, and `toggle-fullscreen` commands from secondary invocations to the running instance.

## Testing Decisions

- **Test Philosophy**: Test external behavior and contracts at the highest feasible seam (headless Rust controller, `Vault`, `Settings`, `Single-Instance Command` pipe, and `ffmpeg` MP4 finalization) rather than internal implementation details.
- **Modules Tested**:
  - `Vault`: SQLite persistence, listing/pagination, deletion, `clear_all` freed-byte accounting, and thumbnail generation (preserving and extending existing unit tests).
  - `Settings`: JSON serialization, defaults, validation, and Hotkey Binding fallback logic.
  - `Platform / Single-Instance`: Named Pipe round-trip on Windows (`show`, `toggle`, `toggle-fullscreen`).
  - `Recorder`: Region normalization (even dimensions), graceful `stdin` stop producing a valid MP4 readable by `ffprobe`/`ffmpeg`.
- **Prior Art**: Existing `#[cfg(test)]` unit tests in the Vault module using `tempfile`.

## Out of Scope

- Audio microphone or system loopback recording.
- Video trimming, cropping, or annotation editing inside the Vault.
- Cloud sync or external sharing integrations.
- Wayland-native capture support (Linux support remains X11).

## Further Notes

- Reference ADRs: `0001-pure-rust-slint.md`, `0002-ffmpeg-frame-preview.md`, `0003-windows-capture-and-overlay.md`.
- Domain terminology is governed by `GLOSSARY.md`.
