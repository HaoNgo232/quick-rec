# 02: Slint Vault Shell & Live Clip Catalog

**What to build:** Build the main Slint `AppWindow` with 1-1 visual and behavioral parity with the React Vault—Header (brand, search input with clear button, Clear All with total Vault size, recording controls), responsive Vault grid of Clip cards (thumbnail, duration, resolution, timestamp, size, Copy Path, Open, Delete), and bottom Toast with 5-second Undo for Delete and Clear All—wired to the `Vault` and `Deskboard` backend.

**Blocked by:** 01: Root Crate, Platform Seam & Vault Parity

**Status:** resolved

- [ ] Slint UI compiles and renders the dark zinc/red theme matching the existing Vault layout
- [ ] Search filters Clips by filename or timestamp and supports clearing the query
- [ ] Copy Path copies the Clip path via Deskboard and shows copied feedback on the card
- [ ] Delete and Clear All remove items optimistically with a 5-second Undo toast before committing deletion on disk and in the Vault
- [ ] Empty states display for both an empty Vault and zero search matches

## Answer

Implemented in `ui/app.slint`, `header.slint`, `vault_grid.slint`, `clip_card.slint`, and `toast.slint`, wired by the App Controller in `src/main.rs`. Search filters by filename/timestamp with a clear button; Copy Path uses Deskboard; Delete/Clear All are optimistic with a 5-second Undo toast; both empty states render. Covered by `tests/ui_regression.rs`.
