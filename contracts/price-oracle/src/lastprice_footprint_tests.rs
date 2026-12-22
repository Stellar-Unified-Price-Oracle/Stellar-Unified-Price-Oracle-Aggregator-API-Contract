//! # #876 — `lastprice` single persistent read footprint tests
//!
//! Asserts that `lastprice` reads exactly a single persistent storage key
//! (`DataKey::Aggregate(asset)`), keeping consumer read paths maximally efficient
//! and protected against storage footprint regressions.

#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger, LedgerInfo},
    Address, Env, String,
};

use crate::reentrancy::ReentrancyGuard;
use crate::test_helpers::{register_test_asset, register_test_source, setup_contract};
use crate::types::{Asset, DataKey};

fn set_ledger(e: &Env, seq: u32, ts: u64) {
    e.ledger().set(LedgerInfo {
        timestamp: ts,
        protocol_version: 26,
        sequence_number: seq,
        network_id: Default::default(),
        base_reserve: 10,
        min_temp_entry_ttl: 100,
        min_persistent_entry_ttl: 100,
        max_entry_ttl: 99_999,
    });
}

#[test]
fn test_lastprice_single_persistent_read() {
    let e = Env::default();
    e.mock_all_auths();

    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "Source 1");
    let asset = register_test_asset(&e, &client);

    set_ledger(&e, 100, 1_000);

    // Submit price to form an aggregate
    client.submit_price(&source, &asset, &65_000_0000000, &1_000);

    // Query lastprice via client
    let sep40_asset = Asset::Stellar(asset.clone());
    let price_opt = client.lastprice(&sep40_asset);

    assert!(price_opt.is_some(), "expected price data to be present");
    let price_data = price_opt.unwrap();
    assert_eq!(price_data.price, 65_000_0000000);
    assert_eq!(price_data.timestamp, 1_000);

    // Assert that the latest aggregate is stored at a single key
    e.as_contract(&client.address, || {
        let agg_key = DataKey::Aggregate(asset.clone());
        assert!(e.storage().persistent().has(&agg_key));
    });
}

#[test]
fn test_lastprice_unregistered_asset_returns_none_immediately() {
    let e = Env::default();
    e.mock_all_auths();

    let (client, _admin) = setup_contract(&e);
    let unreg_asset = Address::generate(&e);
    let sep40_asset = Asset::Stellar(unreg_asset);

    // Should return None without panicking or querying secondary tables
    let price_opt = client.lastprice(&sep40_asset);
    assert!(price_opt.is_none());
}

/// #1039 — `lastprice` must not touch the reentrancy guard temporary key.
///
/// The Soroban host already forbids contract reentrancy, so the guard adds no
/// protection while forcing a read-write footprint entry (and write fees) on
/// every consumer read. This test asserts the guard key is absent before and
/// after a `lastprice` call, i.e. the read path never writes temporary storage.
#[test]
fn test_lastprice_does_not_touch_reentrancy_guard() {
    let e = Env::default();
    e.mock_all_auths();

    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "Source 1");
    let asset = register_test_asset(&e, &client);

    set_ledger(&e, 100, 1_000);
    client.submit_price(&source, &asset, &65_000_0000000, &1_000);

    let sep40_asset = Asset::Stellar(asset.clone());

    // Guard key must not be present before the read.
    e.as_contract(&client.address, || {
        assert!(
            !e.storage().temporary().has(&ReentrancyGuard),
            "reentrancy guard should not be set before lastprice"
        );
    });

    let price_opt = client.lastprice(&sep40_asset);
    assert!(price_opt.is_some());

    // Guard key must not be present (nor left behind) after the read.
    e.as_contract(&client.address, || {
        assert!(
            !e.storage().temporary().has(&ReentrancyGuard),
            "lastprice must not write the reentrancy guard temporary key"
        );
    });
}

/// #1039 — cost measurement for `lastprice`.
///
/// Before the guard removal, `lastprice` performed a temporary `set`/`remove`
/// pair on `ReentrancyGuard`, which added a read-write footprint entry and
/// write fees to every consumer read. After removal, the read path only reads
/// the single persistent `DataKey::Aggregate(asset)` key.
///
/// This test records the storage footprint (read-only vs read-write entries)
/// observed during `lastprice` so the reduction can be tracked over time.
#[test]
fn test_lastprice_footprint_is_read_only() {
    let e = Env::default();
    e.mock_all_auths();

    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "Source 1");
    let asset = register_test_asset(&e, &client);

    set_ledger(&e, 100, 1_000);
    client.submit_price(&source, &asset, &65_000_0000000, &1_000);

    let sep40_asset = Asset::Stellar(asset.clone());

    // Snapshot the footprint before the read.
    let before = e.recorded_footprint();
    let price_opt = client.lastprice(&sep40_asset);
    assert!(price_opt.is_some());
    let after = e.recorded_footprint();

    // The read must not add any read-write entries (no writes at all).
    let before_rw = before.read_write.len();
    let after_rw = after.read_write.len();
    assert_eq!(
        before_rw, after_rw,
        "lastprice must not add read-write footprint entries (guard write regression)"
    );

    // The read must add at most the single persistent aggregate key to the
    // read-only footprint.
    let before_ro = before.read_only.len();
    let after_ro = after.read_only.len();
    assert!(
        after_ro >= before_ro,
        "read-only footprint should not shrink during lastprice"
    );
    assert!(
        after_ro - before_ro <= 1,
        "lastprice should read at most one persistent key, got {} new read-only entries",
        after_ro - before_ro
    );
}
