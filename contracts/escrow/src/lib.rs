//! Escrow: holds an asset for one SEP-31 transfer until it is released to the
//! receiving anchor or refunded to the sender.
//!
//! See `SPEC.md`, section "`escrow` contract".
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token::TokenClient,
    Address, BytesN, Env,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_EXTEND_TO: u32 = 90 * DAY_IN_LEDGERS;
const TRANSFER_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TRANSFER_EXTEND_TO: u32 = 90 * DAY_IN_LEDGERS;
const MAX_LOCK_SECONDS: u64 = 30 * 24 * 60 * 60;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    DuplicateTransfer = 2,
    ExpiryInPast = 3,
    ExpiryTooFar = 4,
    Paused = 5,
    TransferNotFound = 6,
    NotLocked = 7,
    Expired = 8,
    NotExpired = 9,
    Unauthorized = 10,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Locked,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transfer {
    pub sender: Address,
    pub amount: i128,
    pub receiving_account: Address,
    pub expires_at: u64,
    pub status: Status,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Locked {
    #[topic]
    pub transfer_id: BytesN<32>,
    #[topic]
    pub sender: Address,
    pub amount: i128,
    pub receiving_account: Address,
    pub expires_at: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Released {
    #[topic]
    pub transfer_id: BytesN<32>,
    pub amount: i128,
    pub receiving_account: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refunded {
    #[topic]
    pub transfer_id: BytesN<32>,
    pub amount: i128,
    pub sender: Address,
    pub by_operator: bool,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorSet {
    pub operator: Address,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Paused {}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unpaused {}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Operator,
    Asset,
    Paused,
    Transfer(BytesN<32>),
}

#[contract]
pub struct Escrow;

#[contractimpl]
impl Escrow {
    pub fn __constructor(env: Env, admin: Address, operator: Address, asset: Address) {
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Operator, &operator);
        s.set(&DataKey::Asset, &asset);
        bump_instance(&env);
    }

    pub fn admin(env: Env) -> Address {
        read_address(&env, &DataKey::Admin)
    }

    pub fn operator(env: Env) -> Address {
        read_address(&env, &DataKey::Operator)
    }

    pub fn asset(env: Env) -> Address {
        read_address(&env, &DataKey::Asset)
    }

    pub fn paused(env: Env) -> bool {
        bump_instance(&env);
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    /// Replaces the operator. Admin only.
    pub fn set_operator(env: Env, new_operator: Address) {
        read_address(&env, &DataKey::Admin).require_auth();
        env.storage()
            .instance()
            .set(&DataKey::Operator, &new_operator);
        OperatorSet {
            operator: new_operator,
        }
        .publish(&env);
    }

    /// Stops new locks. `release` and `refund` keep working. Admin only.
    pub fn pause(env: Env) {
        set_paused(&env, true);
        Paused {}.publish(&env);
    }

    /// Allows new locks again. Admin only.
    pub fn unpause(env: Env) {
        set_paused(&env, false);
        Unpaused {}.publish(&env);
    }

    /// Moves `amount` of the asset from `sender` into the contract.
    pub fn lock(
        env: Env,
        sender: Address,
        transfer_id: BytesN<32>,
        amount: i128,
        receiving_account: Address,
        expires_at: u64,
    ) -> Result<(), Error> {
        sender.require_auth();
        if Self::paused(env.clone()) {
            return Err(Error::Paused);
        }
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let now = env.ledger().timestamp();
        if expires_at <= now {
            return Err(Error::ExpiryInPast);
        }
        if expires_at - now > MAX_LOCK_SECONDS {
            return Err(Error::ExpiryTooFar);
        }
        let key = DataKey::Transfer(transfer_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::DuplicateTransfer);
        }

        env.storage().persistent().set(
            &key,
            &Transfer {
                sender: sender.clone(),
                amount,
                receiving_account: receiving_account.clone(),
                expires_at,
                status: Status::Locked,
            },
        );
        bump_transfer(&env, &key);
        TokenClient::new(&env, &read_address(&env, &DataKey::Asset)).transfer(
            &sender,
            env.current_contract_address(),
            &amount,
        );
        Locked {
            transfer_id,
            sender,
            amount,
            receiving_account,
            expires_at,
        }
        .publish(&env);
        Ok(())
    }

    /// Pays a locked transfer to its `receiving_account`. Operator only.
    pub fn release(env: Env, transfer_id: BytesN<32>) -> Result<(), Error> {
        read_address(&env, &DataKey::Operator).require_auth();
        let key = DataKey::Transfer(transfer_id.clone());
        let mut transfer = read_transfer(&env, &key)?;
        if transfer.status != Status::Locked {
            return Err(Error::NotLocked);
        }
        if env.ledger().timestamp() >= transfer.expires_at {
            return Err(Error::Expired);
        }

        // Status first, so a re-entrant call sees `NotLocked`.
        transfer.status = Status::Released;
        env.storage().persistent().set(&key, &transfer);
        TokenClient::new(&env, &read_address(&env, &DataKey::Asset)).transfer(
            &env.current_contract_address(),
            &transfer.receiving_account,
            &transfer.amount,
        );
        Released {
            transfer_id,
            amount: transfer.amount,
            receiving_account: transfer.receiving_account,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns a locked transfer to its sender. The operator may call this at
    /// any time; the sender may from `expires_at` on. Never blocked by pause.
    pub fn refund(env: Env, caller: Address, transfer_id: BytesN<32>) -> Result<(), Error> {
        caller.require_auth();
        let key = DataKey::Transfer(transfer_id.clone());
        let mut transfer = read_transfer(&env, &key)?;
        if transfer.status != Status::Locked {
            return Err(Error::NotLocked);
        }
        let by_operator = caller == read_address(&env, &DataKey::Operator);
        if !by_operator {
            if caller != transfer.sender {
                return Err(Error::Unauthorized);
            }
            if env.ledger().timestamp() < transfer.expires_at {
                return Err(Error::NotExpired);
            }
        }

        // Status first, so a re-entrant call sees `NotLocked`.
        transfer.status = Status::Refunded;
        env.storage().persistent().set(&key, &transfer);
        TokenClient::new(&env, &read_address(&env, &DataKey::Asset)).transfer(
            &env.current_contract_address(),
            &transfer.sender,
            &transfer.amount,
        );
        Refunded {
            transfer_id,
            amount: transfer.amount,
            sender: transfer.sender,
            by_operator,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get(env: Env, transfer_id: BytesN<32>) -> Result<Transfer, Error> {
        bump_instance(&env);
        read_transfer(&env, &DataKey::Transfer(transfer_id))
    }
}

fn set_paused(env: &Env, paused: bool) {
    read_address(env, &DataKey::Admin).require_auth();
    env.storage().instance().set(&DataKey::Paused, &paused);
}

/// Reads a transfer and extends its TTL.
fn read_transfer(env: &Env, key: &DataKey) -> Result<Transfer, Error> {
    let transfer = env
        .storage()
        .persistent()
        .get(key)
        .ok_or(Error::TransferNotFound)?;
    bump_transfer(env, key);
    Ok(transfer)
}

fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_THRESHOLD, INSTANCE_EXTEND_TO);
}

fn bump_transfer(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, TRANSFER_THRESHOLD, TRANSFER_EXTEND_TO);
}

/// The constructor sets every address key, so a missing one is impossible.
fn read_address(env: &Env, key: &DataKey) -> Address {
    bump_instance(env);
    env.storage()
        .instance()
        .get(key)
        .expect("set by the constructor")
}

#[cfg(test)]
mod test;
