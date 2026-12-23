extern crate std;

mod invariants;

use super::*;
use soroban_sdk::testutils::{Address as _, Events as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use soroban_sdk::{Event as _, IntoVal as _};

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
    f.escrow.mock_all_auths().pause();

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

impl Fixture<'_> {
    /// Locks 400 units as transfer 1, expiring in an hour.
    fn locked(&self) -> BytesN<32> {
        let id = self.id(1);
        self.escrow
            .mock_all_auths()
            .lock(&self.sender, &id, &400, &self.receiver, &(NOW + HOUR));
        id
    }

    fn release_err(&self, id: &BytesN<32>) -> Error {
        let result = self.escrow.mock_all_auths().try_release(id);
        result.unwrap_err().unwrap()
    }
}

#[test]
fn release_pays_the_receiving_account_and_marks_the_transfer_released() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR - 1);

    f.escrow.mock_all_auths().release(&id);

    assert_eq!(f.token.balance(&f.receiver), 400);
    assert_eq!(f.token.balance(&f.escrow.address), 0);
    assert_eq!(f.escrow.get(&id).status, Status::Released);
}

#[test]
fn release_needs_the_operator_and_nobody_else_will_do() {
    let f = setup();
    let id = f.locked();

    for other in [&f.sender, &f.admin, &f.receiver] {
        let result = f
            .escrow
            .mock_auths(&[MockAuth {
                address: other,
                invoke: &MockAuthInvoke {
                    contract: &f.escrow.address,
                    fn_name: "release",
                    args: (&id,).into_val(&f.env),
                    sub_invokes: &[],
                },
            }])
            .try_release(&id);
        assert!(result.is_err());
    }
    assert_eq!(f.token.balance(&f.escrow.address), 400);
}

#[test]
fn release_of_an_unknown_transfer_fails() {
    let f = setup();

    assert_eq!(f.release_err(&f.id(9)), Error::TransferNotFound);
}

#[test]
fn release_twice_fails_and_pays_once() {
    let f = setup();
    let id = f.locked();
    f.escrow.mock_all_auths().release(&id);

    assert_eq!(f.release_err(&id), Error::NotLocked);
    assert_eq!(f.token.balance(&f.receiver), 400);
}

#[test]
fn release_from_the_expiry_time_on_fails() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR);

    assert_eq!(f.release_err(&id), Error::Expired);
    assert_eq!(f.token.balance(&f.escrow.address), 400);
    assert_eq!(f.escrow.get(&id).status, Status::Locked);
}

#[test]
fn release_publishes_the_released_event() {
    let f = setup();
    let id = f.locked();

    f.escrow.mock_all_auths().release(&id);

    let events = f.env.events().all().filter_by_contract(&f.escrow.address);
    let expected = Released {
        transfer_id: id,
        amount: 400,
        receiving_account: f.receiver.clone(),
    };
    assert_eq!(events, [expected.to_xdr(&f.env, &f.escrow.address)]);
}

impl Fixture<'_> {
    fn refund_err(&self, caller: &Address, id: &BytesN<32>) -> Error {
        let result = self.escrow.mock_all_auths().try_refund(caller, id);
        result.unwrap_err().unwrap()
    }
}

#[test]
fn operator_refunds_before_expiry() {
    let f = setup();
    let id = f.locked();

    f.escrow.mock_all_auths().refund(&f.operator, &id);

    assert_eq!(f.token.balance(&f.sender), 1_000);
    assert_eq!(f.token.balance(&f.escrow.address), 0);
    assert_eq!(f.escrow.get(&id).status, Status::Refunded);
}

#[test]
fn operator_refunds_after_expiry_too() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR + 1);

    f.escrow.mock_all_auths().refund(&f.operator, &id);

    assert_eq!(f.token.balance(&f.sender), 1_000);
}

#[test]
fn sender_cannot_refund_before_expiry() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR - 1);

    assert_eq!(f.refund_err(&f.sender, &id), Error::NotExpired);
    assert_eq!(f.token.balance(&f.escrow.address), 400);
    assert_eq!(f.escrow.get(&id).status, Status::Locked);
}

#[test]
fn sender_refunds_from_the_expiry_time_on() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR);

    f.escrow.mock_all_auths().refund(&f.sender, &id);

    assert_eq!(f.token.balance(&f.sender), 1_000);
    assert_eq!(f.escrow.get(&id).status, Status::Refunded);
}

#[test]
fn anyone_else_is_unauthorized_even_after_expiry() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR + 1);

    for other in [&f.admin, &f.receiver] {
        assert_eq!(f.refund_err(other, &id), Error::Unauthorized);
    }
    assert_eq!(f.token.balance(&f.escrow.address), 400);
}

#[test]
fn refund_without_the_callers_auth_fails() {
    let f = setup();
    let id = f.locked();

    let result = f.escrow.try_refund(&f.operator, &id);

    assert!(result.is_err());
    assert_eq!(f.token.balance(&f.escrow.address), 400);
}

#[test]
fn refund_of_an_unknown_transfer_fails() {
    let f = setup();

    assert_eq!(f.refund_err(&f.operator, &f.id(9)), Error::TransferNotFound);
}

#[test]
fn refund_twice_fails_and_pays_once() {
    let f = setup();
    let id = f.locked();
    f.escrow.mock_all_auths().refund(&f.operator, &id);

    assert_eq!(f.refund_err(&f.operator, &id), Error::NotLocked);
    assert_eq!(f.token.balance(&f.sender), 1_000);
}

