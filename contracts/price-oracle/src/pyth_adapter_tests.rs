#![cfg(test)]
//! Integration tests for the Pyth price feed adapter (#1008).

use soroban_sdk::{
    testutils::{Address as _, Ledger, LedgerInfo},
    Address, BytesN, Env, String,
};

use crate::pyth_adapter;
use crate::test_helpers::{register_test_asset, register_test_source, setup_contract};
use crate::types::{PythPriceAttestation};

/// Creates a zeroed 32-byte feed ID.
fn zero_feed_id(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[0u8; 32])
}

/// Creates a feed ID with a distinguishing byte.
fn make_feed_id(env: &Env, byte: u8) -> BytesN<32> {
    let mut arr = [0u8; 32];
    arr[0] = byte;
    BytesN::from_array(env, &arr)
}

fn set_ledger(env: &Env, sequence: u32, timestamp: u64) {
    env.ledger().set(LedgerInfo {
        timestamp,
        protocol_version: 22,
        sequence_number: sequence,
        network_id: Default::default(),
        base_reserve: 10,
        min_temp_entry_ttl: 10,
        min_persistent_entry_ttl: 10,
        max_entry_ttl: 100_000,
    });
}

// ---------------------------------------------------------------------------
// scale_pyth_price unit tests
// ---------------------------------------------------------------------------

#[test]
fn scale_positive_exponent() {
    // price = 100, expo = 2, target = 4: net = 6, result = 100 * 10^6 = 100_000_000
    assert_eq!(
        pyth_adapter::scale_pyth_price(100, 2, 4),
        Some(100_000_000)
    );
}

#[test]
fn scale_negative_expo_larger_target() {
    // price = 50_000_000 (expo = -6), target = 7: net = 1
    // result = 50_000_000 * 10 = 500_000_000
    assert_eq!(
        pyth_adapter::scale_pyth_price(50_000_000, -6, 7),
        Some(500_000_000)
    );
}

#[test]
fn scale_zero_price_returns_none() {
    assert!(pyth_adapter::scale_pyth_price(0, -8, 18).is_none());
}

#[test]
fn scale_negative_price_returns_none() {
    assert!(pyth_adapter::scale_pyth_price(-1, -8, 18).is_none());
}

// ---------------------------------------------------------------------------
// confidence_ok unit tests
// ---------------------------------------------------------------------------

#[test]
fn confidence_exactly_at_limit() {
    // price = 10_000, conf = 200 (2 %), max_bps = 200 (2 %)
    // 200 * 10_000 / 10_000 = 200 ≤ 200 → ok
    assert!(pyth_adapter::confidence_ok(10_000, 200, 200));
}

#[test]
fn confidence_one_over_limit() {
    // price = 10_000, conf = 201 → 201 bps > 200 → reject
    assert!(!pyth_adapter::confidence_ok(10_000, 201, 200));
}

#[test]
fn confidence_check_disabled_zero_bps() {
    assert!(pyth_adapter::confidence_ok(1, 1_000_000, 0));
}

// ---------------------------------------------------------------------------
// Contract-level integration tests
// ---------------------------------------------------------------------------

#[test]
fn test_register_and_get_pyth_feed() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 1, 1_000);

    let (client, _admin) = setup_contract(&env);
    let asset = register_test_asset(&env, &client);
    let feed_id = make_feed_id(&env, 0xAB);

    // Register a feed mapping.
    client.pyth_register_feed(&asset, &feed_id, &18u32, &200u32, &true);

    let mapping = client.pyth_get_feed(&asset);
    assert!(mapping.is_some());
    let m = mapping.unwrap();
    assert_eq!(m.feed_id, feed_id);
    assert_eq!(m.oracle_decimals, 18);
    assert_eq!(m.max_confidence_bps, 200);
    assert!(m.enabled);
}

#[test]
fn test_set_pyth_config() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 1, 1_000);

    let (client, _admin) = setup_contract(&env);

    client.pyth_set_config(&120u64, &true);

    let cfg = client.pyth_get_config();
    assert_eq!(cfg.max_staleness_secs, 120);
    assert!(cfg.enabled);
}

