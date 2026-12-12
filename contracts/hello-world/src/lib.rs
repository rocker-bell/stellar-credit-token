// #![no_std]
// use soroban_sdk::{contract, contractimpl, vec, Env, String, Vec};

// #[contract]
// pub struct Contract;

// // This is a sample contract. Replace this placeholder with your own contract logic.
// // A corresponding test example is available in `test.rs`.
// //
// // For comprehensive examples, visit <https://github.com/stellar/soroban-examples>.
// // The repository includes use cases for the Stellar ecosystem, such as data storage on
// // the blockchain, token swaps, liquidity pools, and more.
// //
// // Refer to the official documentation:
// // <https://developers.stellar.org/docs/build/smart-contracts/overview>.
// #[contractimpl]
// impl Contract {
//     pub fn hello(env: Env, to: String) -> Vec<String> {
//         vec![&env, String::from_str(&env, "Hello"), to]
//     }
// }

// mod test;


#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, String,
};

const DECIMALS: u32 = 18;
const INITIAL_SUPPLY: i128 = 1_000_000_000_000_000_000_000_000;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Owner,
    TotalSupply,
    Balance(Address),
    Allowance(Address, Address),
}

#[contract]
pub struct CreditToken;

#[contractimpl]
impl CreditToken {

    // Initialize the token and mint the initial supply.
    pub fn __constructor(env: &Env, admin: Address) {
        admin.require_auth();

        env.storage().instance().set(&DataKey::Owner, &admin);
        env.storage()
            .instance()
            .set(&DataKey::TotalSupply, &INITIAL_SUPPLY);

        env.storage()
            .persistent()
            .set(&DataKey::Balance(admin), &INITIAL_SUPPLY);
    }

    pub fn name(_env: &Env) -> String {
        String::from_str(_env, "CreditToken")
    }

    pub fn symbol(_env: &Env) -> String {
        String::from_str(_env, "CRDT")
    }

    pub fn decimals(_env: &Env) -> u32 {
        DECIMALS
    }

    pub fn owner(env: &Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Owner)
            .unwrap()
    }

    pub fn total_supply(env: &Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0)
    }

    pub fn balance(env: &Env, account: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(account))
            .unwrap_or(0)
    }

    pub fn allowance(
        env: &Env,
        from: Address,
        spender: Address,
    ) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Allowance(from, spender))
            .unwrap_or(0)
    }

    pub fn transfer(
        env: &Env,
        from: Address,
        to: Address,
        amount: i128,
    ) {
        from.require_auth();

        assert!(amount > 0, "Invalid amount");
        assert!(from != to, "Same address");

        let from_balance = Self::balance(env, from.clone());

        assert!(from_balance >= amount, "Insufficient balance");

        let to_balance = Self::balance(env, to.clone());

        let new_to_balance = to_balance
            .checked_add(amount)
            .unwrap();

        env.storage().persistent().set(
            &DataKey::Balance(from.clone()),
            &(from_balance - amount),
        );

        env.storage().persistent().set(
            &DataKey::Balance(to),
            &new_to_balance,
        );
    }

    pub fn approve(
        env: &Env,
        from: Address,
        spender: Address,
        amount: i128,
    ) {
        from.require_auth();

        assert!(amount >= 0, "Invalid amount");

        env.storage().persistent().set(
            &DataKey::Allowance(from, spender),
            &amount,
        );
    }

    pub fn transfer_from(
        env: &Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) {
        spender.require_auth();

        assert!(amount > 0, "Invalid amount");
        assert!(from != to, "Same address");

        let allowed = Self::allowance(
            env,
            from.clone(),
            spender.clone(),
        );

        assert!(allowed >= amount, "Insufficient allowance");

        let from_balance = Self::balance(env, from.clone());

        assert!(from_balance >= amount, "Insufficient balance");

        let to_balance = Self::balance(env, to.clone());

        let new_to_balance = to_balance
            .checked_add(amount)
            .unwrap();

        env.storage().persistent().set(
            &DataKey::Allowance(from.clone(), spender),
            &(allowed - amount),
        );

        env.storage().persistent().set(
            &DataKey::Balance(from.clone()),
            &(from_balance - amount),
        );

        env.storage().persistent().set(
            &DataKey::Balance(to),
            &new_to_balance,
        );
    }

    // Only the contract owner can mint tokens.
    pub fn mint(
        env: &Env,
        recipient: Address,
        amount: i128,
    ) {
        let admin = Self::owner(env);

        admin.require_auth();

        assert!(amount > 0, "Invalid amount");

        let balance = Self::balance(env, recipient.clone());

        let new_balance = balance
            .checked_add(amount)
            .unwrap();

        let supply = Self::total_supply(env);

        let new_supply = supply
            .checked_add(amount)
            .unwrap();

        env.storage().persistent().set(
            &DataKey::Balance(recipient),
            &new_balance,
        );

        env.storage().instance().set(
            &DataKey::TotalSupply,
            &new_supply,
        );
    }

    // Burn tokens from the caller's balance.
    pub fn burn(
        env: &Env,
        from: Address,
        amount: i128,
    ) {
        from.require_auth();

        assert!(amount > 0, "Invalid amount");

        let balance = Self::balance(env, from.clone());

        assert!(balance >= amount, "Insufficient balance");

        let supply = Self::total_supply(env);

        env.storage().persistent().set(
            &DataKey::Balance(from),
            &(balance - amount),
        );

        env.storage().instance().set(
            &DataKey::TotalSupply,
            &(supply - amount),
        );
    }
}
