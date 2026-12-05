# 02: Reject Empty 0-Byte Recording Sessions Before Vault Indexing

**What to build:** Prevent failed or `0 B` Recording Session outputs from being saved as Clips in the Vault or copied to the Deskboard, and surface a clear error toast to the user instead of `"Recording saved & path copied"`.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] When a Recording Session stops and produces a `0 B` (or missing) output file, no Clip record is inserted into the Vault.
- [ ] Any empty temporary output file left on disk is removed.
- [ ] Deskboard clipboard copy is not triggered for failed/empty output.
- [ ] An informative error toast is shown instead of `"Recording saved & path copied"`.
- [ ] Automated test covers `0 B` output handling and verifies Vault remains unchanged.

## Comments

Resolved on integration branch `feat/ux-audit-fixes-integration`. Auditor verdict GO: check/clippy/test green, 42/42 tests pass. Headless-unverifiable items (live Tab order, focus-ring pixels, backdrop pixels, UIA tree) need manual Windows spot-check.
