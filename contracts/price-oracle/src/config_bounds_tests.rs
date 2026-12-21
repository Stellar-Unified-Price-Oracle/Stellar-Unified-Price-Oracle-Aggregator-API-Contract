#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{
    test_helpers::setup_contract, Error, PriceOracleContractClient, MAX_HISTORY_LENGTH,
    MAX_SOURCES, MAX_DECIMALS,
};

fn setup_config_case<'a>(e: &'a Env) -> (PriceOracleContractClient<'a>, Address) {
    let (client, admin) = setup_contract(e);
    (client, admin)
}

#[test]
fn validates_min_sources_lower_bound() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test minimum valid value (1)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&1u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_min_sources_too_small() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test zero (invalid)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&0u32);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_min_sources_upper_bound() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test reasonable upper bound
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&100u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_min_sources_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test unreasonably large value
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&1_000_000u32);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_max_history_lower_bound() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test minimum valid value (1)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&1u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_max_history_too_small() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test zero (invalid)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&0u32);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_max_history_upper_bound() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test reasonable upper bound (10000)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&10_000u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_max_history_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test unreasonably large value that could exhaust storage
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&u32::MAX);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_decimals_bounds() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test valid range [0, 18]
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&18u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_decimals_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test invalid value > 18
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&19u32);
    }));
    assert!(result.is_err());
}

#[test]
fn accepts_decimals_zero() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test zero decimals (valid)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&0u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn validates_resolution_bounds() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test valid resolution
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_resolution(&3600u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn accepts_resolution_zero() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test zero resolution (valid)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_resolution(&0u32);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_resolution_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test unreasonably large resolution
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_resolution(&u32::MAX);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_timestamp_threshold_bounds() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test valid threshold (5 minutes = 300 seconds)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_timestamp_threshold(&300u64);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_timestamp_threshold_too_small() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test zero (invalid)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_timestamp_threshold(&0u64);
    }));
    assert!(result.is_err());
}

#[test]
fn rejects_timestamp_threshold_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test unreasonably large value
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_timestamp_threshold(&u64::MAX);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_multiple_bounds_together() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Set multiple config values with bounds
    let r1 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&3u32);
    }));
    assert!(r1.is_ok());

    let r2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&1000u32);
    }));
    assert!(r2.is_ok());

    let r3 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&8u32);
    }));
    assert!(r3.is_ok());

    let r4 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_resolution(&60u32);
    }));
    assert!(r4.is_ok());
}

#[test]
fn rejects_heartbeat_interval_too_small() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test heartbeat interval below minimum
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_heartbeat_interval(&0u64);
    }));
    assert!(result.is_err());
}

#[test]
fn validates_heartbeat_interval_upper_bound() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test reasonable heartbeat interval (1 hour = 3600 seconds)
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_heartbeat_interval(&3600u64);
    }));
    assert!(result.is_ok());
}

#[test]
fn rejects_heartbeat_interval_too_large() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test unreasonably large heartbeat
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_heartbeat_interval(&u64::MAX);
    }));
    assert!(result.is_err());
}

#[test]
fn boundary_test_min_sources_at_limit() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test just below max
    let result1 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&99_999u32);
    }));
    assert!(result1.is_ok());

    // Test just above max
    let result2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_min_sources_required(&100_001u32);
    }));
    assert!(result2.is_err());
}

#[test]
fn boundary_test_max_history_at_limit() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test just below max
    let result1 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&999_999u32);
    }));
    assert!(result1.is_ok());

    // Test just above max
    let result2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_max_history(&1_000_001u32);
    }));
    assert!(result2.is_err());
}

#[test]
fn boundary_test_decimals_at_limit() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    // Test at limit (18)
    let result1 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&18u32);
    }));
    assert!(result1.is_ok());

    // Test above limit (19)
    let result2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        client.set_decimals(&19u32);
    }));
    assert!(result2.is_err());
}

#[test]
fn initialize_rejects_decimals_above_max() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    let err = client
        .try_initialize(
            &admin,
            &(MAX_DECIMALS + 1),
            &1u32,
            &1u32,
            &60u64,
            &300u64,
            &3600u64,
        )
        .err()
        .expect("initialize must reject decimals above MAX_DECIMALS");
    assert_eq!(err, Some(Error::InvalidDecimals));
}

#[test]
fn initialize_accepts_decimals_boundaries() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    // 0 decimals is valid
    let res = client.try_initialize(
        &admin,
        &0u32,
        &1u32,
        &1u32,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res.is_ok());

    // MAX_DECIMALS is valid
    let e2 = Env::default();
    e2.mock_all_auths();
    let (client2, admin2) = setup_config_case(&e2);
    let res2 = client2.try_initialize(
        &admin2,
        &MAX_DECIMALS,
        &1u32,
        &1u32,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res2.is_ok());
}

