//! SDEX Order-Book Mid-Price Adapter (#1006)
//!
//! Accepts depth-weighted mid-price snapshots from a permissioned off-chain
//! relayer, applies a manipulation guard (spread threshold and minimum depth),
//! and stores the result for use as a price source in the aggregation pipeline.
//!
//! # Design
//!
//! The adapter is intentionally thin on-chain. The off-chain node
//! (`services/sdex_adapter.rs`) queries Horizon `GET /order_book`, computes the
//! depth-weighted mid, enforces configurable depth and spread guards, and then
//! calls `submit_sdex_price` to record the sanitised price. All Horizon I/O
//! and heavy numeric work stays off-chain.
//!
//! # Manipulation guard
//!
//! A snapshot is rejected on-chain if:
//! - `spread_bps > cfg_max_spread_bps` — the bid/ask spread is too wide,
//!   indicating thin liquidity or a potential quote-stuffing attack.
//! - `total_depth < cfg_min_depth` — insufficient order-book depth to trust the mid.
//!
//! Both thresholds are configurable by the admin and default to permissive
//! values (1000 bps spread, 0 depth) so the guard is opt-in.

use soroban_sdk::{contracttype, panic_with_error, Address, Env};

use crate::storage::{get_admin, LEDGER_BUMP, LEDGER_THRESHOLD};
use crate::types::{DataKey, ErrorCode};

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// A single SDEX order-book price snapshot submitted by an off-chain relayer.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SdexSnapshot {
    /// Depth-weighted mid-price: `(bid_weighted_avg + ask_weighted_avg) / 2`,
    /// scaled by `10^decimals`.
    pub mid_price: i128,
    /// Best bid price at snapshot time, scaled by `10^decimals`.
    pub best_bid: i128,
    /// Best ask price at snapshot time, scaled by `10^decimals`.
    pub best_ask: i128,
    /// Total bid-side depth included in the weighted average (in base-asset units,
    /// scaled by `10^decimals`).
    pub bid_depth: i128,
    /// Total ask-side depth included in the weighted average (in base-asset units,
    /// scaled by `10^decimals`).
    pub ask_depth: i128,
    /// Bid/ask spread in basis points at snapshot time.
    pub spread_bps: u32,
    /// Unix timestamp (seconds) of the Horizon response.
    pub timestamp: u64,
    /// Ledger sequence number when this snapshot was stored.
    pub ledger: u32,
}

// ---------------------------------------------------------------------------
// Storage helpers
// ---------------------------------------------------------------------------

fn read_max_spread_bps(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::SdexMaxSpreadBps)
        .unwrap_or(1_000u32) // 10 % permissive default
}

fn write_max_spread_bps(env: &Env, bps: u32) {
    env.storage()
        .persistent()
        .set(&DataKey::SdexMaxSpreadBps, &bps);
    env.storage().persistent().extend_ttl(
        &DataKey::SdexMaxSpreadBps,
        LEDGER_THRESHOLD,
        LEDGER_BUMP,
    );
}

fn read_min_depth(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::SdexMinDepth)
        .unwrap_or(0i128) // disabled by default
}

fn write_min_depth(env: &Env, depth: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::SdexMinDepth, &depth);
    env.storage()
        .persistent()
        .extend_ttl(&DataKey::SdexMinDepth, LEDGER_THRESHOLD, LEDGER_BUMP);
}

