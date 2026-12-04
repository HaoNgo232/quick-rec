Status: ready-for-agent

# UX Audit Fixes — Layout, Accessibility, Platform Hotkeys, and Capture Reliability

## Problem Statement

A live UX audit of Quick Rec on Windows revealed five user-facing issues:

1. **Header overflow at minimum window width:** At the application's configured minimum window size (`680x480`), the header's search input and action controls exceed the available horizontal space, pushing the `Fullscreen` and `Record Region` controls off the right edge. When Clips exist in the Vault, the `Clear All` badge further compresses the search input.
2. **Broken keyboard navigation and missing accessibility metadata:** Pressing `Tab` only cycles between the search input and the main window. Primary actions (`Record Region`, `Fullscreen`, `Clear All`, `Copy Path`, `Reset to Default`, `Cancel`, `Save`) are not keyboard-focusable, icon-only actions (`Open`, `Delete`, modal close, toast dismiss) are absent from the accessibility tree, text inputs lack accessible labels, and background Vault controls remain exposed when a modal is open.
3. **Silent failure on empty Recording Sessions:** When a Recording Session produces a `0 B` output file, the application still indexes it as a Clip in the Vault, places the empty file's path on the Deskboard, and displays a false-positive `"Recording saved & path copied"` toast.
4. **Linux Hotkey Binding terminology on Windows:** The Windows UI displays `Super+Shift+F` and `Super+Shift+R` in the header and Settings modal instead of Windows-native terminology (`Win` or `Ctrl+Shift+...`).
5. **Undersized Recording Session pill target and high-friction inputs:** The floating Recording Session status pill's `Stop` button is only `24px` tall, Clip card icon buttons lack hover/focus tooltips, and Settings requires manually typing Hotkey Binding strings instead of pressing a key combination.
6. **Opaque black Capture Region Overlay on Windows:** Triggering region capture displays an opaque solid black fullscreen Overlay instead of showing the desktop underneath, preventing the user from seeing what they are framing when dragging a Capture Region.

## Solution

Deliver a cohesive set of UX, accessibility, and reliability improvements across the Vault window, Settings modal, Recording Session pill, and post-capture pipeline:

- Ensure the header fits cleanly at the minimum window size without clipping or hiding any Recording Session action, keeping the search input usable when `Clear All` is shown.
- Establish full keyboard navigability (`Tab` / `Shift+Tab`, `Enter` / `Space` activation, visible focus indicators) and complete accessibility roles/labels across all interactive controls, with proper modal isolation.
- Guard Recording Session finalization so `0 B` outputs are rejected, cleaned up, and surfaced as an error toast rather than saved to the Vault.
- Localize Hotkey Binding defaults, examples, and labels to match Windows conventions on Windows builds.
- Increase the Recording Session pill `Stop` target height, add hover/focus tooltips to icon-only Clip actions, and support direct key-combination capture in Settings.
- Capture a desktop backdrop image before showing the Capture Region Overlay on Windows so the underlying screen remains clearly visible beneath the dimmed scrim regardless of GPU driver transparency support.

## User Stories

1. As a desktop user resizing the Vault to its minimum width, I want all header controls (`Record Region`, `Fullscreen`, `Settings`, `Clear All`) to remain visible and clickable without horizontal overflow, so that I can still start a Recording Session in a compact window.
2. As a Vault user with saved Clips, I want the search bar to remain a predictable, comfortable width even when `Clear All` is visible, so that searching Clips does not feel cramped.
3. As a keyboard-only user, I want to `Tab` through the search bar, `Clear All`, `Settings`, `Record Region`, `Fullscreen`, and every Clip card action (`Copy Path`, `Open`, `Delete`), so that I can operate Quick Rec without a mouse.
4. As a keyboard-only user, I want a clear visual focus indicator on whichever control is currently focused and to activate buttons with `Enter` or `Space`, so that I always know where focus is and can trigger actions reliably.
5. As a screen-reader user, I want every button (including icon-only `Open`, `Delete`, modal close, and toast dismiss) and every text input (`Search clips...`, `Record Region` Hotkey Binding, `Record Fullscreen` Hotkey Binding) to expose an accurate role and descriptive label, so that I can understand and operate the entire interface.
6. As a keyboard or screen-reader user with the Settings or Preview modal open, I want background Vault controls to be excluded from `Tab` order and accessibility tree traversal until the modal closes, so that focus stays trapped inside the active dialog.
7. As a user whose Recording Session fails to capture video frames (producing a `0 B` file), I want Quick Rec to discard the empty output and show an error toast instead of saving a broken `0 B` Clip and claiming `"Recording saved & path copied"`, so that my Vault is not polluted with empty entries and I know immediately that capture failed.
8. As a Windows user, I want Hotkey Binding defaults, header badges, and Settings examples to use Windows key names (`Win` / `Ctrl`) rather than Linux `Super` terminology, so that instructions match my keyboard.
9. As a user ending an active Recording Session, I want the floating Recording Session pill's `Stop` button to have a taller, easier-to-hit click target, so that I can stop recording quickly without misclicking.
10. As a user configuring Hotkey Bindings in Settings, I want to press my desired key combination directly into the input field rather than typing shortcut syntax by hand, so that I cannot make formatting mistakes.
11. As a Vault user hovering or focusing icon-only Clip actions (`Open`, `Delete`), I want a clear tooltip explaining each action, so that I do not have to guess what the icons do.
12. As a Windows user initiating a Capture Region Recording Session, I want the desktop and open windows to remain visible beneath the dimmed Overlay, so that I can accurately frame the exact region I want to record.

