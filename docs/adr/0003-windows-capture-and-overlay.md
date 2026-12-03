---
status: accepted
---
# Windows Screen Capture, Overlay, and Graceful Stop Behind a Platform Seam

Quick Rec originally targeted Linux X11 using `slop` for region selection, `ffmpeg` (`x11grab`) stopped via `SIGINT`, and an `X11_BYPASS_WM` border window. To support Windows while preserving 100% Linux X11 compatibility, all OS-specific capture, overlay, audio, clipboard, and single-instance mechanisms are isolated behind a compile-time `platform::*` seam.

On Windows, we decided to use a fullscreen transparent Slint window for interactive region selection, `ffmpeg` with `ddagrab` (falling back to `gdigrab`) for capture, `stdin` `'q\n'` for graceful recording stop, and a Win32 `WDA_EXCLUDEFROMCAPTURE` + `WS_EX_TRANSPARENT | WS_EX_LAYERED` window for the active recording border.

## Considered Options

- **Windows.Graphics.Capture (WGC) native Rust encoder**: Avoids spawning `ffmpeg`, but requires substantial WinRT/MediaFoundation boilerplate to match `x11grab` H.264 (`yuv420p`) output parity.
- **Killing `ffmpeg` on Windows**: Terminating the process directly (as an alternative to POSIX `SIGINT`) truncates the MP4 `moov` atom, producing unplayable files. Writing `q\n` to `ffmpeg`'s piped `stdin` and waiting with a timeout before force-killing ensures valid MP4 output.
- **Standard border window without `WDA_EXCLUDEFROMCAPTURE`**: Leaks the red recording border into the captured video on Windows; setting `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` keeps the border visible to the user yet invisible to screen capture.

## Consequences

- Linux X11 continues to use `slop`, `x11grab`, `SIGINT`, `paplay`, `xclip`, and Unix domain sockets unchanged.
- Windows uses Named Pipes for single-instance commands, `PlaySoundW` / `MessageBeep` for audio chimes, and `explorer /select` for revealing Clips—requiring no external tools on Windows beyond `ffmpeg`.