#[test]
fn refund_after_release_fails() {
    let f = setup();
    let id = f.locked();
    f.escrow.mock_all_auths().release(&id);

    assert_eq!(f.refund_err(&f.operator, &id), Error::NotLocked);
    assert_eq!(f.token.balance(&f.receiver), 400);
}

#[test]
fn release_after_refund_fails() {
    let f = setup();
    let id = f.locked();
    f.escrow.mock_all_auths().refund(&f.operator, &id);

    assert_eq!(f.release_err(&id), Error::NotLocked);
}

#[test]
fn refund_publishes_the_refunded_event() {
    let f = setup();
    let id = f.locked();
    f.env.ledger().set_timestamp(NOW + HOUR);

    f.escrow.mock_all_auths().refund(&f.sender, &id);

    let events = f.env.events().all().filter_by_contract(&f.escrow.address);
    let expected = Refunded {
        transfer_id: id,
        amount: 400,
        sender: f.sender.clone(),
        by_operator: false,
    };
    assert_eq!(events, [expected.to_xdr(&f.env, &f.escrow.address)]);
}

#[test]
fn set_operator_hands_release_and_early_refund_to_the_new_key() {
    let f = setup();
    let id = f.locked();
    let next = Address::generate(&f.env);

    f.escrow.mock_all_auths().set_operator(&next);

    assert_eq!(f.escrow.operator(), next);
    assert_eq!(f.refund_err(&f.operator, &id), Error::Unauthorized);
    f.escrow.mock_all_auths().refund(&next, &id);
    assert_eq!(f.token.balance(&f.sender), 1_000);
}

#[test]
fn set_operator_needs_the_admin() {
    let f = setup();
    let next = Address::generate(&f.env);

    for other in [&f.operator, &f.sender, &next] {
        let result = f
            .escrow
            .mock_auths(&[MockAuth {
                address: other,
                invoke: &MockAuthInvoke {
                    contract: &f.escrow.address,
                    fn_name: "set_operator",
                    args: (&next,).into_val(&f.env),
                    sub_invokes: &[],
                },
            }])
            .try_set_operator(&next);
        assert!(result.is_err());
    }
    assert_eq!(f.escrow.operator(), f.operator);
}

#[test]
fn set_operator_publishes_the_operator_set_event() {
    let f = setup();
    let next = Address::generate(&f.env);

    f.escrow.mock_all_auths().set_operator(&next);

    let events = f.env.events().all().filter_by_contract(&f.escrow.address);
    let expected = OperatorSet { operator: next };
    assert_eq!(events, [expected.to_xdr(&f.env, &f.escrow.address)]);
}

#[test]
fn pause_never_blocks_a_refund_or_a_release() {
    let f = setup();
    for n in 1..=3 {
        f.escrow
            .mock_all_auths()
            .lock(&f.sender, &f.id(n), &100, &f.receiver, &(NOW + HOUR));
    }
    f.escrow.mock_all_auths().pause();

    assert_eq!(f.lock_err(100, NOW + HOUR), Error::Paused);
    f.escrow.mock_all_auths().release(&f.id(1));
    f.escrow.mock_all_auths().refund(&f.operator, &f.id(2));
    f.env.ledger().set_timestamp(NOW + HOUR);
    f.escrow.mock_all_auths().refund(&f.sender, &f.id(3));

    assert_eq!(f.token.balance(&f.receiver), 100);
    assert_eq!(f.token.balance(&f.sender), 900);
    assert_eq!(f.token.balance(&f.escrow.address), 0);
}

#[test]
fn unpause_lets_locks_through_again() {
    let f = setup();
    f.escrow.mock_all_auths().pause();
    assert!(f.escrow.paused());

    f.escrow.mock_all_auths().unpause();

    assert!(!f.escrow.paused());
    f.locked();
}

#[test]
fn pause_and_unpause_need_the_admin() {
    let f = setup();

    for other in [&f.operator, &f.sender] {
        for fn_name in ["pause", "unpause"] {
            let invoke = MockAuthInvoke {
                contract: &f.escrow.address,
                fn_name,
                args: ().into_val(&f.env),
                sub_invokes: &[],
            };
            let auths = [MockAuth {
                address: other,
                invoke: &invoke,
            }];
            let client = f.escrow.mock_auths(&auths);
            let failed = match fn_name {
                "pause" => client.try_pause().is_err(),
                _ => client.try_unpause().is_err(),
            };
            assert!(failed);
        }
    }
    assert!(!f.escrow.paused());
}

#[test]
fn pause_and_unpause_publish_their_events_every_time() {
    let f = setup();
    let paused = Paused {}.to_xdr(&f.env, &f.escrow.address);
    let unpaused = Unpaused {}.to_xdr(&f.env, &f.escrow.address);

    for _ in 0..2 {
        f.escrow.mock_all_auths().pause();
        let events = f.env.events().all().filter_by_contract(&f.escrow.address);
        assert_eq!(events, std::slice::from_ref(&paused));
    }
    for _ in 0..2 {
        f.escrow.mock_all_auths().unpause();
        let events = f.env.events().all().filter_by_contract(&f.escrow.address);
        assert_eq!(events, std::slice::from_ref(&unpaused));
    }
}
