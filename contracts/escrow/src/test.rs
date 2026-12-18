extern crate std;

use super::*;
use soroban_sdk::testutils::{Address as _, Events as _, Ledger as _};
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use soroban_sdk::Event as _;

const NOW: u64 = 1_000_000;
const HOUR: u64 = 3_600;

struct Fixture<'a> {
    env: Env,
    admin: Address,
    operator: Address,
    sender: Address,
    receiver: Address,
    token: TokenClient<'a>,
    escrow: EscrowClient<'a>,
}

/// An escrow at time `NOW` with a sender holding 1,000 units. Auth is not mocked.
fn setup<'a>() -> Fixture<'a> {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);
    let asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    StellarAssetClient::new(&env, &asset)
        .mock_all_auths()
        .mint(&sender, &1_000);
    let id = env.register(Escrow, (&admin, &operator, &asset));
    Fixture {
        token: TokenClient::new(&env, &asset),
        escrow: EscrowClient::new(&env, &id),
        env,
        admin,
        operator,
        sender,
        receiver,
    }
}

impl Fixture<'_> {
    fn id(&self, n: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[n; 32])
    }

    /// The error `lock` returns for this amount and expiry, with auth mocked.
    fn lock_err(&self, amount: i128, expires_at: u64) -> Error {
        let result = self.escrow.mock_all_auths().try_lock(
            &self.sender,
            &self.id(1),
            &amount,
            &self.receiver,
            &expires_at,
        );
        result.unwrap_err().unwrap()
    }
}

#[test]
fn constructor_stores_roles_and_starts_unpaused() {
    let f = setup();

    assert_eq!(f.escrow.admin(), f.admin);
    assert_eq!(f.escrow.operator(), f.operator);
    assert_eq!(f.escrow.asset(), f.token.address);
    assert!(!f.escrow.paused());
}

#[test]
fn get_of_an_unknown_transfer_fails() {
    let f = setup();

    assert_eq!(f.escrow.try_get(&f.id(1)), Err(Ok(Error::TransferNotFound)));
}

#[test]
fn lock_moves_the_amount_into_escrow_and_stores_the_transfer() {
    let f = setup();

    f.escrow
        .mock_all_auths()
        .lock(&f.sender, &f.id(1), &400, &f.receiver, &(NOW + HOUR));

    assert_eq!(f.token.balance(&f.sender), 600);
    assert_eq!(f.token.balance(&f.escrow.address), 400);
    assert_eq!(f.token.balance(&f.receiver), 0);
    assert_eq!(
        f.escrow.get(&f.id(1)),
        Transfer {
            sender: f.sender.clone(),
            amount: 400,
            receiving_account: f.receiver.clone(),
            expires_at: NOW + HOUR,
            status: Status::Locked,
        }
    );
}

#[test]
fn lock_without_the_senders_auth_fails() {
    let f = setup();

    let result = f
        .escrow
        .try_lock(&f.sender, &f.id(1), &400, &f.receiver, &(NOW + HOUR));

    assert!(result.is_err());
    assert_eq!(f.token.balance(&f.sender), 1_000);
}

#[test]
fn lock_while_paused_fails() {
    let f = setup();
    // Set directly: `pause` is not implemented yet.
    f.env.as_contract(&f.escrow.address, || {
        f.env.storage().instance().set(&DataKey::Paused, &true);
    });

    assert_eq!(f.lock_err(400, NOW + HOUR), Error::Paused);
}

#[test]
fn lock_of_zero_or_a_negative_amount_fails() {
    let f = setup();

    assert_eq!(f.lock_err(0, NOW + HOUR), Error::InvalidAmount);
    assert_eq!(f.lock_err(-1, NOW + HOUR), Error::InvalidAmount);
}

#[test]
fn lock_expiring_now_or_earlier_fails() {
    let f = setup();

    assert_eq!(f.lock_err(400, NOW), Error::ExpiryInPast);
    assert_eq!(f.lock_err(400, 0), Error::ExpiryInPast);
}

#[test]
fn lock_may_last_30_days_and_not_a_second_more() {
    let f = setup();
    let limit = NOW + MAX_LOCK_SECONDS;

    assert_eq!(f.lock_err(400, limit + 1), Error::ExpiryTooFar);
    assert_eq!(f.lock_err(400, u64::MAX), Error::ExpiryTooFar);
    f.escrow
        .mock_all_auths()
        .lock(&f.sender, &f.id(1), &400, &f.receiver, &limit);
}

#[test]
fn lock_with_a_used_id_fails_and_moves_nothing() {
    let f = setup();
    f.escrow
        .mock_all_auths()
        .lock(&f.sender, &f.id(1), &400, &f.receiver, &(NOW + HOUR));

    assert_eq!(f.lock_err(100, NOW + HOUR), Error::DuplicateTransfer);
    assert_eq!(f.token.balance(&f.sender), 600);
    assert_eq!(f.escrow.get(&f.id(1)).amount, 400);
}

#[test]
fn lock_publishes_the_locked_event() {
    let f = setup();

    f.escrow
        .mock_all_auths()
        .lock(&f.sender, &f.id(1), &400, &f.receiver, &(NOW + HOUR));

    // Read before any other call: only the last call's events are kept.
    let events = f.env.events().all().filter_by_contract(&f.escrow.address);
    let expected = Locked {
        transfer_id: f.id(1),
        sender: f.sender.clone(),
        amount: 400,
        receiving_account: f.receiver.clone(),
        expires_at: NOW + HOUR,
    };
    assert_eq!(events, [expected.to_xdr(&f.env, &f.escrow.address)]);
}
