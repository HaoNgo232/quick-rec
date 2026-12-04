# Verification Harness

## Verifiability Gap Report

| Surface / Flow | Status | Current / Planned Check | Gap / Manual QA Risk |
|---|---|---|---|
| Rust types, lints, Slint UI compile | Automated (Existing) | `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings` | None |
| Vault SQLite & thumbnail logic | Automated (Existing) | `cargo test` (`vault` unit tests, `tests/backend_regression.rs`) | None |
| Settings persistence & Hotkey fallback | Automated (Existing) | `cargo test` (`settings` unit tests, `tests/backend_regression.rs`) | OS-level global hotkey conflict requires live desktop check |
| Single-Instance Named Pipe | Automated (Existing) | `cargo test` (`tests/windows_single_instance_pipe.rs` round-trip) | None |
| FFmpeg graceful `stdin` stop (MP4 validity) | Automated (Existing) | `cargo test` (`tests/recording_graceful_stop.rs`: `ffmpeg` testsrc + `q` + `ffprobe`) | None |
| Capture Region Overlay mouse drag & `WDA_EXCLUDEFROMCAPTURE` | Manual QA | — | Requires live Windows desktop session to verify visual exclusion and drag UX |
| In-app Preview Modal frame playback | Manual QA + Build | `cargo check` + live launch | Smoothness/audio-free playback verified visually by human or evaluator |

## Harness Layers (Inverted Trust Pyramid)

1. **Architecture**: OS-specific logic isolated behind `platform::*`; pure state (`Vault`, `Settings`, `Deskboard`, `Recording Session` state) decoupled from Slint UI.
2. **Static**: `cargo check --all-targets` and `cargo clippy --all-targets -- -D warnings` (must pass with zero warnings).
3. **Logic & Runtime**: `cargo test` covering `Vault`, `Settings`, Windows Named Pipe `Single-Instance Command`, and `ffmpeg` graceful stop MP4 integrity.
4. **Prose**: `AGENTS.md` and `docs/verification/feature-map.md` for judgment calls and manual QA checklist.

## Red-Before-Green Protocol

Every new guardrail added to `cargo test` or clippy must be verified by introducing a deliberate fault (confirming the check fails **red**), then restoring the fix (confirming **green**).
