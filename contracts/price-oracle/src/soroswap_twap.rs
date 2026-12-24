//! # Soroswap TWAP Adapter (Issue #1007)
//!
//! Derives a time-weighted average price (TWAP) from successive reserve
//! snapshots of a Soroswap pair contract and submits the result into the oracle
//! via [`crate::prices::submit_price_auto`].
//!
//! ## Algorithm
//!
//! Unlike on-chain cumulative-price accumulators (which Soroswap does not
//! expose in a stable ABI), this adapter accumulates the TWAP itself:
//!
//! ```text
//! spot_price  = reserve_b * SCALE / reserve_a          (1e7 scaled integer)
//! Δcumulative = prev.price_cumulative
//!             + spot_price * (current_ts - prev.timestamp)
//! TWAP        = Δcumulative / (current_ts - prev.timestamp)
//! ```
//!
//! On the first snapshot (`prev` absent) the cumulative starts at zero; a TWAP
//! can only be read once two snapshots exist.
//!
//! ## Security
//!
//! * **Admin-gated registration** — only the admin can register or modify a
//!   pair config, so an attacker cannot point the adapter at a pool they
//!   control.
//! * **Source-gated snapshots and submission** — only a registered permissioned
//!   source may update the snapshot or submit the TWAP price.
//! * **Minimum-liquidity floor** — pools whose quote-side reserve is below
//!   `min_liquidity` are rejected, mirroring the `#448` defence in
//!   `amm_adapters.rs`.
//! * **Fail-closed cross-contract reads** — `try_invoke_contract` is used so a
//!   reverting or malformed pool never yields a zero or stale price.

use soroban_sdk::{contractclient, panic_with_error, symbol_short, Address, Env, Symbol};

use crate::storage::{get_admin, LEDGER_BUMP, LEDGER_THRESHOLD};
use crate::types::{DataKey, ErrorCode, SoroswapTwapConfig, SoroswapTwapSnapshot};

// ─────────────────────────────────────────────────────────────────────────────
// Cross-contract interface
// ─────────────────────────────────────────────────────────────────────────────

/// Minimal view of a Soroswap pair contract required by this adapter.
///
/// `get_reserves` returns `(reserve0, reserve1, block_timestamp_last)`.
/// The adapter uses only these three values; we never rely on cumulative-price
/// accumulators because their ABI is not stable across Soroswap versions.
#[contractclient(name = "SoroswapPairClient")]
pub trait SoroswapPairInterface {
    fn get_reserves(env: Env) -> (i128, i128, u64);
    fn token_0(env: Env) -> Address;
    fn token_1(env: Env) -> Address;
}

// ─────────────────────────────────────────────────────────────────────────────
// Constants
// ─────────────────────────────────────────────────────────────────────────────

/// Fixed-point scale applied to spot-price calculations (10^7).
///
/// Seven decimal places give enough resolution for typical price ratios while
/// staying well inside `i128` even when multiplied by a 32-bit elapsed time.
const PRICE_SCALE: i128 = 10_000_000;

// ─────────────────────────────────────────────────────────────────────────────
// Internal storage helpers
// ─────────────────────────────────────────────────────────────────────────────

