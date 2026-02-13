//! # Token Program — BEFORE (Current Pattern)
//!
//! This shows the current boilerplate required for every NSSA guest binary.
//! This file is the guest binary entry point (guest/src/bin/token.rs).
//!
//! Note: This won't compile outside the NSSA workspace — it's here for comparison.

/*
use borsh::{BorshDeserialize, BorshSerialize};
use nssa_core::account::AccountWithMetadata;
use nssa_core::program::{
    read_nssa_inputs, write_nssa_outputs_with_chained_call,
    AccountPostState, ChainedCall, ProgramInput,
};

// The instruction enum — must be manually defined and kept in sync
#[derive(BorshSerialize, BorshDeserialize)]
pub enum Instruction {
    Create { name: String, supply: u128 },
    Mint { amount: u128 },
    Transfer { amount: u128 },
    Burn { amount: u128 },
}

// ===== BOILERPLATE STARTS HERE =====
fn main() {
    // Step 1: Read inputs from zkVM host (boilerplate)
    let (ProgramInput { pre_states, instruction }, instruction_words)
        = read_nssa_inputs::<Instruction>();

    // Step 2: Clone pre-states for later output (boilerplate)
    let pre_states_clone = pre_states.clone();

    // Step 3: Match-dispatch to handlers (boilerplate, grows with every instruction)
    let (post_states, chained_calls): (Vec<AccountPostState>, Vec<ChainedCall>) =
        match instruction {
            Instruction::Create { name, supply } => {
                // Step 3a: Destructure accounts by count (error-prone!)
                let [token_def, holding] = pre_states
                    .try_into()
                    .expect("Create requires exactly 2 accounts");
                // No ownership validation!
                // No initialization check!
                token_program::create::create(token_def, holding, name, supply)
            }
            Instruction::Mint { amount } => {
                let [token_def, holding] = pre_states
                    .try_into()
                    .expect("Mint requires exactly 2 accounts");
                token_program::mint::mint(token_def, holding, amount)
            }
            Instruction::Transfer { amount } => {
                let [token_def, from, to] = pre_states
                    .try_into()
                    .expect("Transfer requires exactly 3 accounts");
                // No check that 'from' is owned by sender!
                token_program::transfer::transfer(token_def, from, to, amount)
            }
            Instruction::Burn { amount } => {
                let [token_def, holding] = pre_states
                    .try_into()
                    .expect("Burn requires exactly 2 accounts");
                token_program::burn::burn(token_def, holding, amount)
            }
        };

    // Step 4: Write outputs back to zkVM host (boilerplate)
    write_nssa_outputs_with_chained_call(
        instruction_words,
        pre_states_clone,
        post_states,
        chained_calls,
    );
}
// ===== BOILERPLATE ENDS HERE =====
// Total: ~50 lines of boilerplate for 4 instructions
// Every new instruction adds ~8 lines to the match block
// Zero compile-time safety for account counts/types
*/

fn main() {
    println!("This file is for comparison only — see token-program-after.rs");
}
