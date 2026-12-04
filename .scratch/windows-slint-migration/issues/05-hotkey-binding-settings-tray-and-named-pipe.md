# 05: Hotkey Binding Settings, Tray & Single-Instance Named Pipe

**What to build:** Add persistent `Settings` for global Hotkey Bindings (defaulting to `Win+Shift+R` / `Win+Shift+F` with automatic fallback to `Ctrl+Shift+R` / `Ctrl+Shift+F` if reserved by Windows), a Settings modal in Slint to customize and reset bindings, a native System Tray menu, and Windows Named Pipe transport for Single-Instance Commands (`show`, `toggle`, `toggle-fullscreen`).

**Blocked by:** 02: Slint Vault Shell & Live Clip Catalog, 03: Windows Recording Session, Overlay & Graceful Stop

**Status:** resolved

- [ ] Settings persist to disk and load on startup, with unit tests covering defaults, persistence, and fallback logic
- [ ] Settings modal lets the user edit, save, or reset region and fullscreen Hotkey Bindings and displays active fallback status when applicable
- [ ] System Tray icon and menu reflect active Hotkey Bindings and allow toggling region/fullscreen Recording Sessions, opening the Vault, or quitting
- [ ] Closing the Vault window hides it to the tray; secondary launches forward Single-Instance Commands over the Windows Named Pipe (verified by round-trip test)

## Answer

`src/settings.rs` persists JSON bindings with defaults and `Ctrl+Shift` fallback; `ui/settings_modal.slint` edits/saves/resets and surfaces fallback status. Tray menu and window-hide-to-tray live in `src/main.rs`. Windows transit uses a Named Pipe; new guardrail `tests/windows_single_instance_pipe.rs` round-trips `show`, `toggle`, and `toggle-fullscreen`. That test exposed and fixed an early-connection race in `ConnectNamedPipe` handling.
