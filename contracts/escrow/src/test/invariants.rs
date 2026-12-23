//! The guarantees in `SPEC.md`, "What this design guarantees", tested as
//! rules that hold for every call rather than one function at a time.

use super::*;
use soroban_sdk::{contract, contractimpl, InvokeError, Symbol, Val, Vec};

/// Amounts of the two transfers `two_locked` makes.
const FIRST: i128 = 400;
const SECOND: i128 = 250;

type Call = (Address, &'static str, Vec<Val>);

impl Fixture<'_> {
    /// Two transfers in escrow, so paying one of them twice would succeed at
    /// the token and show up as a shortfall.
    fn two_locked(&self) {
        for (n, amount) in [(1, FIRST), (2, SECOND)] {
            self.escrow.mock_all_auths().lock(
                &self.sender,
                &self.id(n),
                &amount,
                &self.receiver,
                &(NOW + HOUR),
            );
        }
    }

    /// Calls a contract with `signer`'s authorization and nobody else's.
    fn call_as(&self, signer: &Address, (contract, fn_name, args): &Call) -> bool {
        self.env.mock_auths(&[MockAuth {
            address: signer,
            invoke: &MockAuthInvoke {
                contract,
                fn_name,
                args: args.clone(),
                sub_invokes: &[],
            },
        }]);
        let result = self.env.try_invoke_contract::<Val, InvokeError>(
            contract,
            &Symbol::new(&self.env, fn_name),
            args.clone(),
        );
        result.is_ok()
    }

    /// Every way to try to move money or power out of the escrow for `who`.
    fn attempts(&self, who: &Address) -> std::vec::Vec<Call> {
        let (env, escrow) = (&self.env, &self.escrow.address);
        let id = self.id(1);
        std::vec![
            (escrow.clone(), "release", (&id,).into_val(env)),
            (escrow.clone(), "refund", (who, &id).into_val(env)),
            (escrow.clone(), "refund", (&self.sender, &id).into_val(env)),
            (escrow.clone(), "set_operator", (who,).into_val(env)),
            (escrow.clone(), "pause", ().into_val(env)),
            (
                escrow.clone(),
                "lock",
                (&self.sender, &id, &1_i128, who, &(NOW + 2 * HOUR)).into_val(env),
            ),
            (
                self.token.address.clone(),
                "transfer",
                (escrow, who, &FIRST).into_val(env),
            ),
        ]
    }

    /// The escrow holds exactly what its locked transfers add up to, and every
    /// other unit is with the receiving account or back with the sender.
    fn assert_money_is_where_it_belongs(&self) {
        let (mut locked, mut released) = (0, 0);
        for n in [1, 2] {
            let transfer = self.escrow.get(&self.id(n));
            match transfer.status {
                Status::Locked => locked += transfer.amount,
                Status::Released => released += transfer.amount,
                Status::Refunded => {}
            }
        }
        assert_eq!(self.token.balance(&self.escrow.address), locked);
        assert_eq!(self.token.balance(&self.receiver), released);
        assert_eq!(self.token.balance(&self.sender), 1_000 - locked - released);
    }
}

#[test]
fn operator_can_only_pay_the_receiving_account_or_the_sender() {
    for now in [NOW, NOW + HOUR - 1, NOW + HOUR, NOW + 2 * MAX_LOCK_SECONDS] {
        for first in 0..7 {
            let f = setup();
            f.two_locked();
            f.env.ledger().set_timestamp(now);
            let attempts = f.attempts(&f.operator);
            assert_eq!(attempts.len(), 7);

            // One attempt, then all of them again on whatever state it left.
            let mut settled = 0;
            for call in std::iter::once(&attempts[first]).chain(&attempts) {
                if f.call_as(&f.operator, call) {
                    assert!(["release", "refund"].contains(&call.1), "{}", call.1);
                    settled += 1;
                }
                f.assert_money_is_where_it_belongs();
            }

            assert_eq!(settled, 1);
            assert_eq!(f.token.balance(&f.operator), 0);
            assert_eq!(f.escrow.get(&f.id(2)).status, Status::Locked);
            assert_eq!(f.escrow.operator(), f.operator);
        }
    }
}

