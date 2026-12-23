# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-23

## Status

M0 is done. M1 is in progress: every function in `SPEC.md` is written and tested (`lock`, `release`, `refund`, `get`, the views, `set_operator`, `pause`, `unpause`), and the spec's guarantees have invariant tests in `contracts/escrow/src/test/invariants.rs`. CI fails if the wasm grows past `size-budgets.json`. Nothing is deployed.

## Next step

Deploy to testnet: `scripts/deploy-testnet.sh`, `deployments/testnet.json` and a "Deployed" section in the README.

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm.
