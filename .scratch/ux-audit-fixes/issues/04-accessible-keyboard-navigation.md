# 04: Full Keyboard Navigation, Focus Isolation, and Accessibility Labels

**What to build:** Make every interactive control in the Vault header, Clip cards, Settings modal, and Toast keyboard-accessible (`Tab` / `Shift+Tab`, `Enter` / `Space` with visible focus ring), expose proper `button` roles and labels to Windows UI Automation, label all `TextInput` fields, and trap focus inside open modals.

**Blocked by:** 01: Responsive Header Layout Within Minimum Window Width

**Status:** ready-for-agent

- [ ] `Tab` traverses all interactive controls in logical order: search input, `Clear All` (when visible), `Settings`, `Record Region` / `Stop Recording`, `Fullscreen`, and Clip card actions (`Copy Path`, `Open`, `Delete`).
- [ ] Every interactive control (including icon-only `Open`, `Delete`, modal close `×`, and toast dismiss `×`) exposes `accessible-role: button` and a descriptive `accessible-label` in UIA.
- [ ] All `TextInput` fields (`Search clips...`, `Record Region` Hotkey Binding, `Record Fullscreen` Hotkey Binding) expose non-empty `accessible-label` values.
- [ ] Focused buttons display a clear visual focus ring and activate on `Enter` or `Space`.
- [ ] When `Settings` or `Preview` modal is open, background Vault controls are excluded from `Tab` traversal and focus stays within the modal.
- [ ] Regression tests verify `Tab` navigation, `Enter`/`Space` activation, and modal focus isolation.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
