#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String, Symbol};

const NEXT_ID: Symbol = symbol_short!("NEXT_ID");

#[derive(Clone)]
#[contracttype]
pub struct Vault {
    pub id: u32,
    pub owner: Address,
    pub title: String,
    pub asset: Address,
    pub target_amount: i128,
    pub saved_amount: i128,
    pub target_date: u64,
    pub cadence: Symbol,
    pub status: Symbol,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Vault(u32),
}

#[contract]
pub struct GoalVaultContract;

#[contractimpl]
impl GoalVaultContract {
    pub fn create_vault(
        env: Env, owner: Address, title: String, asset: Address,
        target_amount: i128, target_date: u64, cadence: Symbol,
    ) -> u32 {
        owner.require_auth();
        assert!(target_amount > 0, "target must be positive");
        assert!(target_date > env.ledger().timestamp(), "date must be in future");
        let id = env.storage().persistent().get(&NEXT_ID).unwrap_or(0_u32);
        let next = id.checked_add(1).expect("id overflow");
        let vault = Vault {
            id, owner, title, asset, target_amount, saved_amount: 0,
            target_date, cadence, status: symbol_short!("OPEN"),
        };
        save(&env, &vault);
        env.storage().persistent().set(&NEXT_ID, &next);
        env.storage().persistent().extend_ttl(&NEXT_ID, 10_000, 100_000);
        id
    }

    pub fn contribute(env: Env, vault_id: u32, contributor: Address, amount: i128) -> Vault {
        contributor.require_auth();
        let mut vault = Self::get_vault(env.clone(), vault_id);
        assert!(contributor == vault.owner, "owner only");
        assert!(vault.status == symbol_short!("OPEN"), "vault not open");
        assert!(env.ledger().timestamp() < vault.target_date, "target date reached");
        assert!(amount > 0, "amount must be positive");
        vault.saved_amount = vault.saved_amount.checked_add(amount).expect("amount overflow");
        assert!(vault.saved_amount <= vault.target_amount, "amount exceeds goal");
        if vault.saved_amount == vault.target_amount {
            vault.status = symbol_short!("READY");
        }
        save(&env, &vault);
        token::Client::new(&env, &vault.asset).transfer(
            &contributor, &env.current_contract_address(), &amount,
        );
        env.events().publish((symbol_short!("deposit"), vault_id), amount);
        vault
    }

    pub fn withdraw(env: Env, vault_id: u32, owner: Address) -> i128 {
        owner.require_auth();
        let mut vault = Self::get_vault(env.clone(), vault_id);
        assert!(owner == vault.owner, "owner only");
        assert!(vault.status != symbol_short!("CLOSED"), "already withdrawn");
        assert!(vault.status == symbol_short!("READY") || env.ledger().timestamp() >= vault.target_date, "goal not ready");
        let amount = vault.saved_amount;
        vault.saved_amount = 0;
        vault.status = symbol_short!("CLOSED");
        save(&env, &vault);
        if amount > 0 {
            token::Client::new(&env, &vault.asset).transfer(
                &env.current_contract_address(), &owner, &amount,
            );
        }
        env.events().publish((symbol_short!("withdraw"), vault_id), amount);
        amount
    }

    pub fn get_vault(env: Env, vault_id: u32) -> Vault {
        env.storage().persistent().get(&DataKey::Vault(vault_id)).expect("vault not found")
    }
}

fn save(env: &Env, vault: &Vault) {
    env.storage().persistent().set(&DataKey::Vault(vault.id), vault);
    env.storage().persistent().extend_ttl(&DataKey::Vault(vault.id), 10_000, 100_000);
    env.storage().instance().extend_ttl(10_000, 100_000);
}

#[cfg(test)]
mod test;
