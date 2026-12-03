---
status: accepted
---
# Migrate from Tauri v2 + React/WebView to Pure Rust + Slint

Quick Rec previously used Tauri v2 with a React/Tailwind frontend rendered inside a system WebView (WebKitGTK on Linux, WebView2 on Windows). We decided to migrate the entire application to Pure Rust with Slint as the native UI toolkit.

## Considered Options

- **Keep Tauri v2 + React**: Preserves existing UI code, but carries high idle memory overhead from the embedded WebView process, slower cold startup, and platform-specific WebView quirks (such as WebKitGTK's HTTP 206 byte-range requirement for local MP4 playback and glyph ghosting on dynamic buttons).
- **Pure Rust + Slint**: Eliminates the WebView runtime and Node/Bun frontend build chain, producing a single native binary with low idle memory footprint and instant startup for a background tray utility.

## Consequences

- Frontend UI components are rewritten in `.slint` declarative markup, removing `src/` (React/TypeScript) and `src-tauri/` once parity is reached.
- Because Slint has no built-in video playback widget, in-app Clip preview requires a dedicated frame-streaming strategy (see [ADR-0002](0002-ffmpeg-frame-preview.md)).
