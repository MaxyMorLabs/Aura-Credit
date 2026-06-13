#![cfg(test)]
use soroban_sdk::{Env, Address};

extern crate aura_credit;
use aura_credit::{AuraCredit, CreditStatus};

fn setup_test_env() -> Env {
    Env::test()
}

#[test]
fn test_open_credit_line() {
    let env = setup_test_env();
    let contract_id = env.register(AuraCredit, ());
    let client = AuraCredit::new(&env, contract_id);
    
    let borrower = Address::random(&env);
    let initial_limit: i128 = 1000000000;
    let initial_bps: u32 = 500;

    let result = client.open_credit_line(&borrower, &initial_limit, &initial_bps);
    
    assert_eq!(result.credit_limit, initial_limit);
    assert_eq!(result.utilized_amount, 0);
    assert_eq!(result.interest_rate_bps, initial_bps);
    assert_eq!(result.status, CreditStatus::Active);
}

#[test]
fn test_initialize_pool() {
    let env = setup_test_env();
    let contract_id = env.register(AuraCredit, ());
    let client = AuraCredit::new(&env, contract_id);
    
    client.initialize_pool(&10000000000, &85);
    
    let pool = client.get_liquidity_pool();
    assert_eq!(pool.total_liquidity, 10000000000);
    assert_eq!(pool.reserve_buffer, 8500000000);
}