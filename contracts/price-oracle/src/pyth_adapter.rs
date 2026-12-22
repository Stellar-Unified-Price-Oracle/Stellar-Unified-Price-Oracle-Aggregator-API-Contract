//! #1008 — Pyth price feed adapter (off-chain pull, on-chain submit).
//!
//! ## Design
//!
//! Pyth operates on a *pull* model: price attestations are produced off-chain
//! by the Pyth Network and distributed through the Hermes HTTP API. A relayer
//! (the permissioned oracle source registered for this adapter) fetches the
//! latest signed `PriceFeed` from Hermes, validates it off-chain, and calls
//! `pyth_submit_price` to write the price into the oracle.
//!
//! The on-chain contract side:
//! - Maintains a feed ID → oracle asset mapping (`PythFeedMapping`).
//! - Re-validates staleness (`publish_time` vs ledger time) and confidence
//!   ratio (`conf / price ≤ max_confidence_bps / 10_000`) before accepting.
//! - Scales the raw Pyth fixed-point price (which carries a negative exponent)
//!   to the oracle's configured decimal precision.
//! - Delegates to `prices::submit_price_auto` so the submitted price joins the
//!   normal aggregation pipeline under the relayer's source address.
//!
//! ## Confidence attachment
//!
//! Pyth attaches a symmetric ±`conf` uncertainty to every price. The adapter
//! rejects attestations where `conf / price > max_confidence_bps / 10_000`,
//! ensuring only tight-confidence prices enter the oracle. `max_confidence_bps`
//! is per-feed and can be set to `0` to disable the check.
//!
//! ## Security notes
//!
//! - The admin registers feed mappings; a compromised source cannot remap feeds.
//! - Staleness is bounded by `PythAdapterConfig::max_staleness_secs`.
//! - Fail-closed: any arithmetic error or out-of-range value is rejected.

use soroban_sdk::{panic_with_error, Address, BytesN, Env};

use crate::storage::{get_admin, LEDGER_BUMP, LEDGER_THRESHOLD};
use crate::types::{DataKey, ErrorCode, PythAdapterConfig, PythFeedMapping, PythPriceAttestation};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Default maximum attestation age in seconds (60 s).
pub const DEFAULT_MAX_STALENESS_SECS: u64 = 60;

/// Default confidence ceiling in basis points (200 bps = 2 %).
pub const DEFAULT_MAX_CONFIDENCE_BPS: u32 = 200;

/// Scale factor used to convert prices to 1e18 precision before re-scaling.
const SCALE_1E18: i128 = 1_000_000_000_000_000_000;

// ---------------------------------------------------------------------------
// Config helpers
// ---------------------------------------------------------------------------

fn read_adapter_config(env: &Env) -> PythAdapterConfig {
    env.storage()
        .persistent()
        .get(&DataKey::PythAdapterConfig)
        .unwrap_or(PythAdapterConfig {
            max_staleness_secs: DEFAULT_MAX_STALENESS_SECS,
            enabled: true,
        })
}

fn write_adapter_config(env: &Env, cfg: &PythAdapterConfig) {
    env.storage()
        .persistent()
        .set(&DataKey::PythAdapterConfig, cfg);
    env.storage().persistent().extend_ttl(
        &DataKey::PythAdapterConfig,
        LEDGER_THRESHOLD,
        LEDGER_BUMP,
    );
}

