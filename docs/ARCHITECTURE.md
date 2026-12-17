# Architecture

RemitGrid has three repos. This one holds the on-chain part.

| Repo | What it holds |
| --- | --- |
| **remitgrid-contracts** (this repo) | The `escrow` Soroban contract |
| remitgrid-relay | Watches the receiving anchor's SEP-31 status and calls `release` or `refund` |
| remitgrid-web | TypeScript SDK, public tracker page and testnet demo |

## Flow

```mermaid
sequenceDiagram
  participant I as Integrator app
  participant E as escrow (this repo)
  participant R as remitgrid-relay
  participant A as Receiving anchor (SEP-31)
  I->>A: SEP-31 POST /transactions (anchor tx id)
  I->>E: lock(transfer_id, amount, receiving_account, expires_at)
  I->>R: watch(transfer_id, anchor tx id)
  R->>A: GET /transactions/:id
  A-->>R: completed | error
  R->>E: release(transfer_id) or refund(transfer_id)
```

## Trust boundaries

- **Sender:** signs `lock`. Can call `refund` alone once `expires_at` has passed.
- **Operator** (the relay's key): can call `release` and `refund` before expiry. Can never choose where money goes: `release` pays the `receiving_account` the sender set, `refund` pays the sender.
- **Admin:** can change the operator and pause new locks. Pause never blocks refunds.
- **Anchor:** off-chain. The contract never calls it; the relay reports what it says.

## State

One record per `transfer_id` (a 32-byte hash of the anchor's home domain and transaction id, so no personal data is on-chain): sender, amount, receiving account, expiry, status (`Locked`, `Released`, `Refunded`). Exact storage keys and TTLs are in `SPEC.md`.

## Dependencies

`soroban-sdk` only. The asset is any Stellar Asset Contract token, USDC on testnet.
