# Working in remitgrid-contracts

For anyone changing this repo, person or coding agent.

## Read first

1. `HANDOFF.md`: where things stand and the next step.
2. `SPEC.md`: the contract's functions, errors, events and storage.
3. `docs/PRD.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`.

## Local checks (all must pass before a pull request)

```bash
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
stellar contract build --locked
python3 scripts/check-wasm-sizes.py
```

On Windows without the Visual Studio C++ build tools, set `RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-gnu` first (README, "Quick start").

## Rules

- Change `SPEC.md` first, then the code, then the tests.
- Never renumber an error code or change an event's fields after a version is tagged.
- No `unwrap()` or `expect()` on data a caller controls: return a typed error.
- `require_auth()` comes before any state change. Amounts are `i128`, never floats.
- No secrets, keys, `.env` files or build output in the repo. Testnet only.
- One logical change per pull request, in Conventional Commits.