fn read_feed_mapping(env: &Env, asset: &Address) -> Option<PythFeedMapping> {
    let key = DataKey::PythFeedMapping(asset.clone());
    let result: Option<PythFeedMapping> = env.storage().persistent().get(&key);
    if result.is_some() {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    result
}

fn write_feed_mapping(env: &Env, asset: &Address, mapping: &PythFeedMapping) {
    let key = DataKey::PythFeedMapping(asset.clone());
    env.storage().persistent().set(&key, mapping);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

// ---------------------------------------------------------------------------
// Admin functions
// ---------------------------------------------------------------------------

/// Sets or replaces the global Pyth adapter configuration. Admin-only.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
/// * [`ErrorCode::InvalidConfiguration`] — `max_staleness_secs` is zero.
pub fn set_pyth_config(env: &Env, max_staleness_secs: u64, enabled: bool) {
    get_admin(env).require_auth();
    if max_staleness_secs == 0 {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    write_adapter_config(
        env,
        &PythAdapterConfig {
            max_staleness_secs,
            enabled,
        },
    );
}

/// Returns the current global Pyth adapter configuration.
pub fn get_pyth_config(env: &Env) -> PythAdapterConfig {
    read_adapter_config(env)
}

/// Registers (or updates) the Pyth feed mapping for `asset`. Admin-only.
///
/// # Arguments
///
/// * `asset`               — The oracle asset address.
/// * `feed_id`             — 32-byte Pyth price feed identifier.
/// * `oracle_decimals`     — Target decimal precision (should equal the contract's decimals).
/// * `max_confidence_bps`  — Confidence ceiling in bps; `0` disables the check.
/// * `enabled`             — Whether the mapping is immediately active.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`] — caller is not admin.
pub fn register_pyth_feed(
    env: &Env,
    asset: Address,
    feed_id: BytesN<32>,
    oracle_decimals: u32,
    max_confidence_bps: u32,
    enabled: bool,
) {
    get_admin(env).require_auth();
    write_feed_mapping(
        env,
        &asset,
        &PythFeedMapping {
            feed_id,
            oracle_decimals,
            max_confidence_bps,
            enabled,
        },
    );
}

/// Returns the Pyth feed mapping for `asset`, or `None` if none is registered.
pub fn get_pyth_feed(env: &Env, asset: Address) -> Option<PythFeedMapping> {
    read_feed_mapping(env, &asset)
}

/// Enables or disables an individual feed mapping. Admin-only.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`] — caller is not admin.
/// * [`ErrorCode::AssetNotRegistered`] — no mapping registered for `asset`.
pub fn set_pyth_feed_status(env: &Env, asset: Address, enabled: bool) {
    get_admin(env).require_auth();
    let mut mapping = match read_feed_mapping(env, &asset) {
        Some(m) => m,
        None => panic_with_error!(env, ErrorCode::AssetNotRegistered),
    };
    mapping.enabled = enabled;
    write_feed_mapping(env, &asset, &mapping);
}

// ---------------------------------------------------------------------------
// Price scaling
// ---------------------------------------------------------------------------

/// Scales a raw Pyth price (with exponent `expo`) to `target_decimals`
/// precision, returning `None` on overflow or zero.
///
/// Pyth uses `price * 10^expo` semantics (expo is typically −8). The oracle
/// uses `price * 10^target_decimals` (typically 18). We convert:
///
/// ```text
/// scaled = raw_price * 10^(target_decimals + expo)
/// ```
///
/// When `target_decimals + expo > 0` we multiply; when it is negative we
/// divide. The function never returns 0.
pub fn scale_pyth_price(raw_price: i128, expo: i32, target_decimals: u32) -> Option<i128> {
    if raw_price <= 0 {
        return None;
    }
    // net_exp = target_decimals + expo
    // expo is typically -8, target_decimals is typically 18, net = 10
    let net_exp: i64 = (target_decimals as i64) + (expo as i64);
    if net_exp >= 0 {
        let shift = net_exp as u32;
        if shift > 38 {
            return None; // Would overflow i128
        }
        // 10^shift
        let factor = pow10(shift)?;
        raw_price.checked_mul(factor)
    } else {
        let shift = (-net_exp) as u32;
        if shift > 38 {
            return Some(0).filter(|_| false); // Underflow to zero
        }
        let divisor = pow10(shift)?;
        if divisor == 0 {
            return None;
        }
        let result = raw_price / divisor;
        if result == 0 {
            None // Underflowed completely
        } else {
            Some(result)
        }
    }
}

/// Integer 10^n for n ≤ 38 (fits i128).
fn pow10(n: u32) -> Option<i128> {
    if n > 38 {
        return None;
    }
    let mut acc: i128 = 1;
    for _ in 0..n {
        acc = acc.checked_mul(10)?;
    }
    Some(acc)
}

// ---------------------------------------------------------------------------
// Confidence validation
// ---------------------------------------------------------------------------

/// Returns `true` when the confidence interval is acceptable for `max_bps`.
///
/// Accepts when: `conf / price ≤ max_bps / 10_000`, or when `max_bps == 0`
/// (check disabled). Rejects when `price ≤ 0`.
pub fn confidence_ok(price: i128, conf: u64, max_confidence_bps: u32) -> bool {
    if max_confidence_bps == 0 {
        return true;
    }
    if price <= 0 {
        return false;
    }
    // conf_bps = conf * 10_000 / price
    // Use u128 to avoid overflow (conf is u64, price is i128)
    let conf_scaled = (conf as u128).saturating_mul(10_000u128);
    let threshold = (price as u128).saturating_mul(max_confidence_bps as u128);
    conf_scaled <= threshold
}

// ---------------------------------------------------------------------------
// Submit
// ---------------------------------------------------------------------------

/// Validates and submits a Pyth price attestation as an oracle source price.
///
/// Called by the permissioned `source` (relayer). The source must have been
/// registered via `add_source` and must authorize this call.
///
/// ## Validation
///
/// 1. Global adapter must be enabled.
/// 2. A feed mapping for `asset` must exist and be enabled.
/// 3. The `feed_id` in the attestation must match the registered mapping.
/// 4. `publish_time` must be within `max_staleness_secs` of ledger time.
/// 5. Confidence ratio (`conf / price`) must not exceed `max_confidence_bps`.
/// 6. Scaled price must be positive.
///
/// On success, calls `prices::submit_price_auto` to enter the aggregation
/// pipeline under `source`'s address.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`]        — `source` is not a registered oracle source.
/// * [`ErrorCode::InvalidConfiguration`] — adapter is disabled or no feed mapping.
/// * [`ErrorCode::InvalidTimestamp`]     — attestation is stale or future-dated.
/// * [`ErrorCode::InvalidPrice`]         — price ≤ 0 or confidence too wide.
/// * [`ErrorCode::FeedIdMismatch`]       — `feed_id` does not match the registered mapping.
pub fn submit_pyth_price(
    env: &Env,
    source: Address,
    asset: Address,
    attestation: PythPriceAttestation,
) {
    source.require_auth();
    crate::storage::check_source(env, &source);

    let adapter_cfg = read_adapter_config(env);
    if !adapter_cfg.enabled {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    let mapping = match read_feed_mapping(env, &asset) {
        Some(m) if m.enabled => m,
        _ => panic_with_error!(env, ErrorCode::InvalidConfiguration),
    };

    // Feed ID must match the registered mapping.
    if attestation.feed_id != mapping.feed_id {
        panic_with_error!(env, ErrorCode::FeedIdMismatch);
    }

    // Staleness check: publish_time must be within max_staleness_secs of now.
    let ledger_time = env.ledger().timestamp();
    let age = if ledger_time >= attestation.publish_time {
        ledger_time - attestation.publish_time
    } else {
        // future-dated attestation
        panic_with_error!(env, ErrorCode::InvalidTimestamp)
    };
    if age > adapter_cfg.max_staleness_secs {
        panic_with_error!(env, ErrorCode::InvalidTimestamp);
    }

    // Confidence check.
    if !confidence_ok(
        attestation.price,
        attestation.conf,
        mapping.max_confidence_bps,
    ) {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    // Scale price to oracle decimals.
    let scaled_price =
        match scale_pyth_price(attestation.price, attestation.expo, mapping.oracle_decimals) {
            Some(p) if p > 0 => p,
            _ => panic_with_error!(env, ErrorCode::InvalidPrice),
        };

    // Submit through the normal aggregation pipeline.
    crate::prices::submit_price_auto(env, source, asset, scaled_price, attestation.publish_time);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_pyth_price_typical() {
        // Pyth BTC/USD: price = 6_000_000_000_000 (expo = -8), target = 18
        // net_exp = 18 + (-8) = 10
        // scaled = 6_000_000_000_000 * 10^10 = 60_000_000_000_000_000_000_000
        // ... this overflows i128 (max ~1.7e38), so let's use a smaller example.
        // price = 60_000_00000000 (= $60,000 at expo -8), target = 7
        // net_exp = 7 - 8 = -1; scaled = 6_000_000_000_000 / 10 = 600_000_000_000
        let result = scale_pyth_price(6_000_000_000_000, -8, 7);
        assert_eq!(result, Some(600_000_000_000));
    }

    #[test]
    fn scale_pyth_price_exact() {
        // price = 100, expo = -2, target = 2: net = 0, scaled = 100
        let result = scale_pyth_price(100, -2, 2);
        assert_eq!(result, Some(100));
    }

    #[test]
    fn scale_pyth_price_negative_result_none() {
        // price = 1, expo = -18, target = 7: net = -11, scaled = 1 / 10^11 = 0 → None
        let result = scale_pyth_price(1, -18, 7);
        assert!(result.is_none());
    }

    #[test]
    fn confidence_ok_within_limit() {
        // price = 100_000, conf = 1_000, max_bps = 200 (2%)
        // conf_bps = 1000 * 10000 / 100000 = 100 ≤ 200
        assert!(confidence_ok(100_000, 1_000, 200));
    }

    #[test]
    fn confidence_too_wide() {
        // price = 100_000, conf = 3_000 (3%), max_bps = 200 (2%)
        assert!(!confidence_ok(100_000, 3_000, 200));
    }

    #[test]
    fn confidence_disabled_always_ok() {
        // max_bps = 0 means disabled
        assert!(confidence_ok(100, 99_999, 0));
    }
}
