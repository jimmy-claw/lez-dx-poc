# NSSA Framework — Proof of Concept

> Developer framework for building programs on NSSA/LEZ, inspired by Anchor for Solana.

## What's Here

```
lssa-dx-poc/
├── README.md                          ← You are here
├── nssa-framework/                    ← Umbrella crate (re-exports)
│   └── src/lib.rs
├── nssa-framework-core/               ← Core types, errors, IDL format
│   └── src/
│       ├── lib.rs
│       ├── error.rs                   ← Structured errors (replaces panics)
│       ├── types.rs                   ← NssaOutput, AccountConstraint, etc.
│       ├── validation.rs              ← Account validation helpers
│       └── idl.rs                     ← IDL schema (JSON format)
├── nssa-framework-macros/             ← Proc-macro crate
│   └── src/lib.rs                     ← #[nssa_program] + #[instruction]
└── examples/
    ├── token-program-before.rs        ← Current pattern (boilerplate)
    ├── token-program-after.rs         ← With framework (clean!)
    ├── amm-program-after.rs           ← Complex example (5 accounts, CPI)
    └── generated-idl.json             ← Example IDL output
```

## The Problem

Every NSSA program requires ~50-80+ lines of boilerplate in the guest binary:
- `read_nssa_inputs()` / `write_nssa_outputs()` ceremony
- Manual instruction enum definition
- Match-dispatch with copy-paste account destructuring
- `.expect()` panics with no error codes
- No account validation beyond count checking

## The Solution

```rust
// BEFORE: 50+ lines of boilerplate per guest binary
fn main() {
    let (ProgramInput { pre_states, instruction }, instruction_words) 
        = read_nssa_inputs::<Instruction>();
    let pre_states_clone = pre_states.clone();
    let (post_states, chained_calls) = match instruction {
        Instruction::Transfer { amount } => {
            let [token_def, from, to] = pre_states
                .try_into()
                .expect("Transfer requires exactly 3 accounts");
            token_program::transfer(token_def, from, to, amount)
        }
        // ... repeat for every instruction
    };
    write_nssa_outputs_with_chained_call(instruction_words, pre_states_clone, post_states, chained_calls);
}
```

```rust
// AFTER: Just the business logic
#[nssa_program]
mod token_program {
    #[instruction]
    pub fn transfer(
        token_def: AccountWithMetadata,
        #[account(mut)] from: AccountWithMetadata,
        #[account(mut)] to: AccountWithMetadata,
        amount: u128,
    ) -> NssaResult {
        // Only your business logic here
    }
}
```

## What the Macro Generates

1. **Instruction enum** — derived from function signatures with Borsh serialization
2. **`fn main()`** — the full guest binary entry point
3. **Dispatch logic** — match on instruction, destructure accounts
4. **Account validation** — count checking with proper error types
5. **Error handling** — Result-based instead of panics

## Key Design Decisions

1. **Account params come first, then instruction args** — the macro distinguishes them by type (`AccountWithMetadata` = account, everything else = arg)
2. **Read-only by default** — accounts without `#[account(mut)]` are read-only
3. **`#[account(init)]` implies mut** — initialized accounts are always writable
4. **Result-based errors** — `NssaResult` with structured `NssaError` codes
5. **IDL compatibility** — designed to generate Anchor-compatible IDL JSON

## Next Steps

See the full analysis document (`lssa-dx-analysis.md`) for:
- Complete pain point analysis (9 issues identified)
- Comparison with Solana/Anchor and Ethereum approaches
- 5-phase implementation roadmap
- Risk assessment and design decisions
