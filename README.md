# remitgrid-contracts

A refundable escrow for SEP-31 sends on Stellar. A sender locks USDC for one transfer; it can only go to the receiving anchor's account once the anchor reports the transfer complete, or back to the sender if the anchor rejects it or it expires.

## Status

Just started (December 2026). The escrow is deployed to testnet; it is unaudited and nothing here runs on mainnet. Milestone M1 (the escrow contract) is done and released as [v0.1.0](https://github.com/RemitGrid/remitgrid-contracts/releases/tag/v0.1.0): the spec is in [SPEC.md](SPEC.md) and every function in it is written and tested: `lock`, `release`, `refund`, `get`, the read-only views and the admin's `set_operator`, `pause` and `unpause`. The guarantees in the spec have their own [invariant tests](contracts/escrow/src/test/invariants.rs). See the [roadmap](roadmap.md).

## Deployed

Testnet, 2026-12-27. All ids are in [deployments/testnet.json](deployments/testnet.json).

| What | Id |
| --- | --- |
| `escrow` contract | [`CBRSQSOEMUDTVYZXUVPS46OTNLJT4QBI55WNHZWYAR77YESI7C2HQ4FM`](https://lab.stellar.org/r/testnet/contract/CBRSQSOEMUDTVYZXUVPS46OTNLJT4QBI55WNHZWYAR77YESI7C2HQ4FM) |
| Asset: a test `USDC` with no value | `CCKPICC3VT3GZT5SAVT5Q2WNOSVXW5Y75FFDAOHNOOEXBOWYVA5Z4B72` |

The deployed wasm is the one attached to [v0.1.0](https://github.com/RemitGrid/remitgrid-contracts/releases/tag/v0.1.0) (same SHA-256). To deploy your own copy, run `scripts/deploy-testnet.sh`.

## How it works

```mermaid
sequenceDiagram
  participant I as Integrator app
  participant E as escrow contract
  participant R as remitgrid-relay
  participant A as Receiving anchor (SEP-31)
  I->>A: SEP-31 POST /transactions
  I->>E: lock(transfer_id, amount, receiving_account, expires_at)
  R->>A: poll transaction status
  R->>E: release(transfer_id) or refund(transfer_id)
```

## Quick start

Requirements: [Rust via rustup](https://rustup.rs) and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 30.1.0. `rust-toolchain.toml` makes rustup install Rust 1.100.0 with the `wasm32v1-none` target on first use.

```bash
git clone https://github.com/RemitGrid/remitgrid-contracts.git
cd remitgrid-contracts
cargo test
cargo clippy --all-targets -- -D warnings
stellar contract build --locked     # wasm in target/wasm32v1-none/release/
python3 scripts/check-wasm-sizes.py # compare with size-budgets.json
```

On Windows without the Visual Studio C++ build tools, use the GNU toolchain for the same Rust version:

```powershell
rustup toolchain install 1.100.0-x86_64-pc-windows-gnu --target wasm32v1-none --component rustfmt --component clippy
$env:RUSTUP_TOOLCHAIN = "1.100.0-x86_64-pc-windows-gnu"
```

## Docs

[SPEC.md](SPEC.md) · [PRD](docs/PRD.md) · [Architecture](docs/ARCHITECTURE.md) · [Decisions](docs/DECISIONS.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Licence

Apache-2.0. See [LICENSE](LICENSE).
