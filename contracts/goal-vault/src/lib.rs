//! Orbit Goal Vault — a savings-goal vault on Stellar (Soroban).
//!
//! A user creates a goal (name, target amount, deadline) and deposits
//! tokens into the vault. The contract is a true lock: funds can only be
//! withdrawn when the goal target is reached OR the deadline has passed.
//! There is deliberately no early-withdrawal path — that discipline is the
//! product. The deadline bounds the lock, so funds are never stuck forever.
//!
//! The vault also tracks a daily deposit streak (consecutive UTC days with
//! at least one deposit) to reward consistent saving.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env, String,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    GoalNotFound = 1,
    InvalidTarget = 2,
    InvalidDeadline = 3,
    InvalidAmount = 4,
    Locked = 5,
    AlreadyWithdrawn = 6,
    NothingToWithdraw = 7,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Goal {
    pub owner: Address,
    pub name: String,
    /// Target amount in the token's smallest unit (stroops for XLM).
    pub target: i128,
    /// Amount currently locked in the vault for this goal.
    pub saved: i128,
    /// Unix timestamp (seconds) after which withdrawal unlocks.
    pub deadline: u64,
    pub created_at: u64,
    pub deposit_count: u32,
    /// Consecutive UTC days with at least one deposit.
    pub streak_days: u32,
    /// UTC day number (timestamp / 86400) of the last deposit.
    pub last_deposit_day: u64,
    pub withdrawn: bool,
}

#[contracttype]
enum DataKey {
    Token,
    GoalCount,
    Goal(u64),
}

const DAY: u64 = 86_400;

#[contract]
pub struct GoalVault;

#[contractimpl]
impl GoalVault {
    /// `token` is the Stellar Asset Contract address of the savings token
    /// (the native XLM SAC on testnet for this deployment).
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::GoalCount, &0u64);
    }

    /// Create a new savings goal. Returns the goal id (starting at 1).
    pub fn create_goal(
        env: Env,
        owner: Address,
        name: String,
        target: i128,
        deadline: u64,
    ) -> Result<u64, Error> {
        owner.require_auth();
        if target <= 0 {
            return Err(Error::InvalidTarget);
        }
        let now = env.ledger().timestamp();
        if deadline <= now {
            return Err(Error::InvalidDeadline);
        }
        let id = Self::goal_count(env.clone()) + 1;
        let goal = Goal {
            owner,
            name,
            target,
            saved: 0,
            deadline,
            created_at: now,
            deposit_count: 0,
            streak_days: 0,
            last_deposit_day: 0,
            withdrawn: false,
        };
        env.storage().persistent().set(&DataKey::Goal(id), &goal);
        env.storage().instance().set(&DataKey::GoalCount, &id);
        Ok(id)
    }

    /// Deposit `amount` into a goal. Anyone may deposit (e.g. family
    /// topping up a goal); only the owner can ever withdraw.
    pub fn deposit(env: Env, from: Address, goal_id: u64, amount: i128) -> Result<Goal, Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut goal = Self::load(&env, goal_id)?;
        if goal.withdrawn {
            return Err(Error::AlreadyWithdrawn);
        }
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let client = token::Client::new(&env, &token_addr);
        client.transfer(&from, &env.current_contract_address(), &amount);

        goal.saved += amount;
        goal.deposit_count += 1;
        let today = env.ledger().timestamp() / DAY;
        if goal.last_deposit_day == today {
            // Same day: streak unchanged.
        } else if goal.last_deposit_day + 1 == today {
            goal.streak_days += 1;
        } else {
            goal.streak_days = 1;
        }
        goal.last_deposit_day = today;
        env.storage()
            .persistent()
            .set(&DataKey::Goal(goal_id), &goal);
        Ok(goal)
    }

    /// Withdraw everything saved for a goal. Only the owner, and only once
    /// the target is reached or the deadline has passed.
    pub fn withdraw(env: Env, goal_id: u64) -> Result<i128, Error> {
        let mut goal = Self::load(&env, goal_id)?;
        goal.owner.require_auth();
        if goal.withdrawn {
            return Err(Error::AlreadyWithdrawn);
        }
        if goal.saved <= 0 {
            return Err(Error::NothingToWithdraw);
        }
        let now = env.ledger().timestamp();
        if goal.saved < goal.target && now < goal.deadline {
            return Err(Error::Locked);
        }
        let amount = goal.saved;
        goal.saved = 0;
        goal.withdrawn = true;
        env.storage()
            .persistent()
            .set(&DataKey::Goal(goal_id), &goal);

        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let client = token::Client::new(&env, &token_addr);
        client.transfer(&env.current_contract_address(), &goal.owner, &amount);
        Ok(amount)
    }

    pub fn get_goal(env: Env, goal_id: u64) -> Result<Goal, Error> {
        Self::load(&env, goal_id)
    }

    pub fn goal_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::GoalCount)
            .unwrap_or(0)
    }

    /// Progress toward the target in basis points (10_000 = 100%).
    pub fn progress_bps(env: Env, goal_id: u64) -> Result<u32, Error> {
        let goal = Self::load(&env, goal_id)?;
        if goal.target <= 0 {
            return Ok(0);
        }
        let bps = (goal.saved * 10_000) / goal.target;
        Ok(if bps > 10_000 { 10_000 } else { bps as u32 })
    }

    pub fn token(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Token).unwrap()
    }

    fn load(env: &Env, goal_id: u64) -> Result<Goal, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Goal(goal_id))
            .ok_or(Error::GoalNotFound)
    }
}

mod test;
