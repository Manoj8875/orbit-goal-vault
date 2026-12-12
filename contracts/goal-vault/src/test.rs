#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env, String,
};

struct Setup {
    env: Env,
    vault: GoalVaultClient<'static>,
    token: token::Client<'static>,
    owner: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_700_000_000);

    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_addr = sac.address();
    let token_admin = token::StellarAssetClient::new(&env, &token_addr);
    let token = token::Client::new(&env, &token_addr);

    let owner = Address::generate(&env);
    token_admin.mint(&owner, &1_000_000_000); // 100 XLM in stroops

    let vault_id = env.register(GoalVault, (token_addr.clone(),));
    let vault = GoalVaultClient::new(&env, &vault_id);

    Setup {
        env,
        vault,
        token,
        owner,
    }
}

fn goal(s: &Setup, target: i128, days: u64) -> u64 {
    let deadline = s.env.ledger().timestamp() + days * DAY;
    s.vault.create_goal(
        &s.owner,
        &String::from_str(&s.env, "New phone"),
        &target,
        &deadline,
    )
}

#[test]
fn create_and_deposit_tracks_progress() {
    let s = setup();
    let id = goal(&s, 500_000_000, 30); // target 50 XLM
    assert_eq!(id, 1);
    assert_eq!(s.vault.goal_count(), 1);

    let g = s.vault.deposit(&s.owner, &id, &200_000_000);
    assert_eq!(g.saved, 200_000_000);
    assert_eq!(g.deposit_count, 1);
    assert_eq!(s.vault.progress_bps(&id), 4_000); // 40%

    // Vault actually holds the funds; owner balance dropped.
    assert_eq!(s.token.balance(&s.vault.address), 200_000_000);
    assert_eq!(s.token.balance(&s.owner), 800_000_000);
}

#[test]
fn withdraw_locked_until_target_reached() {
    let s = setup();
    let id = goal(&s, 500_000_000, 30);
    s.vault.deposit(&s.owner, &id, &200_000_000);

    // Below target, before deadline: locked.
    assert_eq!(s.vault.try_withdraw(&id), Err(Ok(Error::Locked)));

    // Reach the target: withdrawal unlocks immediately.
    s.vault.deposit(&s.owner, &id, &300_000_000);
    let amount = s.vault.withdraw(&id);
    assert_eq!(amount, 500_000_000);
    assert_eq!(s.token.balance(&s.owner), 1_000_000_000);
    assert!(s.vault.get_goal(&id).withdrawn);

    // Second withdrawal is rejected.
    assert_eq!(
        s.vault.try_withdraw(&id),
        Err(Ok(Error::AlreadyWithdrawn))
    );
}

#[test]
fn withdraw_unlocks_after_deadline_below_target() {
    let s = setup();
    let id = goal(&s, 500_000_000, 7);
    s.vault.deposit(&s.owner, &id, &100_000_000);
    assert_eq!(s.vault.try_withdraw(&id), Err(Ok(Error::Locked)));

    // Move past the deadline: partial savings come back in full.
    s.env
        .ledger()
        .set_timestamp(s.env.ledger().timestamp() + 8 * DAY);
    assert_eq!(s.vault.withdraw(&id), 100_000_000);
    assert_eq!(s.token.balance(&s.owner), 1_000_000_000);
}

#[test]
fn streak_counts_consecutive_days() {
    let s = setup();
    let id = goal(&s, 500_000_000, 30);

    let g = s.vault.deposit(&s.owner, &id, &10_000_000);
    assert_eq!(g.streak_days, 1);
    // Same day again: streak unchanged.
    let g = s.vault.deposit(&s.owner, &id, &10_000_000);
    assert_eq!(g.streak_days, 1);
    // Next day: streak grows.
    s.env
        .ledger()
        .set_timestamp(s.env.ledger().timestamp() + DAY);
    let g = s.vault.deposit(&s.owner, &id, &10_000_000);
    assert_eq!(g.streak_days, 2);
    // Gap of two days: streak resets.
    s.env
        .ledger()
        .set_timestamp(s.env.ledger().timestamp() + 3 * DAY);
    let g = s.vault.deposit(&s.owner, &id, &10_000_000);
    assert_eq!(g.streak_days, 1);
}

#[test]
fn validation_errors() {
    let s = setup();
    let now = s.env.ledger().timestamp();
    assert_eq!(
        s.vault.try_create_goal(
            &s.owner,
            &String::from_str(&s.env, "x"),
            &0,
            &(now + DAY)
        ),
        Err(Ok(Error::InvalidTarget))
    );
    assert_eq!(
        s.vault.try_create_goal(
            &s.owner,
            &String::from_str(&s.env, "x"),
            &100,
            &now
        ),
        Err(Ok(Error::InvalidDeadline))
    );
    let id = goal(&s, 100_000_000, 30);
    assert_eq!(
        s.vault.try_deposit(&s.owner, &id, &0),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(s.vault.try_get_goal(&99), Err(Ok(Error::GoalNotFound)));
    assert_eq!(
        s.vault.try_withdraw(&id),
        Err(Ok(Error::NothingToWithdraw))
    );
}
