# Quick Rec Feature Map

Shared vocabulary of user-facing screens, modals, and flows for agents and QA.

## Windows & Modals

1. **Vault Window (`AppWindow`)**
   - **Header**: Brand title ("Quick Rec" + "Vault"), Search input + Clear (`X`) button, Settings button, `Clear All` button (shows total Vault size), and Recording controls (`Record Region` + `Fullscreen` when idle, `Stop Recording` when active, showing active Hotkey Bindings).
   - **Vault Grid**: Scrollable grid of Clip cards (thumbnail, duration badge, timestamp, resolution, file size, `Copy Path`, `Open/Preview`, `Delete`), plus empty states ("No clips yet" and "No matching clips" with `Clear Search`).
   - **Toast**: Bottom-centered notification with message, optional `Undo` button (5-second window for Delete / Clear All), and dismiss `X`.
2. **Preview Modal (`PreviewModal`)**
   - Video frame canvas (`Image`), Play/Pause toggle (`Space`), `Reveal in folder`, `Open External` fallback, and Close (`Esc` / `X`).
3. **Settings Modal (`SettingsModal`)**
   - Region Hotkey Binding input/selector, Fullscreen Hotkey Binding input/selector, active fallback status indicator, `Reset Defaults`, `Cancel`, and `Save`.
4. **Capture Region Overlay (`RegionOverlay`)**
   - Fullscreen transparent window with crosshair cursor, drag-to-select rectangle, live `WxH` dimensions badge, and `Esc` to cancel.
5. **Active Recording Overlay**
   - Click-through, always-on-top red border framing the active Capture Region (excluded from capture via `WDA_EXCLUDEFROMCAPTURE` on Windows).
6. **System Tray Menu**
   - `Record Region (<active hotkey>)`, `Record Fullscreen (<active hotkey>)`, `History Vault`, `Quit Quick Rec`.
