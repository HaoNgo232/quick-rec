# 03: Windows Recording Session, Overlay & Graceful Stop

**What to build:** Implement end-to-end Windows screen recording: a fullscreen transparent Slint `Overlay` for interactive Capture Region selection (drag rectangle, live dimensions badge, `Esc` to cancel), `ffmpeg` capture (`ddagrab` with `gdigrab` fallback or `gdigrab`), a click-through always-on-top red recording `Overlay` excluded from capture via `WDA_EXCLUDEFROMCAPTURE`, graceful stop via `ffmpeg` piped `stdin` (`q\n`), and Windows start/stop audio chimes.

**Blocked by:** 01: Root Crate, Platform Seam & Vault Parity

**Status:** resolved

- [ ] Selecting a Capture Region via the Slint Overlay returns normalized even dimensions or cancels cleanly on `Esc`
- [ ] Fullscreen Recording Session captures the primary display without region prompt
- [ ] Stopping a Recording Session writes `q\n` to `ffmpeg` stdin and waits for clean exit so the resulting MP4 Clip has a valid `moov` atom (verified by integration test with `ffprobe`/`ffmpeg`)
- [ ] Active recording border Overlay uses `WDA_EXCLUDEFROMCAPTURE` and click-through flags on Windows
- [ ] Completed Recording Session saves the Clip to the Vault, copies its path via Deskboard, highlights the Clip for 3 seconds, and shows a confirmation toast

## Answer

`ui/region_overlay.slint` provides drag selection with live dimensions and `Esc` cancel. `src/recorder.rs` normalizes Capture Regions to even dimensions. Windows capture uses `gdigrab`, the recording border uses `WDA_EXCLUDEFROMCAPTURE` with click-through styles, and stop writes `q\n` to piped `stdin` then waits up to 5s. New guardrail `tests/recording_graceful_stop.rs` asserts the resulting MP4 passes `ffprobe`; red-checked by breaking the stop command (`moov atom not found`).
