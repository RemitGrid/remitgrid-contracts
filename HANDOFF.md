# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-27

## Status

M0 is done. M1 is in progress: every function in `SPEC.md` is written and tested (`lock`, `release`, `refund`, `get`, the views, `set_operator`, `pause`, `unpause`), and the spec's guarantees have invariant tests in `contracts/escrow/src/test/invariants.rs`. CI fails if the wasm grows past `size-budgets.json`. The escrow is deployed to testnet (`CBRSQSOEMUDTVYZXUVPS46OTNLJT4QBI55WNHZWYAR77YESI7C2HQ4FM`, `deployments/testnet.json`), from the wasm CI built.

## Next step

Release `v0.1.0`: `release.yml` (wasm and `SHA256SUMS` on a `v*` tag), CHANGELOG 0.1.0, tag and publish.

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm. With an older CLI, deploy CI's `escrow-wasm` artifact: `WASM=<file> scripts/deploy-testnet.sh`.