fn read_snapshot(env: &Env, base: &Address, quote: &Address) -> Option<SdexSnapshot> {
    let key = DataKey::SdexSnapshot(base.clone(), quote.clone());
    let snap: Option<SdexSnapshot> = env.storage().persistent().get(&key);
    if snap.is_some() {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    snap
}

fn write_snapshot(env: &Env, base: &Address, quote: &Address, snap: &SdexSnapshot) {
    let key = DataKey::SdexSnapshot(base.clone(), quote.clone());
    env.storage().persistent().set(&key, snap);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Updates the SDEX adapter manipulation-guard configuration. Admin-only.
///
/// * `max_spread_bps` — reject snapshots whose bid/ask spread exceeds this
///   value in basis points. `0` disables the spread guard.
/// * `min_depth` — reject snapshots whose combined order-book depth (bid + ask)
///   is below this value. `0` disables the depth guard.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`] — caller is not admin.
pub fn set_sdex_config(env: &Env, max_spread_bps: u32, min_depth: i128) {
    let admin = get_admin(env);
    admin.require_auth();
    write_max_spread_bps(env, max_spread_bps);
    write_min_depth(env, min_depth);
}

/// Submits a depth-weighted SDEX mid-price snapshot for the `base`/`quote` pair.
///
/// The caller must be a registered oracle source. The manipulation guard rejects
/// snapshots with excessive spread or insufficient depth.
///
/// # Arguments
///
/// * `source` — registered oracle source submitting the snapshot.
/// * `base` / `quote` — the asset pair (e.g. XLM contract / USDC contract).
/// * `mid_price` — depth-weighted mid scaled by `10^decimals`.
/// * `best_bid` / `best_ask` — best quotes at snapshot time.
/// * `bid_depth` / `ask_depth` — order-book depth used in the weighted average.
/// * `timestamp` — Unix timestamp of the Horizon response.
///
/// # Panics
///
/// * [`ErrorCode::NotAuthorized`] — `source` is not a registered oracle source.
/// * [`ErrorCode::InvalidPrice`] — `mid_price ≤ 0` or `best_bid ≥ best_ask`.
/// * [`ErrorCode::InvalidTimestamp`] — `timestamp` is outside the accepted window.
/// * [`ErrorCode::PriceOutOfBounds`] — spread or depth guard tripped.
#[allow(clippy::too_many_arguments)]
pub fn submit_sdex_price(
    env: &Env,
    source: Address,
    base: Address,
    quote: Address,
    mid_price: i128,
    best_bid: i128,
    best_ask: i128,
    bid_depth: i128,
    ask_depth: i128,
    timestamp: u64,
) {
    source.require_auth();
    crate::storage::check_source(env, &source);

    if mid_price <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }
    if best_bid <= 0 || best_ask <= 0 || best_bid >= best_ask {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    // Compute spread in basis points: (ask - bid) / bid * 10_000.
    let spread_bps = ((best_ask - best_bid) as u128)
        .saturating_mul(10_000u128)
        .checked_div(best_bid as u128)
        .unwrap_or(u32::MAX as u128) as u32;

    // Manipulation guard: spread.
    let max_spread = read_max_spread_bps(env);
    if max_spread > 0 && spread_bps > max_spread {
        panic_with_error!(env, ErrorCode::PriceOutOfBounds);
    }

    // Manipulation guard: depth.
    let total_depth = bid_depth.saturating_add(ask_depth);
    let min_depth = read_min_depth(env);
    if min_depth > 0 && total_depth < min_depth {
        panic_with_error!(env, ErrorCode::PriceOutOfBounds);
    }

    // Timestamp sanity: reject submissions that are too far in the future or past.
    let ledger_time = env.ledger().timestamp();
    let threshold = crate::admin::get_timestamp_threshold(env);
    if timestamp > ledger_time.saturating_add(threshold)
        || timestamp.saturating_add(threshold) < ledger_time
    {
        panic_with_error!(env, ErrorCode::InvalidTimestamp);
    }

    let snap = SdexSnapshot {
        mid_price,
        best_bid,
        best_ask,
        bid_depth,
        ask_depth,
        spread_bps,
        timestamp,
        ledger: env.ledger().sequence(),
    };
    write_snapshot(env, &base, &quote, &snap);
}

/// Returns the latest SDEX snapshot for `base`/`quote`, or `None` if none has
/// been submitted.
pub fn get_sdex_snapshot(env: &Env, base: Address, quote: Address) -> Option<SdexSnapshot> {
    read_snapshot(env, &base, &quote)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    #[test]
    fn submit_and_retrieve_snapshot() {
        let e = Env::default();
        e.mock_all_auths();

        let contract = e.register(crate::PriceOracleContract, ());
        let admin = Address::generate(&e);
        let source = Address::generate(&e);
        let base = Address::generate(&e);
        let quote = Address::generate(&e);

        e.as_contract(&contract, || {
            e.storage().persistent().set(&DataKey::Admin, &admin);
            e.storage()
                .persistent()
                .set(&DataKey::SrcActive(source.clone()), &true);

            // Set a relaxed config: 50 % max spread, no depth floor.
            set_sdex_config(&e, 5_000, 0);

            submit_sdex_price(
                &e,
                source.clone(),
                base.clone(),
                quote.clone(),
                1_050_000i128, // mid
                1_000_000i128, // bid
                1_100_000i128, // ask — spread = 1000 bps
                500_000i128,   // bid depth
                500_000i128,   // ask depth
                e.ledger().timestamp(),
            );

            let snap = get_sdex_snapshot(&e, base.clone(), quote.clone());
            assert!(snap.is_some());
            let snap = snap.unwrap();
            assert_eq!(snap.mid_price, 1_050_000i128);
            // spread = (1_100_000 - 1_000_000) / 1_000_000 * 10_000 = 1000 bps
            assert_eq!(snap.spread_bps, 1_000u32);
        });
    }

    #[test]
    #[should_panic(expected = "Error(Contract")]
    fn manipulation_guard_rejects_wide_spread() {
        let e = Env::default();
        e.mock_all_auths();

        let contract = e.register(crate::PriceOracleContract, ());
        let admin = Address::generate(&e);
        let source = Address::generate(&e);
        let base = Address::generate(&e);
        let quote = Address::generate(&e);

        e.as_contract(&contract, || {
            e.storage().persistent().set(&DataKey::Admin, &admin);
            e.storage()
                .persistent()
                .set(&DataKey::SrcActive(source.clone()), &true);

            // 100 bps max spread; submission has 1000 bps spread → rejected.
            set_sdex_config(&e, 100, 0);

            submit_sdex_price(
                &e,
                source.clone(),
                base.clone(),
                quote.clone(),
                1_050_000i128,
                1_000_000i128,
                1_100_000i128, // spread = 1000 bps, exceeds 100 bps max
                500_000i128,
                500_000i128,
                e.ledger().timestamp(),
            );
        });
    }

    #[test]
    #[should_panic(expected = "Error(Contract")]
    fn rejects_non_positive_mid_price() {
        let e = Env::default();
        e.mock_all_auths();

        let contract = e.register(crate::PriceOracleContract, ());
        let admin = Address::generate(&e);
        let source = Address::generate(&e);
        let base = Address::generate(&e);
        let quote = Address::generate(&e);

        e.as_contract(&contract, || {
            e.storage().persistent().set(&DataKey::Admin, &admin);
            e.storage()
                .persistent()
                .set(&DataKey::SrcActive(source.clone()), &true);

            set_sdex_config(&e, 5_000, 0);

            submit_sdex_price(
                &e,
                source.clone(),
                base.clone(),
                quote.clone(),
                0i128, // invalid mid_price
                1_000_000i128,
                1_010_000i128,
                500_000i128,
                500_000i128,
                e.ledger().timestamp(),
            );
        });
    }

    #[test]
    #[should_panic(expected = "Error(Contract")]
    fn rejects_inverted_quotes() {
        let e = Env::default();
        e.mock_all_auths();

        let contract = e.register(crate::PriceOracleContract, ());
        let admin = Address::generate(&e);
        let source = Address::generate(&e);
        let base = Address::generate(&e);
        let quote = Address::generate(&e);

        e.as_contract(&contract, || {
            e.storage().persistent().set(&DataKey::Admin, &admin);
            e.storage()
                .persistent()
                .set(&DataKey::SrcActive(source.clone()), &true);

            set_sdex_config(&e, 5_000, 0);

            // best_bid > best_ask — inverted book.
            submit_sdex_price(
                &e,
                source.clone(),
                base.clone(),
                quote.clone(),
                1_050_000i128,
                1_100_000i128, // bid > ask
                1_000_000i128,
                500_000i128,
                500_000i128,
                e.ledger().timestamp(),
            );
        });
    }

    #[test]
    fn get_snapshot_returns_none_before_any_submission() {
        let e = Env::default();
        let contract = e.register(crate::PriceOracleContract, ());
        let base = Address::generate(&e);
        let quote = Address::generate(&e);

        e.as_contract(&contract, || {
            let snap = get_sdex_snapshot(&e, base.clone(), quote.clone());
            assert!(snap.is_none());
        });
    }
}
