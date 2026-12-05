# 06: Direct Hotkey Capture in Settings and Clip Card Action Tooltips

**What to build:** Allow users to press a key combination directly into the Settings Hotkey Binding inputs instead of manually typing shortcut strings, and display clear hover/focus tooltips on icon-only Clip card actions (`Open`, `Delete`).

**Blocked by:** 03: Platform-Appropriate Hotkey Binding Labels on Windows, 04: Full Keyboard Navigation, Focus Isolation, and Accessibility Labels

**Status:** ready-for-agent

- [ ] Focusing a Hotkey Binding field in Settings and pressing a modifier + key combination (e.g. `Ctrl+Shift+R`, `Alt+F9`) captures and formats the binding automatically.
- [ ] Pressing `Escape` while a Settings modal is open continues to cancel without overwriting the saved Hotkey Binding.
- [ ] Hovering or keyboard-focusing the icon-only `Open` and `Delete` buttons on a Clip card displays a clear English tooltip describing the action.
- [ ] Regression tests verify key-combination capture formatting and `Escape` cancellation.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
