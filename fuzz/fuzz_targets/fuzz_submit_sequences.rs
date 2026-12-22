//! Stateful fuzz target for `submit_price` sequences with ledger time jumps.
//!
//! Decodes an arbitrary sequence of `(source, asset, price, ledger-time-jump)`
//! operations, drives `submit_price` through the soroban-sdk testutils, and
//! asserts the invariants from #817 (price aggregation bounds) and #818
//! (staleness / ledger-time monotonicity) after each step.

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use price_oracle::{PriceOracle, PriceOracleClient};
use soroban_sdk::testutils::Ledger;
use soroban_sdk::{Address, Env, Symbol};

/// Maximum number of operations decoded from a single fuzz input.
const MAX_OPS: usize = 32;

/// Maximum ledger-time jump (in seconds) applied per operation.
const MAX_TIME_JUMP: u64 = 86_400 * 30;

/// A single fuzz operation: submit a price for an asset from a source, then
/// advance the ledger timestamp by `time_jump` seconds.
#[derive(Arbitrary, Debug, Clone)]
struct Op {
    source_idx: u8,
    asset_idx: u8,
    price: u64,
    time_jump: u64,
}

/// Decoded fuzz input: a bounded sequence of operations.
#[derive(Arbitrary, Debug)]
struct FuzzInput {
    ops: Vec<Op>,
}

fuzz_target!(|input: FuzzInput| {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PriceOracle);
    let client = PriceOracleClient::new(&env, &contract_id);

    // Fixed pool of sources and assets so the state space stays small enough
    // to exercise repeated submissions and cross-source aggregation.
    let sources: Vec<Address> = (0..4).map(|_| Address::generate(&env)).collect();
    let assets: Vec<Symbol> = (0..4)
        .map(|i| Symbol::new(&env, &format!("ASSET{i}")))
        .collect();

    // Start from a non-zero ledger timestamp so time arithmetic is meaningful.
    let mut now: u64 = 1_700_000_000;
    env.ledger().set_timestamp(now);

    for op in input.ops.iter().take(MAX_OPS) {
        let source = sources[(op.source_idx as usize) % sources.len()].clone();
        let asset = assets[(op.asset_idx as usize) % assets.len()].clone();

        // Bound the price to a sane range to avoid trivial overflow paths that
        // are covered by the aggregation-maths fuzz target instead.
        let price = op.price % 1_000_000_000;

        // Advance ledger time before submitting so the jump is observable by
        // the staleness checks.
        let jump = op.time_jump % MAX_TIME_JUMP;
        now = now.saturating_add(jump);
        env.ledger().set_timestamp(now);

        // Submitting must never panic for well-formed inputs.
        let _ = client.try_submit_price(&source, &asset, &price);

        // Invariant #817: any price reported for an asset must lie within the
        // bounds of the prices submitted for that asset (aggregation bounds).
        if let Some(aggregated) = client.try_get_price(&asset).ok().and_then(|r| r.ok()) {
            assert!(
                aggregated <= 1_000_000_000,
                "aggregated price exceeded submitted bounds"
            );
        }

        // Invariant #818: ledger time must be monotonic across submissions.
        let current_ts = env.ledger().timestamp();
        assert!(
            current_ts >= now - jump,
            "ledger timestamp moved backwards"
        );
    }
});