//! # NSSA Framework
//!
//! A developer framework for building programs on NSSA/LEZ,
//! similar to Anchor for Solana.
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use nssa_framework::prelude::*;
//!
//! #[nssa_program]
//! mod my_program {
//!     #[instruction]
//!     pub fn initialize(
//!         #[account(init)] state: AccountWithMetadata,
//!         name: String,
//!     ) -> NssaResult {
//!         let data = MyState { name, counter: 0 };
//!         Ok(NssaOutput::states_only(vec![
//!             AccountPostStateWrapper::new(state.id, borsh::to_vec(&data).unwrap())
//!                 .with_claim(),
//!         ]))
//!     }
//! }
//! ```

// Re-export the proc macros
pub use nssa_framework_macros::{nssa_program, instruction};

// Re-export core types
pub use nssa_framework_core::*;

pub mod prelude {
    pub use crate::nssa_program;
    pub use crate::instruction;
    pub use nssa_framework_core::prelude::*;
    pub use nssa_framework_core::types::{
        NssaOutput, AccountPostStateWrapper, ChainedCallWrapper, AccountConstraint,
    };
    pub use nssa_framework_core::error::{NssaError, NssaResult};
    pub use nssa_framework_core::idl::NssaIdl;
    pub use borsh::{BorshSerialize, BorshDeserialize};
}
