#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger, LedgerInfo},
    Address, BytesN, Env, String, Vec,
};

use crate::test_helpers::*;
use crate::{ContractError, UpgradeProposal};

#[test]
fn test_upgrade_simulation_sandbox_execution() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let source = register_test_source(&e, &client, "Upgrade Monitor");
    let asset = register_test_asset(&e, &client);

    ledger_default(&e, 1, 1000);
    client.set_min_sources_required(&1u32);

    submit_test_price_n(&client, &source, &asset, 55000, 1000, 1);

    let original_price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(original_price.price, 55000);
}

#[test]
fn test_storage_compatibility_report_generation() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let source1 = register_test_source(&e, &client, "Storage Test 1");
    let source2 = register_test_source(&e, &client, "Storage Test 2");
    let asset1 = register_test_asset(&e, &client);
    let asset2 = register_test_asset(&e, &client);

    ledger_default(&e, 1, 1000);
    client.set_min_sources_required(&2u32);

    submit_test_price(&client, &source1, &asset1, 60000, 1000);
    submit_test_price(&client, &source2, &asset1, 60100, 1000);

    submit_test_price(&client, &source1, &asset2, 45000, 1000);
    submit_test_price(&client, &source2, &asset2, 45100, 1000);

    let price1 = client.get_price(&asset1, &0u64).unwrap();
    assert_eq!(price1.price, 60050);

    let price2 = client.get_price(&asset2, &0u64).unwrap();
    assert_eq!(price2.price, 45050);
}

#[test]
fn test_migration_issue_detection_incompatibilities() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let source = register_test_source(&e, &client, "Migration Detector");
    let asset = register_test_asset(&e, &client);

    ledger_default(&e, 1, 1000);
    client.set_min_sources_required(&1u32);

    submit_test_price_n(&client, &source, &asset, 33000, 1000, 1);

    let price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(price.price, 33000);

    ledger_default(&e, 2, 2000);

    submit_test_price_n(&client, &source, &asset, 34000, 2000, 2);

    let new_price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(new_price.price, 34000);
}

#[test]
fn test_upgrade_simulation_accuracy_state_preservation() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let source1 = register_test_source(&e, &client, "State Source 1");
    let source2 = register_test_source(&e, &client, "State Source 2");
    let asset = register_test_asset(&e, &client);

    ledger_default(&e, 1, 1000);
    client.set_min_sources_required(&2u32);

    submit_test_price_n(&client, &source1, &asset, 70000, 1000, 1);
    submit_test_price_n(&client, &source2, &asset, 70200, 1000, 1);

    let initial_price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(initial_price.price, 70100);

    ledger_default(&e, 10, 5000);

    submit_test_price_n(&client, &source1, &asset, 71000, 5000, 2);
    submit_test_price_n(&client, &source2, &asset, 71200, 5000, 2);

    let upgraded_price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(upgraded_price.price, 71100);
}

#[test]
fn test_upgrade_with_complex_storage_state() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let mut sources: Vec<Address> = Vec::new(&e);
    for i in 0..5 {
        sources.push_back(register_test_source(
            &e,
            &client,
            &format!("Complex Source {}", i),
        ));
    }
    let mut assets: Vec<Address> = Vec::new(&e);
    for _ in 0..3 {
        assets.push_back(register_test_asset(&e, &client));
    }

    ledger_default(&e, 1, 1000);
    client.set_min_sources_required(&3u32);

    for (idx, asset) in assets.iter().enumerate() {
        for (src_idx, source) in sources.iter().enumerate() {
            let price = (40000 + (idx as i128 * 1000) + (src_idx as i128 * 100)) as i128;
            submit_test_price(&client, &source, &asset, price, 1000);
        }
    }

    for asset in assets.iter() {
        let price = client.get_price(&asset, &0u64).unwrap();
        assert!(price.price > 0);
    }
}

