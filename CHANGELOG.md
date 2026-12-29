# Changelog

All notable changes to this repo are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-29

The first release: the complete `escrow` contract of milestone M1, deployed to testnet. Unaudited, testnet only.

### Changed

- `soroban-sdk` 30.0.0 and Stellar CLI 30.1.0 (were 29.0.1 and 28.1.0).

### Added

- `scripts/deploy-testnet.sh` and the first testnet deployment (`deployments/testnet.json`).
- A release workflow that attaches the wasm and `SHA256SUMS` to a `v*` tag.
- A wasm size budget (`size-budgets.json`), checked in CI after the build.
- Invariant tests: where the operator can send money, no release from `expires_at` on, the sender's refund without anyone's help, and re-entrant payouts.
- `set_operator`, `pause` and `unpause` with the `operator_set`, `paused` and `unpaused` events.
- `refund` with the `NotExpired` and `Unauthorized` errors and the `refunded` event.
- `release` with its errors and the `released` event.
- `lock` with its errors and the `locked` event, and the `get` view.
- `AGENTS.md`, `HANDOFF.md`, issue forms and a pull request template.
- `escrow` crate: Cargo workspace, constructor and the `admin`, `operator`, `asset` and `paused` views.
- `SPEC.md` for the `escrow` contract.
- Project docs: contributing guide, security policy, code of conduct, PRD, architecture and decisions.
