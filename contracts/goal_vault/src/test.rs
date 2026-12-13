use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};

#[test]
fn deposits_and_goal_or_date_withdrawals() {
    let env = Env::default();
    env.mock_all_auths();
    let owner = Address::generate(&env);
    let stranger = Address::generate(&env);
    let asset = env.register_stellar_asset_contract_v2(owner.clone()).address();
    token::StellarAssetClient::new(&env, &asset).mint(&owner, &100);
    let token = token::Client::new(&env, &asset);
    let contract = env.register(GoalVaultContract, ());
    let client = GoalVaultContractClient::new(&env, &contract);
    env.ledger().with_mut(|l| l.timestamp = 100);
    let title = String::from_str(&env, "Savings");
    let cadence = symbol_short!("WEEKLY");
    let a = client.create_vault(&owner, &title, &asset, &50, &200, &cadence);
    assert!(client.try_contribute(&a, &stranger, &10).is_err());
    assert!(client.try_contribute(&a, &owner, &-1).is_err());
    client.contribute(&a, &owner, &20);
    assert_eq!(token.balance(&contract), 20);
    assert!(client.try_withdraw(&a, &owner).is_err());
    assert!(client.try_contribute(&a, &owner, &31).is_err());
    client.contribute(&a, &owner, &30);
    assert!(client.try_withdraw(&a, &stranger).is_err());
    assert_eq!(client.withdraw(&a, &owner), 50);
    assert!(client.try_withdraw(&a, &owner).is_err());
    let b = client.create_vault(&owner, &title, &asset, &50, &200, &cadence);
    client.contribute(&b, &owner, &10);
    env.ledger().with_mut(|l| l.timestamp = 200);
    assert!(client.try_contribute(&b, &owner, &1).is_err());
    assert_eq!(client.withdraw(&b, &owner), 10);
    assert_eq!(token.balance(&owner), 100);
    assert_eq!(token.balance(&contract), 0);
}
