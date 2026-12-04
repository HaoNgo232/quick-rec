# 06: Final Cleanup & End-to-End Verification

**What to build:** Remove legacy Tauri, React, Vite, and Node artifacts once 1-1 parity is verified, update build/verification scripts and `AGENTS.md` build instructions, and run the full verification harness on Windows.

**Blocked by:** 04: In-App Clip Preview (FFmpeg Frame Streaming), 05: Hotkey Binding Settings, Tray & Single-Instance Named Pipe

**Status:** resolved

- [ ] Legacy Tauri and React/Node files are removed cleanly with no broken references
- [ ] `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` all pass with zero warnings or failures
- [ ] Red-before-green verification is confirmed for every new guardrail in the harness
- [ ] `AGENTS.md` build/test commands reflect the Pure Rust + Slint workflow

## Answer

Legacy Tauri/React/Node files were removed in commit `6f9e2f8`. This branch removes remaining stale references: `AGENTS.md` now documents the Pure Rust + Slint architecture, `build.sh` invokes `cargo build --release` and packages `target/release/quick-rec`, `install.sh` no longer requires bun, and `.gitignore` drops Tauri/Node entries. `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (25 tests) all pass. Red-before-green confirmed for the new graceful-stop guardrail and implicitly for the named-pipe guardrail (it failed before the pipe fix).
