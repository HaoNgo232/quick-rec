# 07: Visible Desktop Backdrop for Windows Capture Region Overlay

**What to build:** Ensure the desktop and open windows remain clearly visible beneath the dimmed Capture Region Overlay on Windows instead of rendering an opaque solid black screen when initiating region capture.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Triggering `Record Region` on Windows displays the current desktop contents underneath the semi-transparent dimmed scrim rather than an opaque `#000000` background.
- [ ] The main Vault window is hidden before capturing the backdrop so it does not obscure the user's target windows unless intended.
- [ ] The instruction pill, crosshair cursor, red Capture Region border, live dimensions badge (`W × H`), and `Esc` cancellation continue to work without visual artifacts.
- [ ] Automated test verifies the Capture Region Overlay accepts a backdrop image and preserves region selection and cancellation behavior.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
