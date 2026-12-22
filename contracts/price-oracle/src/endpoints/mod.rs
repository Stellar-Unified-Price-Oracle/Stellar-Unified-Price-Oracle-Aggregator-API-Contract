//! Per-domain `#[contractimpl]` blocks for [`crate::PriceOracleContract`].
//!
//! `lib.rs` keeps the contract type, shared helpers and re-exports; each
//! submodule here owns one domain of entrypoints. Splitting the impl blocks
//! across files does not change the generated ABI: the Soroban
//! `#[contractimpl]` macro emits the same exported symbols regardless of which
//! module the `impl` block lives in.

#[allow(dead_code, unused_imports)]
pub mod admin;