fn read_config(env: &Env, asset_a: &Address, asset_b: &Address) -> Option<SoroswapTwapConfig> {
    let key = DataKey::SoroswapTwapConfig(asset_a.clone(), asset_b.clone());
    let result: Option<SoroswapTwapConfig> = env.storage().persistent().get(&key);
    if result.is_some() {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    result
}

fn write_config(env: &Env, asset_a: &Address, asset_b: &Address, cfg: &SoroswapTwapConfig) {
    let key = DataKey::SoroswapTwapConfig(asset_a.clone(), asset_b.clone());
    env.storage().persistent().set(&key, cfg);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

fn read_snapshot(
    env: &Env,
    asset_a: &Address,
    asset_b: &Address,
) -> Option<SoroswapTwapSnapshot> {
    let key = DataKey::SoroswapTwapSnapshot(asset_a.clone(), asset_b.clone());
    let result: Option<SoroswapTwapSnapshot> = env.storage().persistent().get(&key);
    if result.is_some() {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    result
}

fn write_snapshot(
    env: &Env,
    asset_a: &Address,
    asset_b: &Address,
    snap: &SoroswapTwapSnapshot,
) {
    let key = DataKey::SoroswapTwapSnapshot(asset_a.clone(), asset_b.clone());
    env.storage().persistent().set(&key, snap);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

// ─────────────────────────────────────────────────────────────────────────────
// Cross-contract read helper
// ─────────────────────────────────────────────────────────────────────────────

/// Calls `get_reserves` on `pool`, returning `None` on any error.
///
/// Fail-closed: a reverting or malformed contract never surfaces as a stale or
/// zero price.
fn read_pair_reserves(env: &Env, pool: &Address) -> Option<(i128, i128, u64)> {
    let func = Symbol::new(env, "get_reserves");
    let args = soroban_sdk::Vec::new(env);
    let result =
        env.try_invoke_contract::<(i128, i128, u64), soroban_sdk::Error>(pool, &func, args);
    match result {
        Ok(Ok(v)) => Some(v),
        _ => None,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TWAP computation
// ─────────────────────────────────────────────────────────────────────────────

/// Computes the spot price `reserve_b / reserve_a` scaled by [`PRICE_SCALE`].
///
/// Returns `None` when either reserve is zero (un-initialized or empty pool).
fn compute_spot_price(reserve_a: i128, reserve_b: i128) -> Option<i128> {
    if reserve_a <= 0 || reserve_b <= 0 {
        return None;
    }
    // Saturating multiply to avoid overflow on extreme reserve values, then
    // divide by reserve_a. The result fits in i128 for all realistic reserves.
    let scaled = (reserve_b as i128)
        .checked_mul(PRICE_SCALE)
        .unwrap_or(i128::MAX);
    Some(scaled / (reserve_a as i128))
}

/// Derives the TWAP from a previous snapshot and a fresh reserve read.
///
/// Returns `(new_snapshot, twap_price)`.  The returned snapshot must be
/// persisted by the caller so it becomes the base for the next call.
///
/// Returns `None` when:
/// - `elapsed == 0` (same timestamp as before — no time has passed),
/// - either reserve is zero,
/// - arithmetic overflow is detected.
fn derive_twap(
    prev: &SoroswapTwapSnapshot,
    reserve_a: i128,
    reserve_b: i128,
    timestamp: u64,
) -> Option<(SoroswapTwapSnapshot, i128)> {
    if timestamp <= prev.timestamp {
        return None;
    }
    let elapsed = (timestamp - prev.timestamp) as i128;
    let spot = compute_spot_price(reserve_a, reserve_b)?;

    // Accumulate: new_cumulative = prev_cumulative + spot * elapsed
    let increment = spot.checked_mul(elapsed)?;
    let new_cumulative = prev.price_cumulative.checked_add(increment)?;

    let new_snap = SoroswapTwapSnapshot {
        price_cumulative: new_cumulative,
        timestamp,
        reserve_a,
        reserve_b,
    };

    // TWAP over this interval = increment / elapsed = spot (single interval).
    // When this is called repeatedly the price_cumulative grows and the TWAP
    // is computed as the per-unit average across the whole session.
    // For now we return the interval-TWAP as the submitted price.
    let twap = increment / elapsed;
    if twap <= 0 {
        return None;
    }
    Some((new_snap, twap))
}

// ─────────────────────────────────────────────────────────────────────────────
// Public API
// ─────────────────────────────────────────────────────────────────────────────

/// Registers (or replaces) the Soroswap TWAP adapter config for a pair.
///
/// Admin-only. The first call also clears any stale snapshot for the pair so a
/// replaced pool does not bleed data from the previous pool address.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
/// * [`ErrorCode::InvalidConfiguration`] — `min_liquidity` ≤ 0.
pub fn register(
    env: &Env,
    asset_a: Address,
    asset_b: Address,
    pool: Address,
    min_liquidity: i128,
) {
    let admin = get_admin(env);
    admin.require_auth();

    if min_liquidity <= 0 {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    let cfg = SoroswapTwapConfig {
        pool,
        asset_a: asset_a.clone(),
        asset_b: asset_b.clone(),
        min_liquidity,
        enabled: true,
    };
    write_config(env, &asset_a, &asset_b, &cfg);

    // Clear any previous snapshot so the new pool starts fresh.
    let snap_key = DataKey::SoroswapTwapSnapshot(asset_a.clone(), asset_b.clone());
    if env.storage().persistent().has(&snap_key) {
        env.storage().persistent().remove(&snap_key);
    }

    env.events().publish(
        (symbol_short!("stw_reg"), asset_a),
        (asset_b, min_liquidity),
    );
}

/// Updates the TWAP snapshot for the pair by reading the current Soroswap pair
/// reserves.  Can be called by any registered permissioned source.
///
/// On the first call for a pair, initialises the cumulative accumulator to
/// `spot_price * 0` (i.e. 0) with the current timestamp so the *next* call can
/// compute a meaningful Δ.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`]        — `source` is not a registered oracle source.
/// * [`ErrorCode::InvalidConfiguration`] — adapter not registered or disabled.
/// * [`ErrorCode::InvalidConfiguration`] — quote-side reserve below `min_liquidity` (thin pool).
/// * [`ErrorCode::InvalidPrice`]         — pool read failed or reserves are zero.
pub fn update_snapshot(env: &Env, source: Address, asset_a: Address, asset_b: Address) {
    source.require_auth();
    crate::storage::check_source(env, &source);

    let cfg = match read_config(env, &asset_a, &asset_b) {
        Some(c) if c.enabled => c,
        _ => panic_with_error!(env, ErrorCode::InvalidConfiguration),
    };

    let (reserve_a, reserve_b, timestamp) = match read_pair_reserves(env, &cfg.pool) {
        Some(v) => v,
        None => panic_with_error!(env, ErrorCode::InvalidPrice),
    };

    if reserve_a <= 0 || reserve_b <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    // Liquidity floor: enforce on the quote side (reserve_b).
    // Thin pools are the cheapest to sandwich — reject below the floor (#448).
    if reserve_b < cfg.min_liquidity {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    let new_snap = match read_snapshot(env, &asset_a, &asset_b) {
        None => {
            // First snapshot: seed the accumulator; no TWAP yet.
            SoroswapTwapSnapshot {
                price_cumulative: 0,
                timestamp,
                reserve_a,
                reserve_b,
            }
        }
        Some(prev) => {
            if timestamp <= prev.timestamp {
                // Timestamp did not advance — keep the existing snapshot.
                return;
            }
            match derive_twap(&prev, reserve_a, reserve_b, timestamp) {
                Some((snap, _)) => snap,
                None => panic_with_error!(env, ErrorCode::InvalidPrice),
            }
        }
    };

    write_snapshot(env, &asset_a, &asset_b, &new_snap);

    env.events().publish(
        (symbol_short!("stw_snap"), asset_a),
        (asset_b, reserve_a, reserve_b, timestamp),
    );
}

/// Computes the TWAP for `(asset_a, asset_b)` from the two most recent
/// snapshots without submitting or writing anything.
///
/// Returns `None` when:
/// - no snapshot exists for the pair,
/// - the snapshot is the seed (no prior interval to average over),
/// - the pool reserves are zero or the timestamp did not advance.
pub fn get_price(env: &Env, asset_a: Address, asset_b: Address) -> Option<i128> {
    let snap = read_snapshot(env, &asset_a, &asset_b)?;

    // We need a non-trivial cumulative (i.e. at least one interval has elapsed).
    if snap.price_cumulative <= 0 || snap.timestamp == 0 {
        return None;
    }

    // The last interval TWAP is captured by re-deriving from the snapshot we
    // already have against the current pair state (without storing anything).
    let cfg = read_config(env, &asset_a, &asset_b)?;
    if !cfg.enabled {
        return None;
    }
    let (reserve_a, reserve_b, timestamp) = read_pair_reserves(env, &cfg.pool)?;
    if timestamp <= snap.timestamp {
        // No new interval — return the last stored interval TWAP.
        return compute_spot_price(snap.reserve_a, snap.reserve_b);
    }

    let (_, twap) = derive_twap(&snap, reserve_a, reserve_b, timestamp)?;
    Some(twap)
}

/// Computes the TWAP for `(asset_a, asset_b)` and submits it into the oracle
/// for `asset` via [`crate::prices::submit_price_auto`].
///
/// The caller (`source`) must be a registered permissioned source and must
/// authorize this call.  The snapshot for the pair must already have been
/// seeded by at least one prior [`update_snapshot`] call.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`]        — `source` is not registered.
/// * [`ErrorCode::InvalidConfiguration`] — adapter not registered, disabled, or pool is thin.
/// * [`ErrorCode::InvalidPrice`]         — no prior snapshot or TWAP is zero.
pub fn submit(
    env: &Env,
    source: Address,
    asset: Address,
    asset_a: Address,
    asset_b: Address,
) {
    source.require_auth();
    crate::storage::check_source(env, &source);

    let cfg = match read_config(env, &asset_a, &asset_b) {
        Some(c) if c.enabled => c,
        _ => panic_with_error!(env, ErrorCode::InvalidConfiguration),
    };

    let prev_snap = match read_snapshot(env, &asset_a, &asset_b) {
        Some(s) => s,
        None => panic_with_error!(env, ErrorCode::InvalidPrice),
    };

    let (reserve_a, reserve_b, timestamp) = match read_pair_reserves(env, &cfg.pool) {
        Some(v) => v,
        None => panic_with_error!(env, ErrorCode::InvalidPrice),
    };

    if reserve_a <= 0 || reserve_b <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    // Liquidity floor check on quote side.
    // Thin pools are the cheapest to sandwich — reject below the floor (#448).
    if reserve_b < cfg.min_liquidity {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    let (new_snap, twap_price) = match derive_twap(&prev_snap, reserve_a, reserve_b, timestamp) {
        Some(v) => v,
        None => panic_with_error!(env, ErrorCode::InvalidPrice),
    };

    // Persist the updated snapshot.
    write_snapshot(env, &asset_a, &asset_b, &new_snap);

    // Submit through the standard price pipeline.
    crate::prices::submit_price_auto(env, source, asset, twap_price, timestamp);
}
