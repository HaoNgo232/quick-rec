# 04: In-App Clip Preview (FFmpeg Frame Streaming)

**What to build:** Implement the Slint Preview modal that decodes and streams raw RGBA video frames from `ffmpeg` into a `slint::Image` for in-app Clip playback, supporting `Space` to play/pause, `Esc` to close, `Reveal in folder`, and an `Open External` fallback button.

**Blocked by:** 02: Slint Vault Shell & Live Clip Catalog

**Status:** resolved

- [ ] Opening a Clip launches the Preview modal and streams decoded frames smoothly into Slint
- [ ] `Space` toggles play/pause and `Esc` (or close button) closes the modal and terminates the decoder process cleanly with no orphan `ffmpeg` processes
- [ ] `Reveal in folder` highlights the Clip in Windows Explorer (or opens its folder on Linux)
- [ ] `Open External` opens the Clip in the system default media player

## Answer

`src/preview.rs` spawns `ffmpeg` to stream raw RGBA frames into `slint::Image`; `ui/preview_modal.slint` provides Play/Pause (`Space`), `Esc`/close, `Reveal in folder`, and `Open External`. Dropping the player terminates the decoder. Covered by `tests/backend_regression.rs` (start/drop does not hang) and `tests/ui_regression.rs`.