#[test]
fn test_pyth_submit_price_success() {
    let env = Env::default();
    env.mock_all_auths();
    // Ledger timestamp = 10_000 (seconds)
    set_ledger(&env, 10, 10_000);

    let (client, _admin) = setup_contract(&env);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&env, &client, "PythRelayer");
    let asset = register_test_asset(&env, &client);

    let feed_id = make_feed_id(&env, 0x01);

    // Register the feed mapping: decimals=7, no confidence limit.
    client.pyth_register_feed(&asset, &feed_id, &7u32, &0u32, &true);
    // Set staleness to 60 s.
    client.pyth_set_config(&60u64, &true);

    // Attestation: price = 60_000_0000000 (expo = -7 → $60_000.000_0000),
    // publish_time = 9_990 (10 s ago, within 60 s).
    // scale: price * 10^(7 + (-7)) = price * 1 = 60_000_0000000
    let attestation = PythPriceAttestation {
        feed_id: feed_id.clone(),
        price: 600_000_000_000,
        conf: 10_000,
        expo: -7,
        publish_time: 9_990,
    };

    client.pyth_submit_price(&source, &asset, &attestation);

    // After submission with min_sources=1, the aggregate should be set.
    let data = client.lastprice(&crate::Asset::Stellar(asset));
    assert!(data.is_some());
    assert_eq!(data.unwrap().price, 600_000_000_000);
}

#[test]
#[should_panic]
fn test_pyth_submit_stale_attestation_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 10, 10_000);

    let (client, _admin) = setup_contract(&env);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&env, &client, "PythRelayer");
    let asset = register_test_asset(&env, &client);

    let feed_id = make_feed_id(&env, 0x02);
    client.pyth_register_feed(&asset, &feed_id, &7u32, &0u32, &true);
    client.pyth_set_config(&60u64, &true);

    // publish_time = 9_000 → age = 1_000 s > 60 s → stale.
    let attestation = PythPriceAttestation {
        feed_id,
        price: 600_000_000_000,
        conf: 0,
        expo: -7,
        publish_time: 9_000,
    };
    client.pyth_submit_price(&source, &asset, &attestation);
}

#[test]
#[should_panic]
fn test_pyth_submit_wide_confidence_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 10, 10_000);

    let (client, _admin) = setup_contract(&env);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&env, &client, "PythRelayer");
    let asset = register_test_asset(&env, &client);

    let feed_id = make_feed_id(&env, 0x03);
    // max_confidence_bps = 50 (0.5 %)
    client.pyth_register_feed(&asset, &feed_id, &7u32, &50u32, &true);
    client.pyth_set_config(&60u64, &true);

    // conf = 10_000 on price = 100_000 → 10 % >> 0.5 % → rejected.
    let attestation = PythPriceAttestation {
        feed_id,
        price: 100_000,
        conf: 10_000,
        expo: 0,
        publish_time: 9_990,
    };
    client.pyth_submit_price(&source, &asset, &attestation);
}

#[test]
#[should_panic]
fn test_pyth_submit_feed_id_mismatch_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 10, 10_000);

    let (client, _admin) = setup_contract(&env);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&env, &client, "PythRelayer");
    let asset = register_test_asset(&env, &client);

    let feed_id = make_feed_id(&env, 0xAA);
    client.pyth_register_feed(&asset, &feed_id, &7u32, &0u32, &true);
    client.pyth_set_config(&60u64, &true);

    // Wrong feed_id in attestation.
    let wrong_feed_id = make_feed_id(&env, 0xBB);
    let attestation = PythPriceAttestation {
        feed_id: wrong_feed_id,
        price: 100_000,
        conf: 0,
        expo: 0,
        publish_time: 9_990,
    };
    client.pyth_submit_price(&source, &asset, &attestation);
}

#[test]
#[should_panic]
fn test_pyth_set_config_zero_staleness_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    set_ledger(&env, 1, 1_000);

    let (client, _admin) = setup_contract(&env);
    // staleness = 0 is invalid.
    client.pyth_set_config(&0u64, &true);
}
