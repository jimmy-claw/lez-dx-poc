//! Core types for the NSSA framework.

use borsh::{BorshDeserialize, BorshSerialize};

/// Output from an instruction handler.
///
/// This replaces the tuple `(Vec<AccountPostState>, Vec<ChainedCall>)`
/// pattern with a named struct for clarity.
#[derive(Debug, Clone)]
pub struct NssaOutput {
    /// Post-states for accounts modified by this instruction.
    /// Maps to `Vec<AccountPostState>` in NSSA core.
    pub post_states: Vec<AccountPostStateWrapper>,
    
    /// Chained calls (CPI) to other programs.
    /// Maps to `Vec<ChainedCall>` in NSSA core.
    pub chained_calls: Vec<ChainedCallWrapper>,
}

impl NssaOutput {
    /// Create an output with only post-states and no chained calls.
    pub fn states_only(post_states: Vec<AccountPostStateWrapper>) -> Self {
        Self {
            post_states,
            chained_calls: vec![],
        }
    }

    /// Create an empty output (no state changes, no chained calls).
    pub fn empty() -> Self {
        Self {
            post_states: vec![],
            chained_calls: vec![],
        }
    }
}

/// Wrapper around NSSA core's AccountPostState.
/// In a real implementation, this would be a newtype over the actual type.
#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct AccountPostStateWrapper {
    pub account_id: [u8; 32],
    pub data: Vec<u8>,
    pub claim_if_default: bool,
}

impl AccountPostStateWrapper {
    pub fn new(account_id: [u8; 32], data: Vec<u8>) -> Self {
        Self {
            account_id,
            data,
            claim_if_default: false,
        }
    }

    pub fn with_claim(mut self) -> Self {
        self.claim_if_default = true;
        self
    }
}

/// Wrapper around NSSA core's ChainedCall.
#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct ChainedCallWrapper {
    pub program_id: [u8; 32],
    pub instruction: Vec<u8>,
    pub accounts: Vec<[u8; 32]>,
}

/// Account constraint flags used by the proc-macro.
///
/// These are parsed from `#[account(...)]` attributes and used
/// at runtime to validate accounts before passing them to handlers.
#[derive(Debug, Clone, Default)]
pub struct AccountConstraint {
    /// Account data will be modified
    pub mutable: bool,
    /// Account must be in default/uninitialized state (maps to claim_if_default)
    pub init: bool,
    /// Required owner program ID (if any)
    pub owner: Option<[u8; 32]>,
    /// Account must be a signer of the transaction
    pub signer: bool,
    /// PDA seeds for derivation verification
    pub seeds: Option<Vec<Vec<u8>>>,
}

/// Metadata about an instruction, used for IDL generation.
#[derive(Debug, Clone)]
pub struct InstructionMeta {
    pub name: String,
    pub accounts: Vec<AccountMeta>,
    pub args: Vec<ArgMeta>,
}

/// Metadata about an account parameter.
#[derive(Debug, Clone)]
pub struct AccountMeta {
    pub name: String,
    pub writable: bool,
    pub init: bool,
    pub owner: Option<String>,
    pub signer: bool,
    pub pda_seeds: Option<Vec<String>>,
}

/// Metadata about an instruction argument.
#[derive(Debug, Clone)]
pub struct ArgMeta {
    pub name: String,
    pub type_name: String,
}
