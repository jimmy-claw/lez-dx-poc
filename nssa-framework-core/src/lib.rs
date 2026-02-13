//! # NSSA Framework Core
//!
//! Core types and traits for the NSSA program framework.
//! This crate provides the foundational types that both the proc-macro
//! and user programs depend on.

pub mod error;
pub mod types;
pub mod idl;
pub mod validation;

pub mod prelude {
    pub use crate::error::{NssaError, NssaResult};
    pub use crate::types::{NssaOutput, AccountConstraint};
    pub use crate::validation::validate_accounts;
}
