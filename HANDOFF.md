# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-22

## Status

M0 is done. M1 is in progress: every function in `SPEC.md` is written and tested (`lock`, `release`, `refund`, `get`, the views, `set_operator`, `pause`, `unpause`). Nothing is deployed.

## Next step

Add invariant tests (the operator can only pay the receiving account or the sender; no release from `expires_at` on; a re-entrant call sees `NotLocked`) and a wasm size budget script with its CI step.

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm.
