# Handoff

The state of this repo for whoever works on it next. Rewrite it at the end of a working session; keep it under one screen.

Last updated: 2026-12-29

## Status

M0 and M1 are done. `v0.1.0` is released (wasm and `SHA256SUMS`, built by `release.yml`; same SHA-256 as the testnet deployment). Every function in `SPEC.md` is written and tested (`lock`, `release`, `refund`, `get`, the views, `set_operator`, `pause`, `unpause`), and the spec's guarantees have invariant tests in `contracts/escrow/src/test/invariants.rs`. CI fails if the wasm grows past `size-budgets.json`. The escrow is deployed to testnet (`CBRSQSOEMUDTVYZXUVPS46OTNLJT4QBI55WNHZWYAR77YESI7C2HQ4FM`, `deployments/testnet.json`).

## Next step

M2 starts in `remitgrid-relay`: the SEP-1 `stellar.toml` client with recorded-response tests. Nothing is queued in this repo.

## Things that will bite you

- On Windows, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu`, or rustup starts downloading the MSVC toolchain.
- The build needs Stellar CLI 30.1.0; older versions cannot build soroban-sdk 30 wasm. With an older CLI, deploy CI's `escrow-wasm` artifact: `WASM=<file> scripts/deploy-testnet.sh`.
