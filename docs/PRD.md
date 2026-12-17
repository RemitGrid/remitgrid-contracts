# RemitGrid: product requirements

## Problem

When a business sends money abroad over SEP-31, its USDC goes to the receiving anchor before the anchor pays the recipient. If the anchor rejects the transfer or stalls, getting the money back depends on the anchor's goodwill and support queue. Existing open-source corridor engines on Stellar settle with a plain payment and have no refund guarantee.

## What RemitGrid does

It holds that USDC in a Soroban escrow for exactly one transfer. The money can only:

- go to the receiving anchor's account, once the anchor reports the transfer complete, or
- go back to the sender, when the anchor rejects it, or when the transfer expires (then the sender needs nobody's help).

A relay watches the anchor's SEP-31 status and calls `release` or `refund`. An SDK and a public tracker page let any remittance app add this.

## Users

- **Integrator:** a remittance app or corridor engine that sends SEP-31 payments.
- **Sender:** the account whose USDC is locked.
- **Recipient and support staff:** look up a transfer on the tracker and share its receipt.

## In scope for v1

The `escrow` contract; a relay for one receiving anchor (the Stellar test anchor on testnet); a TypeScript SDK; a tracker page and a demo send page. Testnet only.

## Not in v1

Quote comparison (SEP-38), deposits (SEP-24), KYC screens (SEP-12), several anchors at once, fees, mainnet.

## Milestones

| | Deliverable | Acceptance criteria |
| --- | --- | --- |
| M0 | Bootstrap | Three repos; CI green with security checks; SPEC.md and docs/API.md complete. |
| M1 | Escrow | `escrow` with tests for every error and invariant; deployed to testnet; `v0.1.0` tagged. |
| M2 | Relay on testnet | A scripted transfer against the test anchor goes lock → completed → released; a forced error ends in `refunded`; an abandoned one is refunded by the sender after expiry. |
| M3 | SDK + tracker | SDK released; tracker and demo pages live; demo video. |
| M4 | Ready for contributors | 20+ issues where outsiders can help; threat model. |

## Risks

- Money transmission is regulated. RemitGrid is a tool for licensed anchors and integrators and stays on testnet until there is legal advice.
- An anchor can report `completed` falsely. The escrow trusts the operator's relay for that, and the threat model will say so.
