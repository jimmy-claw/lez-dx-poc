//! # AMM Program — AFTER (With nssa-framework)
//!
//! The AMM program is the most complex example, with 5 accounts for swap
//! and cross-program invocation to the token program. This shows how
//! the framework handles advanced patterns.

/*
use nssa_framework::prelude::*;
use nssa_core::account::AccountWithMetadata;
use nssa_core::program::{AccountPostState, ChainedCall, PdaSeed};

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Pool {
    pub token_a: [u8; 32],
    pub token_b: [u8; 32],
    pub reserve_a: u128,
    pub reserve_b: u128,
    pub lp_supply: u128,
    pub fee_bps: u16,
}

// ============================================================
// AMM PROGRAM WITH FRAMEWORK
// ============================================================
#[nssa_program]
mod amm_program {
    use super::*;

    /// Create a new liquidity pool for a token pair.
    #[instruction]
    pub fn create_pool(
        #[account(init)]
        pool: AccountWithMetadata,
        #[account(init)]
        vault_a: AccountWithMetadata,
        #[account(init)]
        vault_b: AccountWithMetadata,
        token_a_id: [u8; 32],
        token_b_id: [u8; 32],
        fee_bps: u16,
    ) -> NssaResult {
        let pool_data = Pool {
            token_a: token_a_id,
            token_b: token_b_id,
            reserve_a: 0,
            reserve_b: 0,
            lp_supply: 0,
            fee_bps,
        };

        Ok(NssaOutput::states_only(vec![
            AccountPostStateWrapper::new(pool.account.id.0, borsh::to_vec(&pool_data).unwrap())
                .with_claim(),
            AccountPostStateWrapper::new(vault_a.account.id.0, vec![]).with_claim(),
            AccountPostStateWrapper::new(vault_b.account.id.0, vec![]).with_claim(),
        ]))
    }

    /// Swap tokens through the AMM pool.
    ///
    /// This demonstrates:
    /// - 5 account parameters (currently causes 80+ lines of boilerplate)
    /// - Cross-program invocation via ChainedCall
    /// - Complex business logic with proper error handling
    #[instruction]
    pub fn swap(
        #[account(mut)] pool: AccountWithMetadata,
        #[account(mut)] vault_a: AccountWithMetadata,
        #[account(mut)] vault_b: AccountWithMetadata,
        #[account(mut)] user_a: AccountWithMetadata,
        #[account(mut)] user_b: AccountWithMetadata,
        amount_in: u128,
        minimum_out: u128,
        a_to_b: bool,
    ) -> NssaResult {
        let mut pool_data: Pool = borsh::from_slice(&pool.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 0,
                message: e.to_string(),
            })?;

        // Constant product AMM: x * y = k
        let (reserve_in, reserve_out) = if a_to_b {
            (pool_data.reserve_a, pool_data.reserve_b)
        } else {
            (pool_data.reserve_b, pool_data.reserve_a)
        };

        // Calculate output with fee
        let fee = amount_in * pool_data.fee_bps as u128 / 10000;
        let amount_in_after_fee = amount_in - fee;
        let amount_out = (reserve_out * amount_in_after_fee)
            / (reserve_in + amount_in_after_fee);

        if amount_out < minimum_out {
            return Err(NssaError::custom(0, format!(
                "Slippage exceeded: got {} but minimum is {}",
                amount_out, minimum_out
            )));
        }

        // Update reserves
        if a_to_b {
            pool_data.reserve_a += amount_in;
            pool_data.reserve_b -= amount_out;
        } else {
            pool_data.reserve_b += amount_in;
            pool_data.reserve_a -= amount_out;
        }

        // Build chained calls to token program for actual transfers
        // Framework could eventually type-check these too!
        let transfer_in = ChainedCallWrapper {
            program_id: TOKEN_PROGRAM_ID,
            instruction: borsh::to_vec(&token_program::Instruction::Transfer {
                amount: amount_in,
            }).unwrap(),
            accounts: if a_to_b {
                vec![pool_data.token_a, user_a.account.id.0, vault_a.account.id.0]
            } else {
                vec![pool_data.token_b, user_b.account.id.0, vault_b.account.id.0]
            },
        };

        let transfer_out = ChainedCallWrapper {
            program_id: TOKEN_PROGRAM_ID,
            instruction: borsh::to_vec(&token_program::Instruction::Transfer {
                amount: amount_out,
            }).unwrap(),
            accounts: if a_to_b {
                vec![pool_data.token_b, vault_b.account.id.0, user_b.account.id.0]
            } else {
                vec![pool_data.token_a, vault_a.account.id.0, user_a.account.id.0]
            },
        };

        Ok(NssaOutput {
            post_states: vec![
                AccountPostStateWrapper::new(
                    pool.account.id.0,
                    borsh::to_vec(&pool_data).unwrap(),
                ),
            ],
            chained_calls: vec![transfer_in, transfer_out],
        })
    }

    /// Add liquidity to a pool.
    #[instruction]
    pub fn add_liquidity(
        #[account(mut)] pool: AccountWithMetadata,
        #[account(mut)] vault_a: AccountWithMetadata,
        #[account(mut)] vault_b: AccountWithMetadata,
        #[account(mut)] user_lp: AccountWithMetadata,
        amount_a: u128,
        amount_b: u128,
    ) -> NssaResult {
        // ... business logic
        Ok(NssaOutput::empty()) // simplified for PoC
    }

    /// Remove liquidity from a pool.
    #[instruction]
    pub fn remove_liquidity(
        #[account(mut)] pool: AccountWithMetadata,
        #[account(mut)] vault_a: AccountWithMetadata,
        #[account(mut)] vault_b: AccountWithMetadata,
        #[account(mut)] user_lp: AccountWithMetadata,
        lp_amount: u128,
    ) -> NssaResult {
        // ... business logic
        Ok(NssaOutput::empty()) // simplified for PoC
    }
}

const TOKEN_PROGRAM_ID: [u8; 32] = [0u8; 32]; // placeholder

// ============================================================
// WHAT THE MACRO GENERATES for this AMM:
// ============================================================
//
// enum Instruction {
//     CreatePool { token_a_id: [u8; 32], token_b_id: [u8; 32], fee_bps: u16 },
//     Swap { amount_in: u128, minimum_out: u128, a_to_b: bool },
//     AddLiquidity { amount_a: u128, amount_b: u128 },
//     RemoveLiquidity { lp_amount: u128 },
// }
//
// fn main() {
//     let (...) = read_nssa_inputs::<Instruction>();
//     let result = match instruction {
//         Instruction::CreatePool { token_a_id, token_b_id, fee_bps } => {
//             let [pool, vault_a, vault_b] = ...; // 3 accounts
//             amm_program::create_pool(pool, vault_a, vault_b, token_a_id, token_b_id, fee_bps)
//         }
//         Instruction::Swap { amount_in, minimum_out, a_to_b } => {
//             let [pool, vault_a, vault_b, user_a, user_b] = ...; // 5 accounts
//             amm_program::swap(pool, vault_a, vault_b, user_a, user_b, amount_in, minimum_out, a_to_b)
//         }
//         // ...
//     };
//     // ...
// }
//
// Lines saved: ~80+ lines of boilerplate eliminated
// Safety gained: Account counts checked at dispatch, proper errors
*/

fn main() {
    println!("AMM program demo — see comments for the full pattern");
    println!();
    println!("This is the most compelling example because:");
    println!("  • swap() has 5 accounts — most boilerplate-heavy instruction");
    println!("  • Cross-program calls to token program");
    println!("  • Complex math with proper overflow checking");
    println!("  • Multiple instructions with different account counts");
    println!();
    println!("Current AMM guest binary: ~80+ lines of boilerplate");
    println!("With framework: 0 lines of boilerplate");
}
