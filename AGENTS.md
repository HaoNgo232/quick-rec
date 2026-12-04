# AGENTS.md

Operating guide for autonomous AI agents working in `quick-rec`.

## Project Overview

Quick Rec is a minimal, fast region and fullscreen screen recorder with a built-in Vault, for Windows and Linux (X11). It is a single Pure Rust + Slint native binary: no Tauri, no WebView, no Node/React frontend.

## Invariants & Guardrails

- **Language**: All user-facing UI copy, tooltips, modal dialogs, code comments, and commit messages must be strictly in **English**.
- **Slint UI**: All UI lives in `ui/*.slint` and is compiled by `build.rs` via `slint-build`. Do not introduce a web view, JavaScript runtime, or Node frontend.
- **Platform Seam**: Every OS-specific operation (clipboard, open/reveal, audio chimes, region selection, capture, overlay, single-instance transport) goes through `src/platform/mod.rs`, with `windows.rs` and `linux.rs` implementations. Never call OS APIs directly from `main.rs` or UI code.
- **Linux X11 Backward Compatibility**: Linux keeps `slop`, `x11grab`, `SIGINT` stop, `paplay`, `xclip`, the Python GTK overlay (`scripts/quick-rec-overlay`), and Unix domain sockets. Windows additions must not regress Linux.
- **Graceful FFmpeg Stop**: An active Recording Session is stopped by writing `q\n` to `ffmpeg` piped `stdin` on Windows (or `SIGINT` on Linux) and waiting for exit, so the MP4 `moov` atom is finalized. Never force-kill an active session except through the explicit cancel path. Covered by `tests/recording_graceful_stop.rs`.
- **Overlay Exclusion**: The recording border Overlay is click-through and always-on-top and must never appear in the captured Clip: `WDA_EXCLUDEFROMCAPTURE` on Windows, `X11_BYPASS_WM` on Linux.
- **Audio & Visual Feedback**: Start/stop chimes via `PlaySoundW` (`MessageBeep` fallback) on Windows and `paplay` on Linux. Do not introduce intrusive desktop popup notifications.
- **Single Instance Control**: Secondary invocations forward `show`, `toggle`, or `toggle-fullscreen` to the running instance over a Windows Named Pipe (`\\.\pipe\quick-rec-<user>`) or a Linux Unix domain socket (`quick-rec-<uid>.sock`). Closing the Vault hides it to the tray.

## Architecture

- `src/main.rs`: Slint application lifecycle, App Controller wiring, global Hotkey Bindings, system tray, and single-instance listener.
- `src/lib.rs`: Library surface used by integration tests.
- `src/vault.rs`: SQLite catalog (`vault.db`), thumbnail generation, listing/search, deletion, and `clear_all`.
- `src/settings.rs`: JSON settings persistence and Hotkey Binding defaults/fallback.
- `src/recorder.rs`: Recording Session lifecycle and Capture Region normalization (even dimensions).
- `src/preview.rs`: In-app Clip preview by streaming `ffmpeg` raw RGBA frames into `slint::Image`.
- `src/deskboard.rs`: Clipboard path handoff and audio feedback.
- `src/platform/`: Compile-time seam (`windows.rs`, `linux.rs`).
- `ui/`: Slint components (`app`, `header`, `vault_grid`, `clip_card`, `preview_modal`, `settings_modal`, `region_overlay`, `recording_pill`, `toast`, `theme`, `types`, `icons`).

## Verification & Build Workflows

- **Typecheck & Build**:
  ```bash
  cargo check --all-targets
  ```
- **Linter**:
  ```bash
  cargo clippy --all-targets -- -D warnings
  ```
- **Tests**:
  ```bash
  cargo test
  ```
- **Release Build**:
  ```bash
  cargo build --release
  ```

The verification harness, trust layers, and red-before-green protocol are documented in `docs/verification/harness.md`.

## Definition of Done

A task or feature is complete when:
1. `cargo check --all-targets` passes with zero errors.
2. `cargo clippy --all-targets -- -D warnings` passes with zero warnings.
3. `cargo test` passes with zero test failures or regressions.
4. Git commits follow conventional commits format (`feat(...)`, `fix(...)`, `refactor(...)`) in English.

## Agent skills

### Issue tracker

Local markdown files under `.scratch/<feature-slug>/`. See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context (`GLOSSARY.md` and `docs/adr/` at the repo root). See `docs/agents/domain.md`.