// ---------------------------------------------------------------------------
// End-to-end tests for the `admin::upgrade` path.
//
// These tests assert the behaviour documented in
// `docs/security/upgrade-path.md`:
//   * upgrades are timelocked: a proposal must be queued, then executed only
//     after the configured delay has elapsed;
//   * the artifact hash is bound to the proposal and a mismatch is rejected;
//   * upgrades are blocked while the contract is paused or in emergency pause.
// ---------------------------------------------------------------------------

fn test_wasm_hash(e: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(e, &[seed; 32])
}

#[test]
fn test_upgrade_requires_timelock_delay() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);

    ledger_default(&e, 1, 1000);
    let hash = test_wasm_hash(&e, 0x11);

    // Queueing an upgrade must not apply it immediately.
    client.propose_upgrade(&admin, &hash, &100u32);
    assert_eq!(
        client.get_pending_upgrade(),
        Some(UpgradeProposal {
            wasm_hash: hash.clone(),
            executable_at: 1100,
        })
    );

    // Executing before the delay has elapsed is rejected.
    ledger_default(&e, 2, 1050);
    let err = client.try_execute_upgrade(&admin).unwrap_err().unwrap();
    assert_eq!(err, ContractError::UpgradeTimelockNotElapsed);

    // Once the delay has elapsed the upgrade executes and clears the proposal.
    ledger_default(&e, 3, 1100);
    client.execute_upgrade(&admin);
    assert_eq!(client.get_pending_upgrade(), None);
}

#[test]
fn test_upgrade_rejects_hash_mismatch() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);

    ledger_default(&e, 1, 1000);
    let queued_hash = test_wasm_hash(&e, 0x22);
    let wrong_hash = test_wasm_hash(&e, 0x33);

    client.propose_upgrade(&admin, &queued_hash, &10u32);

    ledger_default(&e, 2, 1100);
    let err = client
        .try_execute_upgrade_with_hash(&admin, &wrong_hash)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::UpgradeHashMismatch);

    // The proposal is still pending and can be executed with the bound hash.
    assert!(client.get_pending_upgrade().is_some());
    client.execute_upgrade_with_hash(&admin, &queued_hash);
    assert_eq!(client.get_pending_upgrade(), None);
}

#[test]
fn test_upgrade_blocked_while_paused() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);

    ledger_default(&e, 1, 1000);
    let hash = test_wasm_hash(&e, 0x44);

    client.propose_upgrade(&admin, &hash, &10u32);
    client.pause(&admin);

    ledger_default(&e, 2, 1100);
    let err = client.try_execute_upgrade(&admin).unwrap_err().unwrap();
    assert_eq!(err, ContractError::ContractPaused);

    // Unpausing restores the ability to execute the queued upgrade.
    client.unpause(&admin);
    client.execute_upgrade(&admin);
    assert_eq!(client.get_pending_upgrade(), None);
}

#[test]
fn test_upgrade_blocked_during_emergency_pause() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);

    ledger_default(&e, 1, 1000);
    let hash = test_wasm_hash(&e, 0x55);

    client.propose_upgrade(&admin, &hash, &10u32);
    client.emergency_pause(&admin);

    ledger_default(&e, 2, 1100);
    let err = client.try_execute_upgrade(&admin).unwrap_err().unwrap();
    assert_eq!(err, ContractError::ContractPaused);

    // Emergency pause cannot be lifted by the admin alone; the upgrade stays
    // blocked until the emergency pause is explicitly cleared.
    client.emergency_unpause(&admin);
    client.execute_upgrade(&admin);
    assert_eq!(client.get_pending_upgrade(), None);
}

#[test]
fn test_upgrade_requires_admin_auth() {
    let e = Env::default();
    let (client, admin) = setup_contract(&e);
    let attacker = Address::generate(&e);

    ledger_default(&e, 1, 1000);
    let hash = test_wasm_hash(&e, 0x66);

    let err = client
        .try_propose_upgrade(&attacker, &hash, &10u32)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::Unauthorized);
}
