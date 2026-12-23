# remitgrid-contracts specification

The public surface of this repo. Change this file first, in its own commit, then the code, then the tests. Never renumber an error code or change an event's fields after a version is tagged; append instead.

The **M** column says which milestone implements each function.

## What this design guarantees

1. **Funds go to one of two places.** Locked funds can only go to the `receiving_account` the sender chose, or back to the sender. No role can send them anywhere else.
2. **Nothing is released late.** `release` fails from `expires_at` on. After that the only way out is a refund.
3. **The sender never needs permission to leave.** From `expires_at` on, the sender alone can call `refund`.
4. **Pause stops new money, never refunds.** `pause` blocks `lock` only.
5. **Nothing personal is on chain.** A transfer is keyed by a 32-byte hash (below), never by a name, phone number or the anchor's own id.

## Build and versions

| Item | Version |
| --- | --- |
| Rust | 1.100.0, pinned in `rust-toolchain.toml` |
| soroban-sdk | 30.0.0 |
| Target | `wasm32v1-none` |
| Stellar CLI | 30.1.0 (`stellar contract build`) |

## Units

| Quantity | Type | Unit |
| --- | --- | --- |
| Amounts | `i128` | the asset's smallest unit (1 USDC = 10,000,000) |
| Times | `u64` | Unix seconds, compared with `env.ledger().timestamp()` |
| `transfer_id` | `BytesN<32>` | `sha256(anchor_home_domain + "|" + anchor_transaction_id)`, computed off-chain |

## Constants

| Name | Value | Purpose |
| --- | --- | --- |
| `MAX_LOCK_SECONDS` | 2,592,000 (30 days) | furthest `expires_at` may be from now |
| `DAY_IN_LEDGERS` | 17,280 | about one day at 5-second ledgers |
| `INSTANCE_THRESHOLD` / `INSTANCE_EXTEND_TO` | 30 / 90 days in ledgers | instance TTL, extended on every call |
| `TRANSFER_THRESHOLD` / `TRANSFER_EXTEND_TO` | 30 / 90 days in ledgers | a transfer's TTL, extended on every read or write of it; longer than `MAX_LOCK_SECONDS`, so a locked transfer cannot be archived before it expires |

## `escrow` contract

### Storage

| Key | Storage | Value |
| --- | --- | --- |
| `Admin` | instance | `Address` |
| `Operator` | instance | `Address`, the relay's key |
| `Asset` | instance | `Address` of the Stellar Asset Contract held in escrow |
| `Paused` | instance | `bool`, absent means `false` |
| `Transfer(BytesN<32>)` | persistent | `Transfer` |

```text
Transfer {
    sender: Address,
    amount: i128,
    receiving_account: Address,
    expires_at: u64,
    status: Status,          // Locked | Released | Refunded
}
```

### Functions

| Function | Auth | M | Behaviour |
| --- | --- | --- | --- |
| `__constructor(admin, operator, asset)` | none | M1 | stores the three addresses |
| `lock(sender, transfer_id, amount, receiving_account, expires_at)` | sender | M1 | moves `amount` of the asset from `sender` to the contract and stores the transfer as `Locked` |
| `release(transfer_id)` | operator | M1 | pays `amount` to `receiving_account`; status `Released` |
| `refund(caller, transfer_id)` | caller: the operator at any time, or the sender from `expires_at` on | M1 | pays `amount` back to `sender`; status `Refunded` |
| `get(transfer_id) -> Transfer` | view | M1 | the stored transfer |
| `admin() -> Address`, `operator() -> Address`, `asset() -> Address`, `paused() -> bool` | view | M1 | current values |
| `set_operator(new_operator)` | admin | M1 | replaces the operator |
| `pause()`, `unpause()` | admin | M1 | sets `Paused` |

Checks happen in this order, and the first failing one is returned:

- `lock`: `Paused`, `InvalidAmount` (`amount <= 0`), `ExpiryInPast` (`expires_at <= now`), `ExpiryTooFar` (`expires_at > now + MAX_LOCK_SECONDS`), `DuplicateTransfer` (any transfer with this id, whatever its status).
- `release`: `TransferNotFound`, `NotLocked`, `Expired` (`now >= expires_at`).
- `refund`: `TransferNotFound`, `NotLocked`, then by caller: the operator passes; the sender gets `NotExpired` if `now < expires_at`; anyone else gets `Unauthorized`.
- `get`: `TransferNotFound`.

`set_operator`, `pause` and `unpause` need the stored admin's auth and have no errors of their own: pausing a paused contract, or unpausing an unpaused one, succeeds and publishes the event again. A new operator takes over at once, and the old one can no longer `release` or refund early.

`require_auth()` is called on the address whose authority is used before any state changes. The Soroban host refuses a call back into a contract that is still running, so a token cannot re-enter the escrow. As a second barrier, status is written before the token transfer out: if such a call did run, it would see `NotLocked`.

### Errors

| Code | Name |
| --- | --- |
| 1 | `InvalidAmount` |
| 2 | `DuplicateTransfer` |
| 3 | `ExpiryInPast` |
| 4 | `ExpiryTooFar` |
| 5 | `Paused` |
| 6 | `TransferNotFound` |
| 7 | `NotLocked` |
| 8 | `Expired` |
| 9 | `NotExpired` |
| 10 | `Unauthorized` |

### Events

| Event | Topics | Data |
| --- | --- | --- |
| `locked` | `transfer_id`, `sender` | `amount`, `receiving_account`, `expires_at` |
| `released` | `transfer_id` | `amount`, `receiving_account` |
| `refunded` | `transfer_id` | `amount`, `sender`, `by_operator: bool` |
| `operator_set` | | `operator` |
| `paused` | | |
| `unpaused` | | |
