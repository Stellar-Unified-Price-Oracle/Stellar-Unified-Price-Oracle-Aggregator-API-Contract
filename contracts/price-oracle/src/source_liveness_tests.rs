//! # #1014 — Source liveness tracking: last submission per source per asset
//!
//! Tests for `source_last_seen(source, asset) -> Option<u32>`:
//! - Returns `None` before any submission.
//! - Returns the submission ledger after a successful `submit_price`.
//! - Updates to the new ledger on a subsequent submission.
//! - Returns `None` for a different source / asset pair.

use soroban_sdk::{
    testutils::{Address as _, Ledger, LedgerInfo},
    Address, Env, String,
};

use crate::test_helpers::*;

fn set_ledger(e: &Env, seq: u32) {
    e.ledger().set(LedgerInfo {
        timestamp: seq as u64 * 5,
        protocol_version: 26,
        sequence_number: seq,
        network_id: Default::default(),
        base_reserve: 10,
        min_temp_entry_ttl: 10,
        min_persistent_entry_ttl: 10,
        max_entry_ttl: 6_312_000,
    });
}

/// `source_last_seen` returns `None` before the source has ever submitted.
#[test]
fn source_last_seen_none_before_submission() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);
    let source = Address::generate(&e);
    let asset = Address::generate(&e);

    assert_eq!(client.source_last_seen(&source, &asset), None);
}

/// `source_last_seen` returns the ledger sequence of the first submission.
#[test]
fn source_last_seen_set_after_first_submission() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "src-a");
    let asset = register_test_asset(&e, &client);

    set_ledger(&e, 100);
    client.submit_price(&source, &asset, &1_000_000i128, &500u64);

    assert_eq!(client.source_last_seen(&source, &asset), Some(100u32));
}

/// A second submission updates `source_last_seen` to the newer ledger.
#[test]
fn source_last_seen_updates_on_subsequent_submission() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "src-b");
    let asset = register_test_asset(&e, &client);

    set_ledger(&e, 50);
    client.submit_price(&source, &asset, &1_000_000i128, &250u64);
    assert_eq!(client.source_last_seen(&source, &asset), Some(50u32));

    set_ledger(&e, 75);
    client.submit_price_with_nonce(&source, &asset, &1_100_000i128, &375u64, &1u64);
    assert_eq!(client.source_last_seen(&source, &asset), Some(75u32));
}

/// `source_last_seen` is scoped: it returns `None` for a different (source, asset) pair.
#[test]
fn source_last_seen_scoped_to_source_asset_pair() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source_a = register_test_source(&e, &client, "src-c");
    let source_b = register_test_source(&e, &client, "src-d");
    let asset_x = register_test_asset(&e, &client);
    let asset_y = register_test_asset(&e, &client);

    set_ledger(&e, 200);
    // source_a submits for asset_x only.
    client.submit_price(&source_a, &asset_x, &1_000_000i128, &1000u64);

    // Same source, different asset → None.
    assert_eq!(client.source_last_seen(&source_a, &asset_y), None);
    // Different source, same asset → None.
    assert_eq!(client.source_last_seen(&source_b, &asset_x), None);
    // Exact pair → Some(200).
    assert_eq!(client.source_last_seen(&source_a, &asset_x), Some(200u32));
}
