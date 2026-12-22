#![cfg(test)]

use crate::test_helpers::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, Env, String, Vec};

#[test]
fn test_sdk_v27_contract_initialization() {
    let e = Env::default();
    e.mock_all_auths();
    e.ledger().with_mut(|l| l.sequence_number = 1);
    let (client, _admin) = setup_contract(&e);

    assert_ne!(client.env.ledger().sequence(), 0);
}

#[test]
fn test_sdk_v27_price_submission() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "Source");
    let asset = register_test_asset(&e, &client);

    submit_test_price(&client, &source, &asset, 1000, 100);

    let price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(price.price, 1000);
}

#[test]
fn test_sdk_v27_source_management() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    let source = Address::generate(&e);
    client.add_source(&source, &String::from_str(&e, "TestSource"));

    let sources = client.list_sources();
    assert_eq!(sources.len(), 1);
    assert!(sources.contains(&source));
}

#[test]
fn test_sdk_v27_asset_registration() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    let asset = Address::generate(&e);
    client.register_asset(&asset);

    let assets = client.list_assets();
    assert_eq!(assets.len(), 1);
    assert!(assets.contains(&asset));
}

#[test]
fn test_sdk_v27_min_sources_configuration() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    client.set_min_sources_required(&5u32);
    assert_eq!(client.get_min_sources(), 5u32);
}

#[test]
fn test_sdk_v27_ledger_state_persistence() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    let source = register_test_source(&e, &client, "Source");
    let asset = register_test_asset(&e, &client);

    client.set_min_sources_required(&1u32);
    submit_test_price(&client, &source, &asset, 5000, 200);

    let price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(price.price, 5000);
    assert_eq!(price.timestamp, 200);
    assert!(client.list_sources().contains(&source));
    assert!(client.list_assets().contains(&asset));
}

#[test]
fn test_sdk_v27_multiple_assets_concurrent_prices() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin, sources, assets) = setup_full_oracle(&e, 2, 3);

    for (i, asset) in assets.iter().enumerate() {
        for (j, source) in sources.iter().enumerate() {
            let price = ((i + 1) * (j + 1) * 100) as i128;
            submit_test_price(&client, &source, &asset, price, 300);
        }
    }

    let listed_assets = client.list_assets();
    let listed_sources = client.list_sources();
    for asset in assets.iter() {
        assert!(listed_assets.contains(&asset));
        let price_data = client.get_price(&asset, &0u64).unwrap();
        assert!(price_data.price > 0);
        assert_eq!(price_data.timestamp, 300);
    }
    for source in sources.iter() {
        assert!(listed_sources.contains(&source));
    }
}

#[test]
fn test_sdk_v27_vector_operations() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    let mut sources: Vec<Address> = Vec::new(&e);
    for i in 0..3 {
        let source = Address::generate(&e);
        client.add_source(&source, &String::from_str(&e, &format!("Source{}", i)));
        sources.push_back(source);
    }

    assert_eq!(sources.len(), 3);
    let listed = client.list_sources();
    assert_eq!(listed.len(), 3);
    for source in sources.iter() {
        assert!(listed.contains(&source));
    }
}

#[test]
fn test_sdk_v27_string_operations() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, _admin) = setup_contract(&e);

    let source = Address::generate(&e);
    let name = String::from_str(&e, "TestSource");
    client.add_source(&source, &name);

    let sources = client.list_sources();
    assert_eq!(sources.len(), 1);
    assert!(sources.contains(&source));
}

#[test]
fn test_sdk_v27_timestamp_handling() {
    let e = Env::default();
    e.mock_all_auths();
    ledger_default(&e, 1, 1000000);

    let (client, _admin) = setup_contract(&e);
    client.set_min_sources_required(&1u32);

    let source = register_test_source(&e, &client, "Source");
    let asset = register_test_asset(&e, &client);

    submit_test_price(&client, &source, &asset, 2000, 1000000);

    let price = client.get_price(&asset, &0u64).unwrap();
    assert_eq!(price.timestamp, 1000000);
}
