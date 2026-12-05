# 05: Enlarge Recording Session Pill Stop Button Target

**What to build:** Increase the floating Recording Session pill and its `Stop` button hit target height so users can click to stop an active Recording Session comfortably without misclicking.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The Recording Session pill `Stop` button height is increased to at least `28px–30px` (within an appropriately proportioned pill container, e.g. `40px` tall).
- [ ] Visual alignment of the recording indicator dot, elapsed timer, and `Stop` button remains centered and balanced.
- [ ] `Stop` button retains its `button` accessibility role and label.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