#[test]
fn initialize_rejects_min_sources_zero() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    let err = client
        .try_initialize(
            &admin,
            &8u32,
            &0u32,
            &1u32,
            &60u64,
            &300u64,
            &3600u64,
        )
        .err()
        .expect("initialize must reject min_sources_required = 0");
    assert_eq!(err, Some(Error::InvalidMinSources));
}

#[test]
fn initialize_rejects_min_sources_above_max_sources() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    let err = client
        .try_initialize(
            &admin,
            &8u32,
            &(MAX_SOURCES + 1),
            &1u32,
            &60u64,
            &300u64,
            &3600u64,
        )
        .err()
        .expect("initialize must reject min_sources_required above MAX_SOURCES");
    assert_eq!(err, Some(Error::InvalidMinSources));
}

#[test]
fn initialize_accepts_min_sources_boundaries() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    // 1 is valid
    let res = client.try_initialize(
        &admin,
        &8u32,
        &1u32,
        &1u32,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res.is_ok());

    // MAX_SOURCES is valid
    let e2 = Env::default();
    e2.mock_all_auths();
    let (client2, admin2) = setup_config_case(&e2);
    let res2 = client2.try_initialize(
        &admin2,
        &8u32,
        &MAX_SOURCES,
        &1u32,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res2.is_ok());
}

#[test]
fn initialize_rejects_max_history_zero() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    let err = client
        .try_initialize(
            &admin,
            &8u32,
            &1u32,
            &0u32,
            &60u64,
            &300u64,
            &3600u64,
        )
        .err()
        .expect("initialize must reject max_history_length = 0");
    assert_eq!(err, Some(Error::InvalidMaxHistory));
}

#[test]
fn initialize_rejects_max_history_above_cap() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    let err = client
        .try_initialize(
            &admin,
            &8u32,
            &1u32,
            &(MAX_HISTORY_LENGTH + 1),
            &60u64,
            &300u64,
            &3600u64,
        )
        .err()
        .expect("initialize must reject max_history_length above cap");
    assert_eq!(err, Some(Error::InvalidMaxHistory));
}

#[test]
fn initialize_accepts_max_history_boundaries() {
    let e = Env::default();
    e.mock_all_auths();
    let (client, admin) = setup_config_case(&e);

    // 1 is valid
    let res = client.try_initialize(
        &admin,
        &8u32,
        &1u32,
        &1u32,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res.is_ok());

    // MAX_HISTORY_LENGTH is valid
    let e2 = Env::default();
    e2.mock_all_auths();
    let (client2, admin2) = setup_config_case(&e2);
    let res2 = client2.try_initialize(
        &admin2,
        &8u32,
        &1u32,
        &MAX_HISTORY_LENGTH,
        &60u64,
        &300u64,
        &3600u64,
    );
    assert!(res2.is_ok());
}

#[test]
fn setter_rejects_decimals_above_max_with_typed_error() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    let err = client
        .try_set_decimals(&(MAX_DECIMALS + 1))
        .err()
        .expect("set_decimals must reject decimals above MAX_DECIMALS");
    assert_eq!(err, Some(Error::InvalidDecimals));
}

#[test]
fn setter_rejects_min_sources_zero_with_typed_error() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    let err = client
        .try_set_min_sources_required(&0u32)
        .err()
        .expect("set_min_sources_required must reject 0");
    assert_eq!(err, Some(Error::InvalidMinSources));
}

#[test]
fn setter_rejects_min_sources_above_max_sources_with_typed_error() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    let err = client
        .try_set_min_sources_required(&(MAX_SOURCES + 1))
        .err()
        .expect("set_min_sources_required must reject values above MAX_SOURCES");
    assert_eq!(err, Some(Error::InvalidMinSources));
}

#[test]
fn setter_rejects_max_history_zero_with_typed_error() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    let err = client
        .try_set_max_history(&0u32)
        .err()
        .expect("set_max_history must reject 0");
    assert_eq!(err, Some(Error::InvalidMaxHistory));
}

#[test]
fn setter_rejects_max_history_above_cap_with_typed_error() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    let err = client
        .try_set_max_history(&(MAX_HISTORY_LENGTH + 1))
        .err()
        .expect("set_max_history must reject values above cap");
    assert_eq!(err, Some(Error::InvalidMaxHistory));
}

#[test]
fn setters_accept_boundary_values() {
    let e = Env::default();
    let (client, _admin) = setup_config_case(&e);

    assert!(client.try_set_decimals(&0u32).is_ok());
    assert!(client.try_set_decimals(&MAX_DECIMALS).is_ok());
    assert!(client.try_set_min_sources_required(&1u32).is_ok());
    assert!(client.try_set_min_sources_required(&MAX_SOURCES).is_ok());
    assert!(client.try_set_max_history(&1u32).is_ok());
    assert!(client.try_set_max_history(&MAX_HISTORY_LENGTH).is_ok());
}
