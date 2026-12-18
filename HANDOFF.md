# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-18

## Status

M0 is done. M1 is in progress: `lock` (with its errors and event) and `get` work and are tested. Nothing is deployed.

## Next step

Implement `release` with its errors and the `released` event, with tests (`SPEC.md`).

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm.
