---
status: accepted
---
# Stream Decoded RGBA Frames from FFmpeg for In-App Video Preview

Slint does not provide a built-in video player widget, and embedding a separate multimedia framework (such as GStreamer or libvlc) would reintroduce heavy native dependencies. We decided to stream raw RGBA frames decoded by an `ffmpeg` subprocess directly into `slint::Image` buffers for in-app preview, with an "Open External" fallback to the system media player.

## Considered Options

- **Embed GStreamer / libmpv bindings**: Enables hardware-accelerated native playback, but adds complex cross-platform dynamic library packaging and build friction.
- **System player only**: Avoids decoding altogether, but breaks the self-contained Vault experience for quick Clip inspection.
- **FFmpeg raw RGBA pipe + system player fallback**: Reuses the `ffmpeg` binary already required for screen capture, keeps Rust dependencies minimal, and supports play/pause/seek while guaranteeing clean subprocess termination on modal close.

## Consequences

- In-app preview depends on `ffmpeg` being available on `PATH` (already a hard requirement for recording).
- Preview decoding is CPU-bound over raw frames, which is acceptable for short screen Clips; long or high-resolution recordings can fall back to the system player via "Open External".
