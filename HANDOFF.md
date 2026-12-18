# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-18

## Status

M0 is nearly done: spec, workspace, constructor, views, CI and security checks, templates. Nothing is deployed.

## Next step

M1: implement `lock` with its errors and the `locked` event (`SPEC.md`).

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm.
