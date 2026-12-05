# 03: Platform-Appropriate Hotkey Binding Labels on Windows

**What to build:** Replace Linux `Super` modifier terminology with Windows-native Hotkey Binding labels and examples on Windows builds, so header badges and Settings guidance match the user's keyboard.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] On Windows, default Hotkey Binding display labels, Settings examples, and fallback notes use `Win` / `Ctrl` terminology instead of `Super`.
- [ ] Existing saved `Super+Shift+...` or `Win+Shift+...` user configurations continue to parse and register without breaking backward compatibility.
- [ ] Header `Record Region` and `Fullscreen` Hotkey Binding badges reflect the active Windows-formatted bindings.
- [ ] Automated unit tests verify Windows vs Unix Hotkey Binding formatting and normalization.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
