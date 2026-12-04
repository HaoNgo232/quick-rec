# 01: Root Crate, Platform Seam & Vault Parity

**What to build:** Move the Rust crate to the repository root without Tauri, establish the `platform` abstraction seam preserving Linux X11 behavior alongside Windows implementations, and ensure the `Vault` SQLite catalog, `Deskboard` clipboard/audio handoff, and existing unit tests pass on Windows.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [ ] Root Cargo manifest compiles as a Pure Rust binary/library without Tauri dependencies
- [ ] `platform` module cleanly separates Windows and Linux X11 implementations for clipboard, open/reveal file, audio chimes, and single-instance transport
- [ ] `Vault` SQLite schema, Clip listing, deletion, `clear_all` freed-byte calculation, and FFmpeg thumbnail extraction pass all unit tests on Windows
- [ ] `cargo check --all-targets` and `cargo test --lib` pass cleanly

## Answer

Verified on `main`: root `Cargo.toml` is a Pure Rust binary/library (`slint`, `tray-icon`, `global-hotkey`; no Tauri). OS-specific work is isolated in `src/platform/{mod,windows,linux}.rs` for clipboard, open/reveal, audio, region selection, capture, overlay, and single-instance transport. `Vault` SQLite/thumbnail/deletion tests pass. `cargo check --all-targets` and `cargo test` are green.
