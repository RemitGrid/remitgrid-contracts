extern crate std;

use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn constructor_stores_roles_and_starts_unpaused() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let id = env.register(Escrow, (&admin, &operator, &asset));
    let escrow = EscrowClient::new(&env, &id);

    assert_eq!(escrow.admin(), admin);
    assert_eq!(escrow.operator(), operator);
    assert_eq!(escrow.asset(), asset);
    assert!(!escrow.paused());
}

#[test]
fn get_of_an_unknown_transfer_fails() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let asset = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let id = env.register(Escrow, (&admin, &operator, &asset));
    let escrow = EscrowClient::new(&env, &id);

    assert_eq!(
        escrow.try_get(&BytesN::from_array(&env, &[1; 32])),
        Err(Ok(Error::TransferNotFound))
    );
}
