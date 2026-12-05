# 01: Responsive Header Layout Within Minimum Window Width

**What to build:** Ensure the Vault header fits cleanly inside the application's minimum window width (`680x480`) without clipping or pushing `Settings`, `Record Region`, or `Fullscreen` off-screen, even when `Clear All` is visible.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] At `680x480`, all header controls (`Quick Rec`, `VAULT`, search input, `Clear All` when clips exist, `Settings`, `Record Region`, `Fullscreen`) remain fully within the window bounds (`right <= window_width`).
- [ ] Primary labels (`Record Region`, `Fullscreen`) are never truncated or pushed off-screen at minimum window width (secondary Hotkey Binding badges may compact/hide below a narrow width threshold if needed).
- [ ] Search input remains usable at minimum width and does not collapse below a readable width when `Clear All` is displayed.
- [ ] Regression test verifies header bounds at minimum window size with both empty and populated Vault states.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
