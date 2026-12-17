//! Escrow: holds an asset for one SEP-31 transfer until it is released to the
//! receiving anchor or refunded to the sender.
//!
//! See `SPEC.md`, section "`escrow` contract".
#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_EXTEND_TO: u32 = 90 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Operator,
    Asset,
    Paused,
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
}

fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_THRESHOLD, INSTANCE_EXTEND_TO);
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
