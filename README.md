# remitgrid-contracts

A refundable escrow for SEP-31 sends on Stellar. A sender locks USDC for one transfer; it can only go to the receiving anchor's account once the anchor reports the transfer complete, or back to the sender if the anchor rejects it or it expires.

## Status

Just started (December 2026). Nothing is deployed yet. Milestone M0 (repo bootstrap) is in progress; the escrow contract is M1.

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

## Licence

Apache-2.0. See [LICENSE](LICENSE).