#[test]
fn nothing_is_released_from_the_expiry_time_on() {
    let f = setup();
    let id = f.locked();

    for now in [NOW + HOUR, NOW + HOUR + 1, NOW + MAX_LOCK_SECONDS, u64::MAX] {
        f.env.ledger().set_timestamp(now);
        assert_eq!(f.release_err(&id), Error::Expired);
        // Neither a pause nor a new operator reopens it.
        f.escrow.mock_all_auths().pause();
        assert_eq!(f.release_err(&id), Error::Expired);
        f.escrow.mock_all_auths().unpause();
        f.escrow
            .mock_all_auths()
            .set_operator(&Address::generate(&f.env));
        assert_eq!(f.release_err(&id), Error::Expired);
    }
    assert_eq!(f.token.balance(&f.receiver), 0);
    assert_eq!(f.token.balance(&f.escrow.address), 400);
}

#[test]
fn sender_alone_gets_the_money_back_after_expiry() {
    let f = setup();
    f.two_locked();
    f.escrow.mock_all_auths().pause();
    f.env.ledger().set_timestamp(NOW + HOUR);

    let refund = (
        f.escrow.address.clone(),
        "refund",
        (&f.sender, &f.id(1)).into_val(&f.env),
    );

    assert!(f.call_as(&f.sender, &refund));
    assert_eq!(f.token.balance(&f.sender), 1_000 - SECOND);
    f.assert_money_is_where_it_belongs();
}

/// A token that calls back into the escrow while it is being paid out.
#[contract]
struct HostileToken;

#[contractimpl]
impl HostileToken {
    pub fn transfer(env: Env, from: Address, _to: Address, _amount: i128) {
        let Some((escrow, operator, id)) = env
            .storage()
            .instance()
            .get::<_, (Address, Address, BytesN<32>)>(&0)
        else {
            return; // Not armed yet: this is the `lock`.
        };
        assert_eq!(from, escrow);

        // The host refuses the call itself, whatever the escrow would say.
        let client = EscrowClient::new(&env, &escrow);
        assert!(matches!(client.try_release(&id), Err(Err(_))));
        assert!(matches!(client.try_refund(&operator, &id), Err(Err(_))));

        // Step around the host's guard and run the escrow's own code.
        let inner = env.clone();
        env.as_contract(&escrow, || {
            let release = Escrow::release(inner.clone(), id.clone());
            assert_eq!(release, Err(Error::NotLocked));
            let refund = Escrow::refund(inner.clone(), operator.clone(), id.clone());
            assert_eq!(refund, Err(Error::NotLocked));
        });
        env.storage().instance().set(&1, &true);
    }
}

#[test]
fn a_reentrant_payout_is_refused_by_the_host_and_by_the_status() {
    for pay_out in ["release", "refund"] {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        env.mock_all_auths_allowing_non_root_auth();
        let [admin, operator, sender, receiver] = [(); 4].map(|()| Address::generate(&env));
        let token = env.register(HostileToken, ());
        let escrow = env.register(Escrow, (&admin, &operator, &token));
        let client = EscrowClient::new(&env, &escrow);
        let id = BytesN::from_array(&env, &[1; 32]);
        client.lock(&sender, &id, &400, &receiver, &(NOW + HOUR));
        env.as_contract(&token, || {
            let target = (escrow.clone(), operator.clone(), id.clone());
            env.storage().instance().set(&0, &target);
        });

        match pay_out {
            "release" => client.release(&id),
            _ => client.refund(&operator, &id),
        }

        let attacked = env.as_contract(&token, || env.storage().instance().has(&1));
        assert!(attacked);
    }
}
