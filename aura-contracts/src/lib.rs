#![no_std]
#![no_main]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env,
};

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CreditStatus {
    Active,
    Suspended,
    Defaulted,
    Closed,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreditLine {
    pub borrower: Address,
    pub credit_limit: i128,
    pub utilized_amount: i128,
    pub interest_rate_bps: u32,
    pub last_update_timestamp: u64,
    pub risk_score: u32,
    pub status: CreditStatus,
}

#[contracttype]
pub struct LiquididityPool {
    pub total_liquidity: i128,
    pub utilization_rate: u32,
    pub reserve_buffer: i128,
}

#[contracttype]
pub struct RiskParameters {
    pub max_rate_change_bps_per_day: u32,
    pub max_limit_change_percent: u32,
    pub reserve_threshold_percent: u32,
}

#[contract]
pub struct AuraCredit;

const DAY_SECONDS: u64 = 86400;

#[contractimpl]
impl AuraCredit {
    pub fn open_credit_line(env: Env, borrower: Address, initial_limit: i128, initial_bps: u32) -> CreditLine {
        borrower.require_auth();
        
        if env.storage().instance().has(&borrower) {
            panic!("Credit line already exists");
        }

        let credit_line = CreditLine {
            borrower: borrower.clone(),
            credit_limit: initial_limit,
            utilized_amount: 0,
            interest_rate_bps: initial_bps,
            last_update_timestamp: env.ledger().timestamp(),
            risk_score: 500,
            status: CreditStatus::Active,
        };

        env.storage().instance().set(&borrower, &credit_line);
        credit_line
    }

    pub fn draw_credit(env: Env, borrower: Address, amount: i128) -> CreditLine {
        let mut credit_line: CreditLine = env.storage().instance().get(&borrower).unwrap();
        
        if credit_line.status != CreditStatus::Active {
            panic!("Credit line not active");
        }

        let available = credit_line.credit_limit.checked_sub(credit_line.utilized_amount).unwrap_or_else(|_| 0);
        if amount > available {
            panic!("Exceeds credit limit");
        }

        let pool: LiquididityPool = env.storage().instance().get(&symbol_short!("pool")).unwrap_or(LiquididityPool {
            total_liquidity: 0,
            utilization_rate: 0,
            reserve_buffer: 0,
        });
        
        if pool.reserve_buffer < amount {
            panic!("Insufficient liquidity in pool");
        }

        credit_line.utilized_amount = credit_line.utilized_amount.checked_add(amount).unwrap();
        credit_line.last_update_timestamp = env.ledger().timestamp();

        env.storage().instance().set(&borrower, &credit_line);

        let new_pool = LiquididityPool {
            reserve_buffer: pool.reserve_buffer.checked_sub(amount).unwrap(),
            ..pool
        };
        env.storage().instance().set(&symbol_short!("pool"), &new_pool);

        credit_line
    }

    pub fn repay_credit(env: Env, borrower: Address, amount: i128) -> CreditLine {
        let mut credit_line: CreditLine = env.storage().instance().get(&borrower).unwrap();
        
        if credit_line.utilized_amount == 0 {
            panic!("No utilized amount to repay");
        }

        let interest_accrued = Self::calculate_interest(&credit_line, env.ledger().timestamp());
        let interest_to_settle = if amount > interest_accrued {
            interest_accrued
        } else {
            amount
        };
        
        let principal_payment = amount.checked_sub(interest_to_settle).unwrap_or_else(|_| 0);
        credit_line.utilized_amount = credit_line.utilized_amount.checked_sub(principal_payment).unwrap_or_else(|_| 0);

        credit_line.last_update_timestamp = env.ledger().timestamp();
        env.storage().instance().set(&borrower, &credit_line);

        let pool: LiquididityPool = env.storage().instance().get(&symbol_short!("pool")).unwrap_or(LiquididityPool {
            total_liquidity: 0,
            utilization_rate: 0,
            reserve_buffer: 0,
        });
        
        let new_pool = LiquididityPool {
            reserve_buffer: pool.reserve_buffer.checked_add(amount).unwrap(),
            ..pool
        };
        env.storage().instance().set(&symbol_short!("pool"), &new_pool);

        credit_line
    }

    pub fn update_risk_parameters(
        env: Env,
        borrower: Address,
        new_limit: i128,
        new_bps: u32,
        new_score: u32,
    ) -> CreditLine {
        let risk_params: RiskParameters = env.storage().instance().get(&symbol_short!("risk")).unwrap_or(RiskParameters {
            max_rate_change_bps_per_day: 100,
            max_limit_change_percent: 20,
            reserve_threshold_percent: 85,
        });
        
        let caller = env.invoker();
        let authorized_oracle: Address = env.storage().instance().get(&symbol_short!("oracle")).unwrap_or(caller.clone());
        if caller != authorized_oracle {
            panic!("Unauthorized oracle");
        }

        let mut credit_line: CreditLine = env.storage().instance().get(&borrower).unwrap();

        let current_time = env.ledger().timestamp();
        let time_elapsed = current_time.saturating_sub(credit_line.last_update_timestamp);
        
        if time_elapsed < DAY_SECONDS && credit_line.credit_limit > 0 {
            let limit_change = if new_limit > credit_line.credit_limit {
                new_limit - credit_line.credit_limit
            } else if new_limit < credit_line.credit_limit {
                credit_line.credit_limit - new_limit
            } else {
                0
            };
            
            let max_change = (credit_line.credit_limit * (risk_params.max_limit_change_percent as i128 / 100)) / 100;
            if limit_change > max_change && max_change > 0 {
                panic!("Rate change limit exceeded");
            }
        }

        credit_line.credit_limit = new_limit;
        credit_line.interest_rate_bps = new_bps;
        credit_line.risk_score = new_score;
        credit_line.last_update_timestamp = current_time;

        env.storage().instance().set(&borrower, &credit_line);
        credit_line
    }

    pub fn get_credit_line(env: Env, borrower: Address) -> CreditLine {
        env.storage().instance().get(&borrower).unwrap_or_else(|_| panic!("Credit line not found"))
    }

    pub fn get_liquidity_pool(env: Env) -> LiquididityPool {
        env.storage().instance().get(&symbol_short!("pool")).unwrap_or(LiquididityPool {
            total_liquidity: 0,
            utilization_rate: 0,
            reserve_buffer: 0,
        })
    }

    pub fn initialize_pool(env: Env, total_liquidity: i128, reserve_percent: u32) {
        let reserve_buffer = total_liquidity * (reserve_percent as i128 / 100);
        let pool = LiquididityPool {
            total_liquidity,
            utilization_rate: 0,
            reserve_buffer,
        };
        env.storage().instance().set(&symbol_short!("pool"), &pool);
    }

    pub fn set_oracle(env: Env, oracle: Address) {
        oracle.require_auth();
        env.storage().instance().set(&symbol_short!("oracle"), &oracle);
    }

    pub fn set_risk_params(env: Env, max_rate_change: u32, max_limit_change: u32, reserve_threshold: u32) {
        let params = RiskParameters {
            max_rate_change_bps_per_day: max_rate_change,
            max_limit_change_percent: max_limit_change,
            reserve_threshold_percent: reserve_threshold,
        };
        env.storage().instance().set(&symbol_short!("risk"), &params);
    }

fn calculate_interest(credit_line: &CreditLine, current_time: u64) -> i128 {
        let time_elapsed = current_time.saturating_sub(credit_line.last_update_timestamp);
        let seconds_per_year: u64 = 31536000;
        let interest = ((credit_line.utilized_amount * credit_line.interest_rate_bps as i128) 
            * (time_elapsed as i128)) / (seconds_per_year * 10000);
        interest
    }
}
}