## Implementation Decisions

- **Testing & Verification Seam:** UI layout geometry, `Tab` focus traversal, `Enter`/`Space` activation, modal focus isolation, and accessibility metadata will be verified at the Slint `AppWindow` component seam via headless software rendering (`HeadlessPlatform`) and `WindowEvent` dispatch, paired with live Windows UI Automation inspection on the built binary. Recording Session `0 B` rejection will be verified at the controller/finalization seam.
- **Responsive Header:** Adjust minimum widths and responsive compaction in the header layout so that at the minimum window size (`680x480` or updated minimum), all controls fit within the viewport. Compact or hide secondary Hotkey Binding badges inside the header CTA buttons below a width threshold before clipping primary labels.
- **Keyboard & Accessibility Uniformity:** Wrap or upgrade interactive `TouchArea` controls into reusable focusable button behavior with `accessible-role: button`, `accessible-label`, `FocusScope` key handling (`Enter`/`Space`), and a consistent focus ring. Add `accessible-label` to all `TextInput` fields and disable/hide background interaction when a modal overlay is open.
- **Empty Recording Guard:** Validate finalized Recording Session output (`file_size > 0`) before inserting into the Vault or invoking Deskboard handoff. On `0 B` output, remove the empty file and emit an error toast.
- **Platform Hotkey Presentation:** Conditionally present Windows-friendly modifier names (`Win` instead of `Super`, or `Ctrl+Shift+R` / `Ctrl+Shift+F` defaults on Windows) while preserving internal `global-hotkey` parsing compatibility.
- **Pill Ergonomics & Direct Hotkey Capture:** Enlarge the Recording Session pill height and `Stop` button hit area. Add key-press capture handling in the Settings Hotkey Binding inputs alongside clear hover/focus tooltips on Clip card icon buttons.
- **Capture Region Overlay Visibility on Windows:** Capture a primary-screen snapshot prior to displaying the fullscreen Capture Region Overlay and render it behind the semi-transparent scrim, avoiding reliance on OpenGL/WGL per-pixel window transparency on Windows.

## Testing Decisions

- **Good tests assert external behavior:** Dispatch real `WindowEvent`s (`KeyPressed`/`KeyReleased`, pointer events) and inspect resulting UI state, callback invocations, or bounding/visibility invariants rather than asserting internal Slint element names.
- **Modules to test:** Slint UI regression suite (header layout fit at minimum window size, `Tab` traversal & `Enter`/`Space` activation, modal focus isolation, accessibility properties) and backend/controller regression suite (`0 B` Recording Session rejection and Windows Hotkey Binding formatting/normalization).
- **Prior art:** Existing `AppWindow` headless tests in the UI regression test suite and settings/vault tests in the backend regression test suite.

## Out of Scope

- Redesigning the overall visual theme, color palette, or Vault grid card layout.
- Multi-monitor Capture Region coordinate changes or FFmpeg encoder pipeline changes.
- Automated UIA test runner integration in CI (manual/scripted UIA verification on Windows is sufficient).

## Further Notes

- All user-facing UI copy, tooltips, accessible labels, and toast messages must remain strictly in English per repository guidelines.
- Use project Glossary terms (`Capture Region`, `Recording Session`, `Overlay`, `Hotkey Binding`, `Clip`, `Vault`, `Deskboard`) across all tickets and UI copy.
