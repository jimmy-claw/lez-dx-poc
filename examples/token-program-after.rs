//! # Token Program — AFTER (With nssa-framework)
//!
//! The same token program rewritten using the nssa-framework proc macros.
//! This replaces BOTH the guest binary AND the instruction enum definition.
//!
//! Note: This won't compile without the full NSSA core dependency — 
//! it's here to show the target developer experience.

/*
use nssa_framework::prelude::*;
use nssa_core::account::AccountWithMetadata;
use nssa_core::program::{AccountPostState, ChainedCall};

// Data types for account state
#[derive(BorshSerialize, BorshDeserialize)]
pub struct TokenDefinition {
    pub name: String,
    pub total_supply: u128,
    pub decimals: u8,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct Holding {
    pub balance: u128,
    pub owner: [u8; 32],
}

// Custom error codes for this program
#[derive(Debug)]
pub enum TokenError {
    InsufficientBalance = 0,
    Unauthorized = 1,
    SupplyOverflow = 2,
}

// ============================================================
// THE ENTIRE GUEST BINARY — Compare to 50+ lines above!
// ============================================================
#[nssa_program]
mod token_program {
    use super::*;

    /// Create a new token type with initial supply.
    #[instruction]
    pub fn create(
        #[account(init)]  // Must be uninitialized — framework checks this
        token_def: AccountWithMetadata,
        #[account(init)]  // Must be uninitialized
        holding: AccountWithMetadata,
        name: String,     // Instruction argument — goes into the Instruction enum
        supply: u128,     // Instruction argument
    ) -> NssaResult {
        let token = TokenDefinition {
            name,
            total_supply: supply,
            decimals: 18,
        };
        let hold = Holding {
            balance: supply,
            owner: holding.account.id.0,
        };

        Ok(NssaOutput::states_only(vec![
            AccountPostStateWrapper::new(
                token_def.account.id.0,
                borsh::to_vec(&token).map_err(|e| NssaError::SerializationError {
                    message: e.to_string(),
                })?,
            ).with_claim(),
            AccountPostStateWrapper::new(
                holding.account.id.0,
                borsh::to_vec(&hold).map_err(|e| NssaError::SerializationError {
                    message: e.to_string(),
                })?,
            ).with_claim(),
        ]))
    }

    /// Mint additional tokens to a holding account.
    #[instruction]
    pub fn mint(
        #[account(mut)]  // Must exist, will be modified
        token_def: AccountWithMetadata,
        #[account(mut)]  // Must exist, will be modified  
        holding: AccountWithMetadata,
        amount: u128,
    ) -> NssaResult {
        let mut token: TokenDefinition = borsh::from_slice(&token_def.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 0,
                message: e.to_string(),
            })?;
        let mut hold: Holding = borsh::from_slice(&holding.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 1,
                message: e.to_string(),
            })?;

        token.total_supply = token.total_supply
            .checked_add(amount)
            .ok_or(NssaError::Overflow { operation: "mint supply".into() })?;
        hold.balance = hold.balance
            .checked_add(amount)
            .ok_or(NssaError::Overflow { operation: "mint balance".into() })?;

        Ok(NssaOutput::states_only(vec![
            AccountPostStateWrapper::new(
                token_def.account.id.0,
                borsh::to_vec(&token).unwrap(),
            ),
            AccountPostStateWrapper::new(
                holding.account.id.0,
                borsh::to_vec(&hold).unwrap(),
            ),
        ]))
    }

    /// Transfer tokens between holding accounts.
    #[instruction]
    pub fn transfer(
        token_def: AccountWithMetadata,       // Read-only (no attribute = read-only)
        #[account(mut)] from: AccountWithMetadata,
        #[account(mut)] to: AccountWithMetadata,
        amount: u128,
    ) -> NssaResult {
        let mut from_hold: Holding = borsh::from_slice(&from.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 1,
                message: e.to_string(),
            })?;
        let mut to_hold: Holding = borsh::from_slice(&to.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 2,
                message: e.to_string(),
            })?;

        // Proper error handling instead of panic!
        if from_hold.balance < amount {
            return Err(NssaError::InsufficientBalance {
                available: from_hold.balance,
                requested: amount,
            });
        }

        from_hold.balance -= amount;
        to_hold.balance = to_hold.balance
            .checked_add(amount)
            .ok_or(NssaError::Overflow { operation: "transfer credit".into() })?;

        Ok(NssaOutput::states_only(vec![
            AccountPostStateWrapper::new(from.account.id.0, borsh::to_vec(&from_hold).unwrap()),
            AccountPostStateWrapper::new(to.account.id.0, borsh::to_vec(&to_hold).unwrap()),
        ]))
    }

    /// Burn tokens from a holding account.
    #[instruction]
    pub fn burn(
        #[account(mut)] token_def: AccountWithMetadata,
        #[account(mut)] holding: AccountWithMetadata,
        amount: u128,
    ) -> NssaResult {
        let mut token: TokenDefinition = borsh::from_slice(&token_def.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 0,
                message: e.to_string(),
            })?;
        let mut hold: Holding = borsh::from_slice(&holding.account.data)
            .map_err(|e| NssaError::DeserializationError {
                account_index: 1,
                message: e.to_string(),
            })?;

        if hold.balance < amount {
            return Err(NssaError::InsufficientBalance {
                available: hold.balance,
                requested: amount,
            });
        }

        hold.balance -= amount;
        token.total_supply -= amount;

        Ok(NssaOutput::states_only(vec![
            AccountPostStateWrapper::new(
                token_def.account.id.0,
                borsh::to_vec(&token).unwrap(),
            ),
            AccountPostStateWrapper::new(
                holding.account.id.0,
                borsh::to_vec(&hold).unwrap(),
            ),
        ]))
    }
}

// ============================================================
// WHAT THE MACRO GENERATES (conceptually):
// ============================================================
//
// 1. An Instruction enum:
//    #[derive(BorshSerialize, BorshDeserialize)]
//    pub enum Instruction {
//        Create { name: String, supply: u128 },
//        Mint { amount: u128 },
//        Transfer { amount: u128 },
//        Burn { amount: u128 },
//    }
//
// 2. A main() function:
//    fn main() {
//        let (ProgramInput { pre_states, instruction }, instruction_words)
//            = read_nssa_inputs::<Instruction>();
//        let pre_states_clone = pre_states.clone();
//        let result = match instruction {
//            Instruction::Create { name, supply } => {
//                let [token_def, holding] = pre_states.try_into()
//                    .map_err(|v| NssaError::AccountCountMismatch { expected: 2, actual: v.len() })?;
//                // ↑ Generated! Type-safe account count checking with proper error
//                token_program::create(token_def, holding, name, supply)
//            }
//            Instruction::Mint { amount } => { ... }
//            Instruction::Transfer { amount } => { ... }
//            Instruction::Burn { amount } => { ... }
//        };
//        let (post_states, chained_calls) = result.unwrap_or_else(|e| panic!(...));
//        write_nssa_outputs_with_chained_call(instruction_words, pre_states_clone, post_states, chained_calls);
//    }
//
// 3. IDL JSON (at build time):
//    { "name": "token_program", "instructions": [...], ... }
*/

fn main() {
    println!("This file demonstrates the target DX — see comments for details");
    println!();
    println!("Key improvements over current pattern:");
    println!("  ✓ Zero boilerplate (no manual read/dispatch/write)");
    println!("  ✓ Instruction enum auto-generated from function signatures");
    println!("  ✓ Account count validated with proper error messages");
    println!("  ✓ Account constraints declared inline (#[account(mut, init)])");
    println!("  ✓ Result-based error handling (no panics!)");
    println!("  ✓ IDL auto-generated for client SDK generation");
    println!("  ✓ Each instruction is a single function — just business logic");
}
