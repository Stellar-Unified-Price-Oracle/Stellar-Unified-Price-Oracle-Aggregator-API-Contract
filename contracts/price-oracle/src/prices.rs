//! Price submission, aggregation, read and TWAP entry points.
//!
//! Issue #1000 — this module is being split into focused submodules
//! (`prices/submission.rs`, `prices/aggregation.rs`, `prices/read.rs`,
//! `prices/twap.rs`). The split is behaviour-preserving: every item keeps its
//! current name and signature and is re-exported from here, so existing
//! `crate::prices::*` call sites are unaffected while the move lands.
//!
//! See `docs/issues/1000-split-prices-module.md` for the remaining steps.

use soroban_sdk::{panic_with_error, Address, Bytes, BytesN, Env, String, Vec};

use crate::admin::{
    get_aggregation_cooldown, get_aggregation_method, get_asset_resolution, get_decimals,
    get_max_aggregation_sources, get_max_events_per_call, get_max_history_length,
    get_max_history_per_asset, get_min_sources_required, get_min_submission_interval,
    get_timestamp_threshold, DEFAULT_RESOLUTION,
};
use crate::assets::{
    get_price_bounds, is_asset_paused, is_circuit_breaker_tripped, trip_circuit_breaker,
};
use crate::degradation;
use crate::events::{
    AggregationTriggeredEvent, EventLimitWarningEvent, HistoryPerAssetPrunedEvent,
    HistoryPrunedEvent, PriceAggregatedEvent, PriceOverrideExpiredEvent, PriceOverrideRemovedEvent,
    PriceOverrideSetEvent, PriceStaleEvent, PriceSubmittedEvent, RateLimitExceededEvent,
    SourceNonCompliantEvent, SourcesInsufficientEvent,
};
use crate::history::{remove_history_shard_entry, should_skip_on_write, write_history_shard};
use crate::pause::check_not_paused;
use crate::storage::{
    check_registered_asset, check_source, check_source_asset, compute_confidence_bps, compute_mean,
    compute_median, compute_trimmed_mean, compute_vwap, get_admin, is_subscribed,
    read_oracle_sources, sort_prices, LEDGER_BUMP, LEDGER_THRESHOLD,
};
use crate::types::{
    AggregatePrice, AnomalyRule, Asset, BftAggregationMethod, CompactionMetadata, DataKey,
    ErrorCode, OracleSources, PriceData, PriceEntry, PriceHistoryEntry, PriceOverrideEntry,
    TwapMethod, TwapResult,
};
// Issue #290 — record submission against schedule (liveness check)
use crate::scheduling;

/// Shared timestamp sanity validator for every submission path.
///
/// # Resolution alignment (#1046)
///
/// Unaligned timestamps are **normalised, not rejected**: `timestamp` is
/// rounded *down* to the oracle resolution grid
/// (`timestamp - timestamp % resolution`). This is a no-op when the resolution
/// is `0` or `1`. Every submission path routes its timestamp through this
/// helper, so stored `PriceEntry` and history timestamps always land on a
/// resolution boundary and `price(asset, t)` resolves at every boundary.
///
/// After normalisation, timestamps that are too far in the future (beyond the
/// configured timestamp threshold) or too far in the past (older than the
/// threshold relative to ledger time) are rejected.
///
/// Returns the normalised timestamp; panics with [`ErrorCode::InvalidTimestamp`]
/// when the value is outside the accepted window.
pub fn validate_submission_timestamp(env: &Env, timestamp: u64) -> u64 {
    let resolution = crate::admin::get_resolution(env) as u64;
    let normalised = if resolution > 1 {
        timestamp - (timestamp % resolution)
    } else {
        timestamp
    };

    let ledger_time = env.ledger().timestamp();
    let threshold = get_timestamp_threshold(env);
    if normalised > ledger_time.saturating_add(threshold)
        || normalised.saturating_add(threshold) < ledger_time
    {
        panic_with_error!(env, ErrorCode::InvalidTimestamp);
    }
    normalised
}

fn build_candidate_aggregate(
    env: &Env,
    asset: &Address,
    source: &Address,
    price: i128,
    timestamp: u64,
    decimals: u32,
) -> Option<AggregatePrice> {
    let min_required = crate::policy::effective_policy(env, asset).min_sources;
    let oracle_sources: OracleSources = read_oracle_sources(env);
    let total_sources = oracle_sources.sources.len();

    let max_agg = get_max_aggregation_sources(env);
    let selected_sources: Vec<Address> = if max_agg > 0 && total_sources > max_agg {
        let hash_bytes = env.ledger().sequence().to_le_bytes();
        let seed = u32::from_le_bytes(hash_bytes);
        let mut selected: Vec<Address> = Vec::new(env);
        let mut kept: u32 = 0;
        for i in 0..total_sources {
            let remaining = total_sources - i;
            let needed = max_agg - kept;
            let h = seed
                .wrapping_mul(1664525u32)
                .wrapping_add(i)
                .wrapping_add(1013904223u32);
            if needed >= remaining || (h % remaining) < needed {
                selected.push_back(oracle_sources.sources.get_unchecked(i));
                kept += 1;
                if kept >= max_agg {
                    break;
                }
            }
        }
        selected
    } else {
        oracle_sources.sources.clone()
    };

    let mut valid_prices: Vec<i128> = Vec::new(env);
    let mut valid_volumes: Vec<i128> = Vec::new(env);
    let mut latest_timestamp: u64 = 0;
    let mut contributing_sources: u32 = 0;

    let selected_count = selected_sources.len();
    for i in 0..selected_count {
        let src = selected_sources.get_unchecked(i);
        if src == *source {
            if timestamp > latest_timestamp {
                latest_timestamp = timestamp;
            }
            valid_prices.push_back(price);
            valid_volumes.push_back(0);
            contributing_sources += 1;
            continue;
        }

        let sub_key = DataKey::Submission(asset.clone(), src.clone());
        if let Some(entry_data) = env.storage().persistent().get::<_, PriceEntry>(&sub_key) {
            if entry_data.timestamp > latest_timestamp {
                latest_timestamp = entry_data.timestamp;
            }
            valid_prices.push_back(entry_data.price);
            valid_volumes.push_back(entry_data.volume.unwrap_or(0));
            contributing_sources += 1;
        }
    }

    if contributing_sources >= min_required && !valid_prices.is_empty() {
        let aggregated_price = aggregate_prices(env, asset, &valid_prices, &valid_volumes);
        Some(AggregatePrice {
            price: aggregated_price,
            timestamp: latest_timestamp,
            num_sources: contributing_sources,
            decimals,
            is_override: false,
            version: 0,
        })
    } else {
        None
    }
}

/// Issue #817 — invariant guard: no aggregation path may publish an aggregate
/// backed by fewer than `min_sources_required` distinct, active, fresh sources.
///
/// Every write of [`DataKey::Aggregate`] (submission aggregation, admin
/// override, correction, recompute) must pass through this check. The
/// `num_sources` carried by the aggregate is the number of distinct sources
/// that contributed to it; `min_required` is the effective quorum for the
/// asset (per-asset policy, falling back to the global setting).
///
/// # Panics
///
/// Panics with [`ErrorCode::InsufficientSources`] when `num_sources` is below
/// the required quorum.
pub fn assert_aggregate_quorum(env: &Env, asset: &Address, num_sources: u32) {
    let min_required = crate::policy::effective_policy(env, asset).min_sources;
    if num_sources < min_required {
        panic_with_error!(env, ErrorCode::InsufficientSources);
    }
}

fn read_bft_fault_tolerance(env: &Env) -> u32 {
    if !crate::feature_flags::on(env, crate::feature_flags::BFT) {
        return 0;
    }
    env.storage()
        .persistent()
        .get(&DataKey::CfgBftFaultTolerance)
        .unwrap_or(0)
}

fn read_bft_aggregation_method(env: &Env) -> u32 {
    if !crate::feature_flags::on(env, crate::feature_flags::BFT) {
        return BftAggregationMethod::Median as u32;
    }
    env.storage()
        .persistent()
        .get(&DataKey::CfgBftAggregationMethod)
        .unwrap_or(BftAggregationMethod::Median as u32)
}

fn enforce_commit_reveal_for_bft(env: &Env) {
    if read_bft_fault_tolerance(env) > 0 {
        panic_with_error!(env, ErrorCode::CommitRevealRequired);
    }
    if read_commit_reveal_enabled(env) {
        panic_with_error!(env, ErrorCode::CommitRevealRequired);
    }
}

fn read_commit_reveal_enabled(env: &Env) -> bool {
    if !crate::feature_flags::on(env, crate::feature_flags::COMMIT_REVEAL) {
        return false;
    }
    env.storage()
        .persistent()
        .get(&DataKey::CommitRevealEnabled)
        .unwrap_or(false)
}

fn read_commit_reveal_slash_amount(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::CommitRevealSlashAmount)
        .unwrap_or(0)
}

fn aggregate_prices(env: &Env, asset: &Address, prices: &Vec<i128>, volumes: &Vec<i128>) -> i128 {
    let bft_fault_tolerance = read_bft_fault_tolerance(env);
    if bft_fault_tolerance > 0 {
        let method = read_bft_aggregation_method(env);
        return aggregate_bft_prices(env, prices, bft_fault_tolerance, method);
    }

    let method = crate::policy::effective_policy(env, asset).method;
    match method {
        0 => compute_median(prices),
        1 => compute_mean(prices),
        2 => compute_trimmed_mean(prices, 10),
        3 => compute_vwap(prices, volumes),
        4 => {
            let mut weights = Vec::new(env);
            for _ in 0..prices.len() {
                weights.push_back(1i128);
            }
            compute_weighted_median(prices, &weights)
        }
        _ => compute_median(prices),
    }
}

fn aggregate_bft_prices(env: &Env, prices: &Vec<i128>, fault_tolerance: u32, method: u32) -> i128 {
    let n = prices.len();
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return prices.get_unchecked(0);
    }

    let mut sorted: Vec<i128> = prices.clone();
    sort_prices(&mut sorted);

    let mut accepted: Vec<i128> = Vec::new(env);
    if n >= 4 {
        let q1_index = n / 4;
        let q3_index = (n * 3 / 4).saturating_sub(1);
        let q1 = sorted.get_unchecked(q1_index);
        let q3 = sorted.get_unchecked(q3_index);
        let iqr = q3.saturating_sub(q1);
        let margin = iqr.saturating_mul(3) / 2;
        let lower_bound = q1.saturating_sub(margin);
        let upper_bound = q3.saturating_add(margin);

        for i in 0..n {
            let value = sorted.get_unchecked(i);
            if value >= lower_bound && value <= upper_bound {
                accepted.push_back(value);
            }
        }
    }

    let mut consensus = if accepted.is_empty() {
        sorted.clone()
    } else {
        accepted
    };
    let consensus_len = consensus.len();
    let trim_count = fault_tolerance.min(consensus_len / 2);
    if trim_count > 0 && consensus_len > trim_count.saturating_mul(2) {
        let start = trim_count;
        let end = consensus_len.saturating_sub(trim_count);
        let mut trimmed: Vec<i128> = Vec::new(env);
        for i in start..end {
            trimmed.push_back(consensus.get_unchecked(i));
        }
        if !trimmed.is_empty() {
            consensus = trimmed;
        }
    }

    match method {
        0 => compute_median(&consensus),
        1 => compute_mean(&consensus),
        2 => compute_trimmed_mean(&consensus, 10),
        _ => compute_median(&consensus),
    }
}

pub fn set_bft_parameters(env: &Env, fault_tolerance: u32, method: u32) {
    let admin = get_admin(env);
    admin.require_auth();
    if method > BftAggregationMethod::TrimmedMean as u32 {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    crate::feature_flags::mark(env, crate::feature_flags::BFT);
    env.storage()
        .persistent()
        .set(&DataKey::CfgBftFaultTolerance, &fault_tolerance);
    env.storage()
        .persistent()
        .set(&DataKey::CfgBftAggregationMethod, &method);
}

pub fn get_bft_fault_tolerance(env: &Env) -> u32 {
    read_bft_fault_tolerance(env)
}

pub fn get_bft_aggregation_method(env: &Env) -> u32 {
    read_bft_aggregation_method(env)
}

fn validate_price_submission(
    env: &Env,
    asset: &Address,
    source: &Address,
    price: i128,
    timestamp: u64,
    decimals: u32,
) {
    let bounds = get_price_bounds(env, asset.clone());
    if price < bounds.min_price || price > bounds.max_price {
        panic_with_error!(env, ErrorCode::PriceOutOfBounds);
    }

    if is_asset_paused(env, asset) || is_circuit_breaker_tripped(env, asset) {
        // Not an anomaly: a paused asset or a tripped breaker is an operational
        // state rather than a rule violation, so it is not one of #496's rules.
        panic_with_error!(env, ErrorCode::AssetPaused);
    }

    if bounds.max_change_bps_per_ledger > 0 {
        let prev_aggregate: AggregatePrice = env
            .storage()
            .persistent()
            .get(&DataKey::Aggregate(asset.clone()))
            .unwrap_or(AggregatePrice {
                price: 0,
                timestamp: 0,
                num_sources: 0,
                decimals,
                is_override: false,
                version: 0,
            });

        if prev_aggregate.price > 0 {
            if let Some(candidate) =
                build_candidate_aggregate(env, asset, source, price, timestamp, decimals)
            {
                let diff = if candidate.price > prev_aggregate.price {
                    candidate.price - prev_aggregate.price
                } else {
                    prev_aggregate.price - candidate.price
                };
                let change_bps = diff.saturating_mul(10_000i128) / prev_aggregate.price;
                if change_bps > bounds.max_change_bps_per_ledger as i128 {
                    trip_circuit_breaker(
                        env,
                        asset.clone(),
                        prev_aggregate.price,
                        candidate.price,
                        change_bps,
                        bounds.max_change_bps_per_ledger,
                    );
                    panic_with_error!(env, ErrorCode::CircuitBreakerTripped);
                }
            }
        }
    }
}

/// Submits prices for multiple assets in a single atomic transaction.
///
/// Authorization is checked once for `source`. Each `(asset, price, timestamp)` tuple
/// is validated individually; if any entry is invalid the entire call panics (atomicity).
/// Aggregation is triggered for each asset after all submissions are stored.
///
/// # Arguments
///
/// * `env` - The Soroban execution environment.
/// * `source` - Address of the submitting oracle source. Must authorize this call.
/// * `asset_prices` - Ordered list of `(asset, price, timestamp)` tuples.
///
/// # Errors
///
/// Same error conditions as `submit_price`, applied per entry.
pub fn submit_prices(env: &Env, source: Address, asset_prices: Vec<(Address, i128, u64)>) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);
    enforce_commit_reveal_for_bft(env);

    if crate::sources::is_source_suspended(env, source.clone()) {
        panic_with_error!(env, ErrorCode::SourceSuspended);
    }

    let decimals = get_decimals(env);
    let ledger_time = env.ledger().timestamp();
    let threshold = get_timestamp_threshold(env);
    let current_ledger = env.ledger().sequence();

    // Validate all entries first for atomicity — any invalid entry aborts the whole call.
    for i in 0..asset_prices.len() {
        let (ref asset, price, timestamp) = asset_prices.get_unchecked(i);
        check_registered_asset(env, asset);
        crate::freeze::check_not_frozen(env, asset);
        check_source_asset(env, &source, asset);

        if price <= 0 {
            crate::sources::record_invalid_submission(env, source.clone());
            panic_with_error!(env, ErrorCode::InvalidPrice);
        }

        validate_price_submission(env, asset, &source, price, timestamp, decimals);

        // #1046: normalise to the resolution grid and enforce the timestamp window.
        if validate_submission_timestamp(env, timestamp) > ledger_time.saturating_add(threshold) {
            crate::sources::record_invalid_submission(env, source.clone());
            panic_with_error!(env, ErrorCode::InvalidTimestamp);
        }
    }

    // All valid — store submissions and trigger aggregation.
    for i in 0..asset_prices.len() {
        let (asset, price, raw_timestamp) = asset_prices.get_unchecked(i);
        // #1046: store the resolution-aligned timestamp so `price(asset, t)`
        // resolves at every resolution boundary.
        let timestamp = validate_submission_timestamp(env, raw_timestamp);

        if check_deviation_circuit_breaker(env, &source, &asset, price) {
            return;
        }

        let entry = PriceEntry {
            price,
            timestamp,
            source: source.clone(),
            decimals,
            last_updated: current_ledger,
            ledger_timestamp: ledger_time,
            volume: None,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Submission(asset.clone(), source.clone()), &entry);

        record_successful_submission(env, source.clone());

        // #70: track last submission ledger for compliance
        env.storage().persistent().set(
            &DataKey::LastSubmissionLedger(source.clone(), asset.clone()),
            &current_ledger,
        );
        // #1014: source liveness — cheap read for operators/consumers.
        env.storage().persistent().set(
            &DataKey::SrcLastSeen(source.clone(), asset.clone()),
            &current_ledger,
        );
        // If source was non-compliant, clear the flag on new submission
        let nc_key = DataKey::SourceNonCompliant(source.clone(), asset.clone());
        if env.storage().persistent().has(&nc_key) {
            env.storage().persistent().remove(&nc_key);
        }

        PriceSubmittedEvent {
            asset: asset.clone(),
            source: source.clone(),
            price,
            timestamp,
        }
        .publish(env);
    }

    // Trigger aggregation for each submitted asset.
    for i in 0..asset_prices.len() {
        let (asset, _, _) = asset_prices.get_unchecked(i);
        if !maybe_aggregate_after_submission(env, &asset, current_ledger) {
            continue;
        }
        aggregate_asset(env, &asset, current_ledger, decimals);
    }
}

fn count_contributing_sources(env: &Env, asset: &Address, current_ledger: u32) -> u32 {
    let min_interval = {
        let key = DataKey::AssetMinSubmissionInterval(asset.clone());
        if crate::feature_flags::on(env, crate::feature_flags::ASSET_MIN_SUBMISSION_INTERVAL)
            && env.storage().persistent().has(&key)
        {
            env.storage()
                .persistent()
                .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
            env.storage().persistent().get(&key).unwrap_or(0)
        } else {
            get_min_submission_interval(env)
        }
    };

    let oracle_sources: OracleSources = read_oracle_sources(env);
    let total_sources = oracle_sources.sources.len();
    let max_agg = get_max_aggregation_sources(env);
    let selected_sources: Vec<Address> = if max_agg > 0 && total_sources > max_agg {
        let hash_bytes = env.ledger().sequence().to_le_bytes();
        let seed = u32::from_le_bytes(hash_bytes);
        let mut selected: Vec<Address> = Vec::new(env);
        let mut kept: u32 = 0;
        for i in 0..total_sources {
            let remaining = total_sources - i;
            let needed = max_agg - kept;
            let h = seed
                .wrapping_mul(1664525u32)
                .wrapping_add(i)
                .wrapping_add(1013904223u32);
            if needed >= remaining || (h % remaining) < needed {
                selected.push_back(oracle_sources.sources.get_unchecked(i));
                kept += 1;
                if kept >= max_agg {
                    break;
                }
            }
        }
        selected
    } else {
        oracle_sources.sources.clone()
    };

    let mut contributing_sources: u32 = 0;
    let selected_count = selected_sources.len();
    for i in 0..selected_count {
        let src = selected_sources.get_unchecked(i);

        if min_interval > 0 {
            let last_sub_key = DataKey::LastSubmissionLedger(src.clone(), asset.clone());
            let last_sub: Option<u32> = env.storage().persistent().get(&last_sub_key);
            if let Some(last) = last_sub {
                if current_ledger.saturating_sub(last) > min_interval {
                    continue;
                }
            } else {
                continue;
            }
        }

        if crate::correlation::is_correlation_flagged(env, &src, asset) {
            continue;
        }

        let sub_key = DataKey::Submission(asset.clone(), src.clone());
        if env.storage().persistent().has(&sub_key) {
            contributing_sources += 1;
        }
    }

    contributing_sources
}

fn maybe_aggregate_after_submission(env: &Env, asset: &Address, current_ledger: u32) -> bool {
    let min_required = crate::policy::effective_policy(env, asset).min_sources;
    let contributing_sources = count_contributing_sources(env, asset, current_ledger);
    if contributing_sources >= min_required {
        return true;
    }

    // #496: falling below quorum is the flag, and both counts are already in
    // hand, so the explanation is free on this path.
    crate::explanation::record_aggregate(
        env,
        AnomalyRule::InsufficientSources,
        asset,
        contributing_sources as i128,
        min_required as i128,
        min_required as i128,
    );

    SourcesInsufficientEvent {
        asset: asset.clone(),
        current_source_count: contributing_sources,
        min_sources_required: min_required,
    }
    .publish(env);
    false
}

/// Re-derives the aggregate for `asset` from the current source set without
/// any of the submission-side preconditions, and returns `(price, num_sources)`.
///
/// This is the primitive behind #483: source removal calls it after mutating
/// the registry so a removed source's last value cannot linger in the
/// published median. `price` is `0` when the surviving sources no longer meet
/// quorum — the previously published aggregate is then left untouched and
/// the caller is expected to treat the asset as quorum-deficient rather than
/// as priced at zero.
pub fn recompute_asset(env: &Env, asset: &Address) -> (i128, u32) {
    let current_ledger = env.ledger().sequence();
    let decimals = get_decimals(env);
    aggregate_asset_mode(env, asset, current_ledger, decimals, true);
    match env
        .storage()
        .persistent()
        .get::<DataKey, AggregatePrice>(&DataKey::Aggregate(asset.clone()))
    {
        Some(a) => (a.price, a.num_sources),
        None => (0, 0),
    }
}

/// Internal helper: re-aggregate all sources for a single asset and write history.
fn aggregate_asset(env: &Env, asset: &Address, current_ledger: u32, decimals: u32) {
    aggregate_asset_mode(env, asset, current_ledger, decimals, false);
}

/// `recompute` is set when no new submission arrived (a source-set change
/// re-derives the aggregate). Per-source round metrics (latency samples and
/// contribution scores) are skipped then: the submissions were already scored
/// when first counted, and re-scoring them would double-count them, as well
/// as rewrite two ledger entries per source per asset.
fn aggregate_asset_mode(
    env: &Env,
    asset: &Address,
    current_ledger: u32,
    decimals: u32,
    recompute: bool,
) {
    let max_events = get_max_events_per_call(env);
    let mut event_count: u32 = 0;

    let mut policy = crate::policy::effective_policy(env, asset);

    // #487: the asset's risk tier supplies aggregation parameters wherever no
    // explicit per-asset override already set them.
    crate::risk_tier::apply_to_policy(env, asset, &mut policy);

    // #487: once the admin has made tiers mandatory, an asset with no valid
    // tier fails closed — it publishes nothing rather than silently running on
    // global defaults.
    if crate::risk_tier::enforcement_flag(env) && !crate::risk_tier::require_tier(env, asset) {
        SourcesInsufficientEvent {
            asset: asset.clone(),
            current_source_count: 0,
            min_sources_required: policy.min_sources,
        }
        .publish(env);
        return;
    }

    let min_required = policy.min_sources;
    let oracle_sources: OracleSources = read_oracle_sources(env);
    let total_sources = oracle_sources.sources.len();

    // Issue #93: if MaxAggregationSources > 0 and we have more sources than the cap,
    // randomly select a subset using the current ledger hash for determinism.
    let max_agg = get_max_aggregation_sources(env);
    let selected_sources: Vec<Address> = if max_agg > 0 && total_sources > max_agg {
        // Use ledger hash bytes as deterministic entropy for selection.
        // Construct a 32-byte ledger hash using the chainable SHA256 of the
        // current ledger sequence (stable across nodes) to avoid predictability.
        let seq_bytes = soroban_sdk::Bytes::from_slice(env, &env.ledger().sequence().to_le_bytes());
        let hash: soroban_sdk::BytesN<32> = env.crypto().sha256(&seq_bytes).into();
        // Derive a 32-bit seed from the first 4 bytes of the hash.
        let mut seed_arr: [u8; 4] = [0u8; 4];
        seed_arr.copy_from_slice(&hash.to_array()[0..4]);
        let seed = u32::from_le_bytes(seed_arr);

        let mut selected: Vec<Address> = Vec::new(env);
        let mut kept: u32 = 0;

        // Deterministic reservoir sampling driven by the seeded LCG.
        for i in 0..total_sources {
            let remaining: u32 = total_sources - i;
            let needed: u32 = max_agg - kept;
            // LCG step to mix seed and index.
            let h = seed
                .wrapping_mul(1664525u32)
                .wrapping_add(i.wrapping_add(1013904223u32));
            if needed >= remaining || (h % remaining) < needed {
                selected.push_back(oracle_sources.sources.get_unchecked(i));
                kept += 1;
                if kept >= max_agg {
                    break;
                }
            }
        }
        selected
    } else {
        oracle_sources.sources.clone()
    };

    let mut valid_prices: Vec<i128> = Vec::new(env);
    let mut valid_volumes: Vec<i128> = Vec::new(env);
    let mut valid_weights: Vec<u32> = Vec::new(env);
    // #491/#493: kept parallel to `valid_prices` so the robust pre-filter
    // and the provenance record can name the source and submission ledger
    // behind each surviving price.
    let mut valid_sources: Vec<soroban_sdk::Address> = Vec::new(env);
    let mut valid_sub_ledgers: Vec<u32> = Vec::new(env);
    let curve = crate::freshness_weight::get_curve(env, asset);
    let mut latest_timestamp: u64 = 0;
    let mut contributing_sources: u32 = 0;
    // #489: submissions present but outside the freshness window. Excluded
    // from quorum, and reported so a consumer can see *why* an asset is thin.
    let mut stale_sources: u32 = 0;

    let min_interval = {
        let key = DataKey::AssetMinSubmissionInterval(asset.clone());
        if crate::feature_flags::on(env, crate::feature_flags::ASSET_MIN_SUBMISSION_INTERVAL)
            && env.storage().persistent().has(&key)
        {
            env.storage()
                .persistent()
                .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
            env.storage().persistent().get(&key).unwrap_or(0)
        } else {
            get_min_submission_interval(env)
        }
    };
    let current_ledger_for_agg = env.ledger().sequence();
    let selected_count = selected_sources.len();
    // #483/#484/#485: one guard read decides whether any of the optional
    // per-source / per-asset paths need to run at all.
    let guards = crate::price_bounds::guards(env);
    let filter_excluded = guards.any_source_excluded;
    // #398: per-asset DQ screening context (None when not configured).
    let dq_round = crate::dq_pipeline::begin(env, asset);
    // #402: probation sources share a hard cap of counted values per round.
    let probation_guard = crate::source_lifecycle::any_probation(env);
    let mut probation_counted: u32 = 0;
    // #401: admitted (source, value) pairs, indexed only when enabled.
    let comparison = crate::source_comparison::is_enabled(env, asset);
    let mut admitted_sources: Vec<Address> = Vec::new(env);
    let mut admitted_prices: Vec<i128> = Vec::new(env);
    // #489: the freshness window depends only on the asset, so resolve it
    // once rather than once per source.
    let (fresh_window, _) = crate::freshness_quorum::window_for(env, asset);
    // #298: (source, price, submission ledger) of every submission read
    // below, reused by contribution scoring instead of reading it again.
    let mut scored: Vec<(Address, i128, u32)> = Vec::new(env);

    for i in 0..selected_count {
        let src = selected_sources.get_unchecked(i);

        // #483: a source that is inactive (suspended) or disqualified by the
        // demerit system is no longer an eligible contributor, so its stored
        // value is excluded here exactly as if it had never submitted.
        if filter_excluded && crate::recompute::is_excluded(env, &src) {
            continue;
        }

        // #70: enforce min submission interval compliance
        if min_interval > 0 {
            let last_sub_key = DataKey::LastSubmissionLedger(src.clone(), asset.clone());
            let last_sub: Option<u32> = env.storage().persistent().get(&last_sub_key);
            if let Some(last) = last_sub {
                if current_ledger_for_agg.saturating_sub(last) > min_interval {
                    // Flag source as non-compliant
                    let nc_key = DataKey::SourceNonCompliant(src.clone(), asset.clone());
                    if !env.storage().persistent().has(&nc_key) {
                        env.storage().persistent().set(&nc_key, &true);
                        SourceNonCompliantEvent {
                            source: src.clone(),
                            asset: asset.clone(),
                            last_submission_ledger: last,
                            required_interval: min_interval,
                        }
                        .publish(env);
                    }
                    continue; // exclude from aggregation
                }
            }
            // If never submitted, skip (not compliant yet)
            if last_sub.is_none() {
                continue;
            }
        }

        let sub_key = DataKey::Submission(asset.clone(), src.clone());
        let sub: Option<PriceEntry> = env.storage().persistent().get(&sub_key);
        if let Some(entry_data) = sub {
            if !recompute {
                scored.push_back((src.clone(), entry_data.price, entry_data.last_updated));
            }
            // Skip prices flagged for correlation violations.
            if crate::correlation::is_correlation_flagged(env, &src, asset) {
                continue;
            }
            if comparison {
                admitted_sources.push_back(src.clone());
                admitted_prices.push_back(entry_data.price);
            }
            env.storage()
                .persistent()
                .extend_ttl(&sub_key, LEDGER_THRESHOLD, LEDGER_BUMP);
            // #489: freshness is resolved per asset (per-asset window > tier
            // window > global default) and measured against ledger time, so a
            // source cannot make its own submission fresh by reporting a later
            // timestamp. The policy layer still applies as a floor.
            if policy.freshness_secs > 0
                && env
                    .ledger()
                    .timestamp()
                    .saturating_sub(entry_data.ledger_timestamp)
                    > policy.freshness_secs
            {
                continue;
            }
            // #489: a submission outside the asset's freshness window does not
            // count toward quorum, and is reported as stale.
            if !crate::freshness_quorum::is_fresh(env, &entry_data, fresh_window) {
                stale_sources += 1;
                continue;
            }
            if let Some(round) = dq_round.as_ref() {
                if !crate::dq_pipeline::screen(env, round, asset, &src, &entry_data) {
                    continue;
                }
            }
            if probation_guard && crate::source_lifecycle::on_probation(env, &src) {
                if probation_counted >= crate::source_lifecycle::PROBATION_MAX_COUNTED {
                    continue;
                }
                probation_counted += 1;
            }
            if entry_data.timestamp > latest_timestamp {
                latest_timestamp = entry_data.timestamp;
            }
            valid_prices.push_back(entry_data.price);
            valid_volumes.push_back(entry_data.volume.unwrap_or(0));
            valid_weights.push_back(crate::freshness_weight::entry_weight(
                env,
                &entry_data,
                &curve,
            ));
            valid_sources.push_back(src);
            valid_sub_ledgers.push_back(entry_data.last_updated);
            contributing_sources += 1;
        }
    }

    // #489: record the freshness-filter outcome and emit it. Excluding a stale
    // value is always explicit: a consumer can read `fresh` and `stale` and see
    // exactly why the asset is or is not publishable.
    if guards.any_freshness_window {
        crate::freshness_quorum::record_round(
            env,
            asset,
            contributing_sources,
            stale_sources,
            min_required,
        );
    }

    // #491: robust pre-filter (MAD / IQR) runs *before* the deviation filter
    // so a gross outlier is removed by a method that is itself robust to it.
    // Both filters are expressed as index masks so sources and submission
    // ledgers stay aligned with the surviving prices.
    let outlier_mask =
        crate::outlier_filter::filter_round(env, asset, &valid_prices, &valid_sources);
    let deviation_mask = if policy.max_deviation_bps > 0 {
        crate::policy::deviation_mask(&valid_prices, policy.max_deviation_bps)
    } else {
        Vec::new(env)
    };

    if policy.max_deviation_bps > 0 || !crate::outlier_filter::get_exclusions(env, asset).is_empty()
    {
        let mut p = Vec::new(env);
        let mut v = Vec::new(env);
        let mut w = Vec::new(env);
        for i in 0..valid_prices.len() {
            let keep = outlier_mask.get_unchecked(i)
                && (deviation_mask.is_empty() || deviation_mask.get_unchecked(i));
            if keep {
                p.push_back(valid_prices.get_unchecked(i));
                v.push_back(valid_volumes.get(i).unwrap_or(0));
                w.push_back(valid_weights.get(i).unwrap_or(1));
            }
        }
        if p.len() != valid_prices.len() {
            valid_prices = p;
            valid_volumes = v;
            valid_weights = w;
            // The filtered source/ledger index is not read past this point: the
            // aggregation iterates the registered source set and keys each
            // contribution by source, so the mask only has to shrink the price,
            // volume and weight vectors.
            contributing_sources = valid_prices.len();
        }
    }

    // #485: an asset that opted into deferral publishes only once quorum is
    // reached inside its window. Until then the asset is explicitly `Deferred`
    // (and, past `max_defer_secs`, `Stale`) and the previously published
    // aggregate is left untouched — deferral never publishes a thin result.
    // #400: an active blackout window withholds publication outright.
    let deferred = crate::blackout::suppresses(env, asset)
        || !crate::deferral::should_publish(env, asset, guards);

    if !deferred && contributing_sources >= min_required && !valid_prices.is_empty() {
        // The labelled block lets a hard-bound rejection (#484) abort the
        // publication without duplicating the ~200 lines that follow.
        'publish: {
            let raw_median = if policy.method == 4 && read_bft_fault_tolerance(env) == 0 {
                let mut source_weights: Vec<u32> = Vec::new(env);
                for i in 0..valid_sources.len() {
                    source_weights.push_back(crate::sources::get_weighted_median_source_weight(
                        env,
                        valid_sources.get_unchecked(i),
                    ));
                }
                let weights = crate::freshness_weight::capped(env, &source_weights);
                let mut weighted_weights: Vec<i128> = Vec::new(env);
                for i in 0..weights.len() {
                    weighted_weights.push_back(weights.get_unchecked(i) as i128);
                }
                let weighted =
                    crate::storage::compute_weighted_median(&valid_prices, &weighted_weights);
                crate::events::WeightedAggregationEvent {
                    asset: asset.clone(),
                    raw_median: compute_median(&valid_prices),
                    weighted_median: weighted,
                    weights: weights.clone(),
                }
                .publish(env);
                crate::events::InfluenceCapAppliedEvent {
                    asset: asset.clone(),
                    cap_bps: crate::influence_cap::get_cap_bps(env),
                    influence_bps: crate::influence_cap::influence_bps(env, &weights),
                }
                .publish(env);
                weighted
            } else {
                aggregate_prices(env, asset, &valid_prices, &valid_volumes)
            };

            // #484: two-tier bounds. A soft violation clamps the published value
            // and records an explicit `BoundStatus` + `PriceClampedEvent`; a hard
            // violation rejects the aggregate outright, in which case nothing is
            // published, nothing enters history and the previous aggregate stays
            // live. A `None` publishable value short-circuits the rest of the
            // publication.
            let (published_price, degraded) = if guards.any_bounds_configured {
                crate::price_bounds::apply(env, asset, raw_median)
            } else {
                (Some(raw_median), false)
            };
            let median_price = published_price.unwrap_or(0);
            if published_price.is_none() {
                // Hard-bound rejection: the aggregate is not published, not written
                // to history and not fed into callbacks. #485's publication state
                // is left as-is so a deferrable asset stays `Deferred`/`Stale`.
                break 'publish;
            }

            // #488: cross-asset sanity lattice. The candidate is checked against
            // the published aggregates of its declared relatives. A `Reject` or
            // `Quarantine` action (or an existing quarantine) withholds the
            // value, leaving the previous aggregate live; a `Flag` action
            // publishes and has already been evented by the check.
            if guards.any_sanity_relations {
                let verdict = crate::sanity_lattice::check(env, asset, median_price);
                if verdict.blocked {
                    break 'publish;
                }
            }

            // #490: record each contributor's accuracy against a leave-one-out
            // reference — the median of the *other* sources in this round — so a
            // source is never scored against a value it helped produce.
            if crate::scorecards::enabled(env) {
                crate::scorecards::record_round(env, &valid_sources, &valid_prices);
            }

            // #484: when the published value was clamped, the band is
            // reported around the *raw* aggregate so a consumer can see how far
            // the published value was moved.
            let band_centre = if degraded { raw_median } else { median_price };
            if let Some(band) = crate::confidence_band::band_for(env, &valid_prices, decimals) {
                crate::events::ConfidenceBandEvent {
                    asset: asset.clone(),
                    price: band_centre,
                    band: band.clone(),
                }
                .publish(env);

                // #496: a collapsed band is a flag on the aggregate, not on any
                // one source, so it is explained against the asset.
                if band.low_confidence {
                    crate::explanation::record_aggregate(
                        env,
                        crate::types::AnomalyRule::LowConfidenceBand,
                        asset,
                        band.upper - band.lower,
                        0,
                        min_required as i128,
                    );
                }
            }

            let agg_key = DataKey::Aggregate(asset.clone());
            let prev_aggregate: AggregatePrice = env
                .storage()
                .persistent()
                .get(&agg_key)
                .unwrap_or(AggregatePrice {
                    price: 0,
                    timestamp: 0,
                    num_sources: 0,
                    decimals,
                    is_override: false,
                    version: 0,
                });

            // S5: a published aggregate never becomes less final. Only a
            // recompute after a source left can rebuild from older
            // submissions; it keeps the published timestamp rather than
            // moving it backwards.
            let latest_timestamp = if recompute {
                latest_timestamp.max(prev_aggregate.timestamp)
            } else {
                latest_timestamp
            };

            // Increment version only when the price actually changes (#252).
            let new_version = if median_price != prev_aggregate.price {
                prev_aggregate.version.saturating_add(1)
            } else {
                prev_aggregate.version
            };

            let aggregate = AggregatePrice {
                price: median_price,
                timestamp: latest_timestamp,
                num_sources: contributing_sources,
                decimals,
                is_override: false,
                version: new_version,
            };
            env.storage()
                .persistent()
                .set(&DataKey::Aggregate(asset.clone()), &aggregate);
            env.storage().persistent().extend_ttl(
                &DataKey::Aggregate(asset.clone()),
                LEDGER_THRESHOLD,
                LEDGER_BUMP,
            );
            if comparison {
                crate::source_comparison::record(
                    env,
                    asset,
                    median_price,
                    &admitted_sources,
                    &admitted_prices,
                    &valid_sources,
                );
            }

            // #875: Gas telemetry is derived from execution events/receipts rather than
            // writing persistent gas records on every aggregation.

            // ── #492 / #493 / #494: post-publication data-quality records ─────────
            // All three read `valid_prices` *after* the robust pre-filter, so the
            // latency accounting, the provenance record and the disagreement index
            // all describe exactly the submissions the aggregate was built from.
            let round_weights = if policy.method == 4 {
                let mut source_weights: Vec<u32> = Vec::new(env);
                for i in 0..valid_sources.len() {
                    source_weights.push_back(crate::sources::get_weighted_median_source_weight(
                        env,
                        valid_sources.get_unchecked(i),
                    ));
                }
                crate::freshness_weight::capped(env, &source_weights)
            } else {
                crate::freshness_weight::capped(env, &valid_weights)
            };
            let influence = crate::influence_cap::influence_bps(env, &round_weights);
            // Deferral is measured from the previous publication of this asset,
            // so a deferred aggregate is not charged to the sources.
            let deferral =
                current_ledger.saturating_sub(crate::latency::last_aggregate_ledger(env, asset));

            let mut contributors: soroban_sdk::Vec<crate::types::ProvenanceEntry> =
                soroban_sdk::Vec::new(env);
            let mut deferrals: soroban_sdk::Vec<u32> = soroban_sdk::Vec::new(env);
            for i in 0..contributing_sources {
                let src = valid_sources.get_unchecked(i);
                let sub_ledger = valid_sub_ledgers.get_unchecked(i);
                if !recompute {
                    crate::latency::record_counted(
                        env,
                        &src,
                        asset,
                        sub_ledger,
                        current_ledger,
                        deferral,
                    );
                }
                contributors.push_back(crate::types::ProvenanceEntry {
                    source: src,
                    price: valid_prices.get_unchecked(i),
                    weight_bps: influence.get(i).unwrap_or(0),
                    submission_ledger: sub_ledger,
                });
                deferrals.push_back(deferral);
            }
            crate::provenance::record(
                env,
                asset,
                current_ledger,
                median_price,
                latest_timestamp,
                compute_median(&valid_prices),
                policy.method,
                contributors,
                deferrals,
            );
            crate::disagreement::record(env, asset, current_ledger, &valid_prices);

            let history_entry = PriceHistoryEntry {
                price: median_price,
                timestamp: latest_timestamp,
                ledger: current_ledger,
                num_sources: contributing_sources,
                is_interpolated: false,
            };
            let skip_history = should_skip_on_write(env, asset, median_price);
            // #246: route the snapshot to the asset's configured history storage
            // tier (temporary by default, which is byte-for-byte the pre-#246
            // behaviour).
            crate::storage_tier::write_history_entry(env, asset, &history_entry);

            // Track ledger in history index for pruning. Avoid duplicate sequence entries
            // if aggregation is run more than once in the same ledger.
            let ledgers_key = DataKey::PriceHistoryLedgers(asset.clone());
            let mut ledger_list: soroban_sdk::Vec<u32> = env
                .storage()
                .persistent()
                .get(&ledgers_key)
                .unwrap_or(soroban_sdk::Vec::new(env));
            if !skip_history {
                if ledger_list.is_empty()
                    || ledger_list.get_unchecked(ledger_list.len() - 1) != current_ledger
                {
                    ledger_list.push_back(current_ledger);
                }
                write_history_shard(env, asset, &history_entry);
            } else {
                crate::storage_tier::remove_history_entry(env, asset, current_ledger);
            }

            // Issue #92: check event budget before emitting prune events.
            // Each prune loop iteration emits 1 event.

            // Global history cap (existing MaxHistoryLength).
            let max_history = get_max_history_length(env);
            while ledger_list.len() > max_history {
                // Issue #92: stop emitting prune events if we hit the cap.
                if event_count >= max_events {
                    EventLimitWarningEvent {
                        asset: asset.clone(),
                        event_count,
                        max_events,
                    }
                    .publish(env);
                    break;
                }
                let oldest_ledger = ledger_list.get_unchecked(0);
                ledger_list.remove(0);
                env.storage()
                    .temporary()
                    .remove(&DataKey::PriceHistory(asset.clone(), oldest_ledger));
                remove_history_shard_entry(env, asset, oldest_ledger);
                // #493: provenance is pruned by exactly the same policy as the
                // price it explains, under both the global and the per-asset cap,
                // so a record can never outlive its history entry and accumulate
                // without bound.
                crate::provenance::prune(env, asset, oldest_ledger);
                HistoryPrunedEvent {
                    asset: asset.clone(),
                    pruned_ledger: oldest_ledger,
                    remaining: ledger_list.len(),
                }
                .publish(env);
                event_count += 1;
            }

            // Issue #94: per-asset history cap (MaxHistoryPerAsset, default 1000).
            let max_per_asset = get_max_history_per_asset(env);
            while ledger_list.len() > max_per_asset {
                if event_count >= max_events {
                    EventLimitWarningEvent {
                        asset: asset.clone(),
                        event_count,
                        max_events,
                    }
                    .publish(env);
                    break;
                }
                let oldest_ledger = ledger_list.get_unchecked(0);
                ledger_list.remove(0);
                env.storage()
                    .temporary()
                    .remove(&DataKey::PriceHistory(asset.clone(), oldest_ledger));
                remove_history_shard_entry(env, asset, oldest_ledger);
                crate::provenance::prune(env, asset, oldest_ledger);

                HistoryPerAssetPrunedEvent {
                    asset: asset.clone(),
                    pruned_ledger: oldest_ledger,
                    remaining: ledger_list.len(),
                }
                .publish(env);
                event_count += 1;
            }

            env.storage().persistent().set(&ledgers_key, &ledger_list);
            if skip_history {
                let metadata = CompactionMetadata {
                    original_count: ledger_list.len().saturating_add(1),
                    compacted_count: ledger_list.len(),
                    last_compaction_ledger: current_ledger,
                    threshold_bps: crate::history::get_compaction_threshold_bps(env),
                };
                env.storage()
                    .persistent()
                    .set(&DataKey::CompactionMeta(asset.clone()), &metadata);
            }

            // Issue #92: only emit aggregation event if within budget.
            if event_count < max_events {
                PriceAggregatedEvent {
                    asset: asset.clone(),
                    price: median_price,
                    num_sources: contributing_sources,
                    timestamp: latest_timestamp,
                }
                .publish(env);
            } else {
                EventLimitWarningEvent {
                    asset: asset.clone(),
                    event_count,
                    max_events,
                }
                .publish(env);
            }

            // ── #298: Update contribution quality scores ──────────────────────
            // Scores every source whose submission was read above (empty on a
            // recompute), from the values already in hand.
            for (src, price, last_updated) in scored.iter() {
                crate::contribution_quality::update_contribution_quality(
                    env,
                    &src,
                    asset,
                    price,
                    median_price,
                    last_updated,
                    current_ledger,
                );
            }

            // ── #297: Invoke registered price callbacks (fault-isolated) ─────────────
            crate::price_callback::invoke_price_callbacks(
                env,
                asset,
                median_price,
                latest_timestamp,
                contributing_sources,
            );

            // #485: the quorum-backed aggregate is live; record the transition.
            crate::deferral::mark_published(env, asset);
            // #486: the very first publication for this asset becomes revision 0
            // of the immutable chain and is preserved forever.
            crate::corrections::record_original(
                env,
                asset,
                &AggregatePrice {
                    price: median_price,
                    timestamp: latest_timestamp,
                    num_sources: contributing_sources,
                    decimals,
                    is_override: false,
                    version: new_version,
                },
            );
        }
    } else if event_count < max_events {
        SourcesInsufficientEvent {
            asset: asset.clone(),
            current_source_count: contributing_sources,
            min_sources_required: min_required,
        }
        .publish(env);
    } else {
        EventLimitWarningEvent {
            asset: asset.clone(),
            event_count,
            max_events,
        }
        .publish(env);
    }
}

/// Re-runs aggregation for `asset`, shared by the direct and relayed submission paths.
pub(crate) fn do_aggregate(env: &Env, asset: &Address) {
    let decimals = get_decimals(env);
    let current_ledger = env.ledger().sequence();
    aggregate_asset(env, asset, current_ledger, decimals);
}

/// Records a successful submission for source performance bookkeeping.
///
/// #875: Minimised persistent write footprint. Non-essential counters
/// (TotalSubmissionCount and SourceSubmissionCount) are derived by indexers
/// from PriceSubmittedEvent to avoid ledger write-lock contention.
pub(crate) fn record_successful_submission(env: &Env, source: Address) {
    // Track the submission for heartbeat-reactivation logic (#186).
    crate::sources::record_price_submitted(env, &source, env.ledger().sequence());
}

/// Guards a price submission against an asset whose circuit breaker has
/// already tripped. Returns `true` when the caller should abort without
/// storing or aggregating this submission.
pub(crate) fn check_deviation_circuit_breaker(
    env: &Env,
    _source: &Address,
    asset: &Address,
    _price: i128,
) -> bool {
    is_circuit_breaker_tripped(env, asset)
}

/// Submits a price without requiring the caller to track a replay nonce.
///
/// This is the entrypoint behind the plain `submit_price` contract method,
/// which is authenticated with `source.require_auth()`: every call is
/// explicitly authorized by the source, so a monotonic nonce is not needed for
/// replay protection. The stored nonce is still advanced by one on each call so
/// that callers which *do* track nonces stay in sync. Paths where the nonce is
/// part of a signed payload must keep calling [`submit_price`] directly with an
/// explicit nonce.
pub fn submit_price_auto(env: &Env, source: Address, asset: Address, price: i128, timestamp: u64) {
    let last_nonce: u64 = env
        .storage()
        .persistent()
        .get::<DataKey, u64>(&DataKey::SourceNonce(source.clone()))
        .unwrap_or(0);

    submit_price(
        env,
        source,
        asset,
        price,
        timestamp,
        last_nonce.saturating_add(1),
    );
}

pub fn submit_price(
    env: &Env,
    source: Address,
    asset: Address,
    price: i128,
    timestamp: u64,
    nonce: u64,
) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);
    check_registered_asset(env, &asset);

    // Check if asset is disabled
    if crate::admin::is_asset_disabled(env, &asset) {
        panic_with_error!(env, ErrorCode::AssetDisabled);
    }

    crate::freeze::check_not_frozen(env, &asset);
    check_source_asset(env, &source, &asset);
    enforce_commit_reveal_for_bft(env);

    if crate::sources::is_source_suspended(env, source.clone()) {
        panic_with_error!(env, ErrorCode::SourceSuspended);
    }

    // Nonce-based replay prevention: nonce must be strictly greater than last accepted.
    let nonce_key = DataKey::SourceNonce(source.clone());
    let last_nonce: u64 = env
        .storage()
        .persistent()
        .get::<DataKey, u64>(&nonce_key)
        .unwrap_or(0);
    if nonce <= last_nonce {
        panic_with_error!(env, ErrorCode::InvalidNonce);
    }
    env.storage().persistent().set(&nonce_key, &nonce);
    env.storage().persistent().extend_ttl(
        &nonce_key,
        crate::storage::LEDGER_THRESHOLD,
        crate::storage::LEDGER_BUMP,
    );

    if price <= 0 {
        crate::sources::record_invalid_submission(env, source.clone());
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    validate_price_submission(env, &asset, &source, price, timestamp, get_decimals(env));
    let timestamp = crate::prices::validate_submission_timestamp(env, timestamp);

    // A delayed (out-of-order) submission must never silently replace a newer
    // price from the same source: reject it loudly instead.
    if let Some(prev) = env
        .storage()
        .persistent()
        .get::<_, PriceEntry>(&DataKey::Submission(asset.clone(), source.clone()))
    {
        if timestamp < prev.timestamp {
            panic_with_error!(env, ErrorCode::InvalidTimestamp);
        }
        // #492: a submission replaced here, before any aggregate counted it,
        // is a never-counted submission. Recording it is what distinguishes
        // a source that is never counted from one that is merely slow.
        if prev.last_updated > crate::latency::last_aggregate_ledger(env, &asset) {
            crate::latency::record_never_counted(env, &source, &asset, prev.last_updated);
        }
    }

    if check_deviation_circuit_breaker(env, &source, &asset, price) {
        return;
    }

    let decimals = get_decimals(env);
    let current_ledger = env.ledger().sequence();

    let entry = PriceEntry {
        price,
        timestamp,
        source: source.clone(),
        decimals,
        last_updated: current_ledger,
        ledger_timestamp: env.ledger().timestamp(),
        volume: None,
    };

    env.storage()
        .persistent()
        .set(&DataKey::Submission(asset.clone(), source.clone()), &entry);

    record_successful_submission(env, source.clone());

    PriceSubmittedEvent {
        asset: asset.clone(),
        source: source.clone(),
        price,
        timestamp,
    }
    .publish(env);

    // Cross-asset correlation check: flags (source, asset) if ratio is out of band.
    crate::correlation::validate_correlation(env, &asset, price, &source);

    crate::triggers::record_submission_for_triggers(env, &asset, price);

    if !maybe_aggregate_after_submission(env, &asset, current_ledger) {
        return;
    }
    aggregate_asset(env, &asset, current_ledger, decimals);
}

pub fn submit_price_with_volume(
    env: &Env,
    source: Address,
    asset: Address,
    price: i128,
    timestamp: u64,
    volume: Option<i128>,
) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);
    check_registered_asset(env, &asset);

    // Check if asset is disabled
    if crate::admin::is_asset_disabled(env, &asset) {
        panic_with_error!(env, ErrorCode::AssetDisabled);
    }

    crate::freeze::check_not_frozen(env, &asset);
    check_source_asset(env, &source, &asset);
    enforce_commit_reveal_for_bft(env);

    if crate::sources::is_source_suspended(env, source.clone()) {
        panic_with_error!(env, ErrorCode::SourceSuspended);
    }
    if price <= 0 || volume.unwrap_or(1) < 0 {
        crate::sources::record_invalid_submission(env, source.clone());
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    let ledger_time = env.ledger().timestamp();
    let decimals = get_decimals(env);
    validate_price_submission(env, &asset, &source, price, timestamp, decimals);
    // #1046: normalise to the resolution grid and enforce the timestamp window.
    let timestamp = validate_submission_timestamp(env, timestamp);
    if check_deviation_circuit_breaker(env, &source, &asset, price) {
        return;
    }

    let current_ledger = env.ledger().sequence();
    let entry = PriceEntry {
        price,
        timestamp,
        source: source.clone(),
        decimals,
        last_updated: current_ledger,
        ledger_timestamp: ledger_time,
        volume,
    };
    env.storage()
        .persistent()
        .set(&DataKey::Submission(asset.clone(), source.clone()), &entry);
    record_successful_submission(env, source.clone());
    PriceSubmittedEvent {
        asset: asset.clone(),
        source: source.clone(),
        price,
        timestamp,
    }
    .publish(env);
    crate::correlation::validate_correlation(env, &asset, price, &source);
    crate::triggers::record_submission_for_triggers(env, &asset, price);
    aggregate_asset(env, &asset, current_ledger, decimals);
}

fn compute_twap_window(
    env: &Env,
    asset: &Address,
    start_ledger: u32,
    current_ledger: u32,
    method: TwapMethod,
) -> Option<PriceData> {
    compute_twap_stats(env, asset, start_ledger, current_ledger, method).map(|r| PriceData {
        price: r.price,
        timestamp: r.timestamp,
        last_updated: r.last_updated,
    })
}

/// Time-weighted TWAP plus observation statistics.
///
/// Each history snapshot is one observation (history holds one entry per
/// ledger, so repeated submissions within a ledger add no weight) and is
/// weighted by the number of ledgers it stays in force inside the window.
fn compute_twap_stats(
    env: &Env,
    asset: &Address,
    start_ledger: u32,
    current_ledger: u32,
    method: TwapMethod,
) -> Option<TwapResult> {
    let agg_key = DataKey::Aggregate(asset.clone());
    let current_agg: AggregatePrice = env.storage().persistent().get(&agg_key)?;
    let mut snapshots: Vec<(u32, i128)> = Vec::new(env);
    snapshots.push_back((current_ledger, current_agg.price));

    let mut ledger = current_ledger;
    while ledger > 0 {
        ledger -= 1;
        if let Some(entry) = crate::history::read_history_entry(env, asset, ledger) {
            let last = snapshots.get_unchecked(snapshots.len() - 1);
            if entry.ledger != last.0 {
                snapshots.push_back((entry.ledger, entry.price));
            }
            if entry.ledger <= start_ledger {
                break;
            }
        }
    }

    let mut total_weight: u64 = 0;
    let mut weighted_price: i128 = 0;
    let mut weighted_log2: i128 = 0;
    let mut next_boundary = current_ledger.saturating_add(1);
    let mut cardinality: u32 = 0;
    let mut max_weight: u32 = 0;

    for i in 0..snapshots.len() {
        let (ledger, price) = snapshots.get_unchecked(i);
        let segment_start = if ledger < start_ledger {
            start_ledger
        } else {
            ledger
        };
        if next_boundary > segment_start {
            let weight = next_boundary - segment_start;
            cardinality += 1;
            max_weight = max_weight.max(weight);
            total_weight = total_weight.saturating_add(weight as u64);
            weighted_price = weighted_price.saturating_add(price.saturating_mul(weight as i128));
            if method == TwapMethod::Geometric {
                weighted_log2 =
                    weighted_log2.saturating_add(log2_fixed(price).saturating_mul(weight as i128));
            }
            next_boundary = segment_start;
        }
        if segment_start == start_ledger {
            break;
        }
    }

    if total_weight == 0 {
        return None;
    }

    let price = match method {
        TwapMethod::Arithmetic => weighted_price / (total_weight as i128),
        TwapMethod::Geometric => {
            let avg_log2 = weighted_log2 / (total_weight as i128);
            exp2_fixed(avg_log2)
        }
    };

    let max_weight_bps = ((max_weight as u64) * 10_000 / total_weight) as u32;
    Some(TwapResult {
        price,
        timestamp: env.ledger().timestamp(),
        last_updated: current_ledger,
        cardinality,
        max_weight_bps,
        concentrated: cardinality == 1,
    })
}

fn log2_fixed(value: i128) -> i128 {
    let x = value as u128;
    let bit_index = 127 - x.leading_zeros();
    let exp = (bit_index as i128).saturating_sub(32);
    let mut y = if exp >= 0 {
        x >> (exp as u32)
    } else {
        x << ((-exp) as u32)
    };

    let mut frac: i128 = 0;
    for i in 1..=32 {
        y = y.saturating_mul(y) >> 32;
        if y >= (2u128 << 32) {
            y >>= 1;
            frac |= 1 << (32 - i);
        }
    }

    (exp << 32) | frac
}

fn exp2_frac(frac: u128) -> u128 {
    const LN2: u128 = 2977044471u128; // ln(2) in Q32.32
    let x = (frac.saturating_mul(LN2)) >> 32;
    let x2 = (x.saturating_mul(x)) >> 32;
    let x3 = (x2.saturating_mul(x)) >> 32;
    let x4 = (x3.saturating_mul(x)) >> 32;
    let x5 = (x4.saturating_mul(x)) >> 32;
    let x6 = (x5.saturating_mul(x)) >> 32;

    (1u128 << 32)
        .saturating_add(x)
        .saturating_add(x2 / 2)
        .saturating_add(x3 / 6)
        .saturating_add(x4 / 24)
        .saturating_add(x5 / 120)
        .saturating_add(x6 / 720)
}

fn exp2_fixed(log2: i128) -> i128 {
    let int_part = log2 >> 32;
    let frac = (log2 & 0xffffffff) as u128;
    let base = exp2_frac(frac);
    if int_part >= 0 {
        if int_part >= 96 {
            return i128::MAX;
        }
        (base << (int_part as u32)) as i128
    } else {
        let shift = (-int_part) as u32;
        if shift == 0 {
            return base as i128;
        }
        if shift >= 128 {
            return 0;
        }
        // Round to nearest instead of truncating so exact results such as the
        // geometric mean of 100 and 400 come out as 200, not 199.
        let rounded = base.saturating_add(1u128 << (shift - 1));
        (rounded >> shift) as i128
    }
}

fn compute_twap_fallback(env: &Env, asset: &Address) -> Option<AggregatePrice> {
    let current_ledger = env.ledger().sequence();
    let max_history = get_max_history_length(env).max(5);
    let decimals = get_decimals(env);
    let price_data = compute_twap_window(
        env,
        asset,
        current_ledger.saturating_sub(max_history),
        current_ledger,
        TwapMethod::Arithmetic,
    )?;
    Some(AggregatePrice {
        price: price_data.price,
        timestamp: price_data.timestamp,
        num_sources: 0,
        decimals,
        is_override: false,
        version: 0,
    })
}

pub fn get_price(env: &Env, asset: Address, max_age: u64) -> Option<AggregatePrice> {
    // ─────────────────────────────────────────────────────────────────────────────
    // Storage reads (hot path) and when they occur:
    //  1) check_registered_asset() → DataKey::AssetRegistered(asset)
    //  2) Override branch (only if not expired):
    //       DataKey::PriceOverride(asset)
    //       - if active: also reads global decimals via get_decimals(env)
    //  3) Aggregate branch:
    //       DataKey::Aggregate(asset)
    //       - resolution gating reads per-asset resolution via get_asset_resolution(env, asset)
    //
    // #495: every return path attributes the read to exactly one degradation
    // state (see `degradation::classify`). A path that serves nothing because
    // the value is stale is recorded as `Stale` too: the consumer did not get
    // a usable value, which is precisely what the degradation rate measures.
    // ─────────────────────────────────────────────────────────────────────────────

    check_registered_asset(env, &asset);

    // Check if asset is disabled: disabled assets cannot serve current prices
    if crate::admin::is_asset_disabled(env, &asset) {
        panic_with_error!(env, ErrorCode::AssetDisabled);
    }

    let current_ledger = env.ledger().sequence();
    let ledger_time = env.ledger().timestamp();
    let min_sources = crate::policy::effective_policy(env, &asset).min_sources;

    // A freeze (#223) takes priority over overrides and the live aggregate: it
    // locks the price in place regardless of any other activity.
    if let Some(frozen) = crate::freeze::get_frozen_price(env, asset.clone()) {
        // A frozen value is `Clamped`; it is `Stale` when it has also aged past
        // the asset resolution, since staleness is what the caller must act on.
        let resolution = get_asset_resolution(env, asset.clone()) as u64;
        let is_stale = resolution > 0 && frozen.timestamp.saturating_add(resolution) < ledger_time;
        degradation::record_read(
            env,
            &asset,
            degradation::classify(is_stale, true, false, 0, min_sources, false),
        );
        return Some(AggregatePrice {
            price: frozen.price,
            timestamp: frozen.timestamp,
            num_sources: 0,
            decimals: frozen.decimals,
            is_override: false,
            version: 0,
        });
    }

    // Check for active price override
    let override_key = DataKey::PriceOverride(asset.clone());
    if let Some(ovr) = env
        .storage()
        .persistent()
        .get::<_, PriceOverrideEntry>(&override_key)
    {
        if current_ledger <= ovr.expiry_ledger {
            env.storage()
                .persistent()
                .extend_ttl(&override_key, LEDGER_THRESHOLD, LEDGER_BUMP);

            // Only needed when override is active.
            let decimals = get_decimals(env);
            degradation::record_read(
                env,
                &asset,
                degradation::classify(false, false, true, 0, min_sources, false),
            );
            return Some(AggregatePrice {
                price: ovr.price,
                timestamp: ledger_time,
                num_sources: 0,
                decimals,
                is_override: true,
                version: 0,
            });
        } else {
            // Override has expired
            PriceOverrideExpiredEvent {
                asset: asset.clone(),
                expiry_ledger: ovr.expiry_ledger,
                current_ledger,
            }
            .publish(env);
            env.storage().persistent().remove(&override_key);
        }
    }

    if is_circuit_breaker_tripped(env, &asset) {
        let fallback = compute_twap_fallback(env, &asset).or_else(|| {
            let key = DataKey::Aggregate(asset.clone());
            env.storage().persistent().get(&key)
        });
        // The fallback carries no source count, so quorum is not the operative
        // fact here: the live aggregation path being unavailable is. Passing
        // `min_sources` as the contributing count lets the precedence walk fall
        // through to `Deferred` instead of mislabelling it `LowConfidence`.
        degradation::record_read(
            env,
            &asset,
            degradation::classify(false, false, false, min_sources, min_sources, true),
        );
        return fallback;
    }

    let key = DataKey::Aggregate(asset.clone());
    let result: AggregatePrice = env.storage().persistent().get(&key)?;
    // #453: never serve the v2 migration's zero placeholder as a price.
    if result.price <= 0 {
        return None;
    }

    // max_age gating (if enabled)
    if max_age > 0 && result.timestamp.saturating_add(max_age) < ledger_time {
        PriceStaleEvent {
            asset: asset.clone(),
            last_update_ledger: 0,
            current_ledger,
        }
        .publish(env);
        degradation::record_read(
            env,
            &asset,
            degradation::classify(true, false, false, result.num_sources, min_sources, false),
        );
        return None;
    }

    // resolution gating (if enabled)
    let resolution = get_asset_resolution(env, asset.clone());
    if resolution > 0 && result.timestamp.saturating_add(resolution as u64) < ledger_time {
        PriceStaleEvent {
            asset: asset.clone(),
            last_update_ledger: 0,
            current_ledger,
        }
        .publish(env);
        degradation::record_read(
            env,
            &asset,
            degradation::classify(true, false, false, result.num_sources, min_sources, false),
        );
        return None;
    }

    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    degradation::record_read(
        env,
        &asset,
        degradation::classify_aggregate(&result, min_sources),
    );
    Some(result)
}

/// Returns the current aggregated price together with its monotonically-incrementing
/// version counter for the given asset (#252).
///
/// The version allows consumers to detect price changes by comparing a lightweight
/// `u32` rather than the full `i128` price value. The version starts at 0 after
/// the first aggregation and increments by 1 each time the price changes.
///
/// # Panics
/// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
/// * [`ErrorCode::NoData`] — no aggregate exists yet for the asset.
pub fn get_aggregate_with_version(
    env: &Env,
    asset: Address,
) -> crate::types::VersionedAggregatePrice {
    check_registered_asset(env, &asset);
    let key = DataKey::Aggregate(asset.clone());
    let aggregate: AggregatePrice = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::NoData));
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    let version = aggregate.version;
    crate::types::VersionedAggregatePrice { aggregate, version }
}

/// Returns the latest aggregate price alongside its dispersion in basis points.
///
/// A confidence value of [`crate::storage::CONFIDENCE_UNKNOWN`] (`u32::MAX`)
/// indicates that confidence could not be computed (e.g. empty submission set
/// or non-positive mean) and must **not** be treated as `0` bps (#1026).
pub fn get_price_with_confidence(env: &Env, asset: Address) -> Option<(AggregatePrice, u32)> {
    let aggregate = get_price(env, asset.clone(), 0)?;

    let mut prices: Vec<i128> = Vec::new(env);
    let entries = get_all_prices(env, asset.clone());
    for i in 0..entries.len() {
        let entry = entries.get_unchecked(i);
        prices.push_back(entry.price);
    }

    let confidence_bps = compute_confidence_bps(&prices);
    Some((aggregate, confidence_bps))
}

pub fn get_source_price(env: &Env, asset: Address, source: Address) -> PriceEntry {
    check_registered_asset(env, &asset);

    // Check if asset is disabled
    if crate::admin::is_asset_disabled(env, &asset) {
        panic_with_error!(env, ErrorCode::AssetDisabled);
    }

    check_source(env, &source);
    let key = DataKey::Submission(asset.clone(), source.clone());
    if let Some(entry) = env.storage().persistent().get::<_, PriceEntry>(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
        return entry;
    }

    // A registered source that has not submitted yet reads as a zeroed entry
    // rather than panicking, so callers can poll the key safely.
    PriceEntry {
        price: 0,
        timestamp: 0,
        source,
        decimals: crate::admin::get_decimals(env),
        last_updated: 0,
        ledger_timestamp: 0,
        volume: None,
    }
}

pub fn get_all_prices(env: &Env, asset: Address) -> Vec<PriceEntry> {
    check_registered_asset(env, &asset);

    // Check if asset is disabled
    if crate::admin::is_asset_disabled(env, &asset) {
        panic_with_error!(env, ErrorCode::AssetDisabled);
    }

    // Read the sources list once; iterate without extra reads or writes per entry.
    let oracle_sources: OracleSources = read_oracle_sources(env);
    let mut prices: Vec<PriceEntry> = Vec::new(env);
    for i in 0..oracle_sources.sources.len() {
        let src = oracle_sources.sources.get_unchecked(i);
        let sub_key = DataKey::Submission(asset.clone(), src);
        if let Some(entry) = env.storage().persistent().get::<_, PriceEntry>(&sub_key) {
            prices.push_back(entry);
        }
    }
    prices
}

/// Not currently wired into `get_price` — kept for a future rate-limiting pass.
#[allow(dead_code)]
pub fn check_rate_limit_and_increment(env: &Env, consumer: &Address) {
    if is_subscribed(env, consumer) {
        return;
    }

    let ledger = env.ledger().sequence();
    let rate_limit_key = DataKey::QueryRateLimit;
    let max_queries: u32 = env
        .storage()
        .persistent()
        .get(&rate_limit_key)
        .unwrap_or(100);

    let count_key = DataKey::QueryCount(consumer.clone(), ledger);
    let current_count: u32 = env.storage().temporary().get(&count_key).unwrap_or(0);

    if current_count >= max_queries {
        RateLimitExceededEvent {
            consumer: consumer.clone(),
            current_count,
            limit: max_queries,
        }
        .publish(env);
        panic_with_error!(env, ErrorCode::RateLimitExceeded);
    }

    let new_count = current_count + 1;
    env.storage().temporary().set(&count_key, &new_count);
    env.storage()
        .temporary()
        .extend_ttl(&count_key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

pub fn lastprice(env: &Env, asset: Asset) -> Option<PriceData> {
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => return None,
    };
    // #876: Restructure storage access so lastprice makes exactly a single persistent read.
    // DataKey::Aggregate(addr) exists only if the asset was registered and has a valid aggregate.
    let agg_key = DataKey::Aggregate(addr);
    let result: AggregatePrice = env.storage().persistent().get(&agg_key)?;
    // #453: v2 migration writes a zero placeholder for unpriced assets; never serve it.
    if result.price <= 0 {
        return None;
    }
    // #876: Resolution is read from instance storage rather than persistent storage,
    // keeping persistent footprint to exactly 1 key.
    let resolution: u32 = env
        .storage()
        .instance()
        .get(&DataKey::CfgResolution)
        .unwrap_or(DEFAULT_RESOLUTION);
    if resolution > 0 {
        let ledger_time = env.ledger().timestamp();
        if result.timestamp.saturating_add(resolution as u64) < ledger_time {
            return None;
        }
    }
    env.storage()
        .persistent()
        .extend_ttl(&agg_key, LEDGER_THRESHOLD, LEDGER_BUMP);
    Some(PriceData {
        price: result.price,
        timestamp: result.timestamp,
        last_updated: env.ledger().sequence(),
    })
}

/// Latest price for `asset`, together with source count and confidence score (#1005).
///
/// Applies the same staleness guard as [`lastprice`]: returns `None` when the
/// aggregate is older than the configured resolution window.
///
/// # Returns
///
/// `Some(`[`PriceDataWithConfidence`]`)` on success, `None` for a missing,
/// non-positive, stale, or non-`Stellar` asset.
pub fn lastprice_ex(env: &Env, asset: Asset) -> Option<crate::types::PriceDataWithConfidence> {
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => return None,
    };
    let agg_key = DataKey::Aggregate(addr.clone());
    let agg: AggregatePrice = env.storage().persistent().get(&agg_key)?;
    if agg.price <= 0 {
        return None;
    }
    let resolution: u32 = env
        .storage()
        .instance()
        .get(&DataKey::CfgResolution)
        .unwrap_or(DEFAULT_RESOLUTION);
    if resolution > 0 {
        let ledger_time = env.ledger().timestamp();
        if agg.timestamp.saturating_add(resolution as u64) < ledger_time {
            return None;
        }
    }
    // Collect all submitted prices for the confidence computation.
    let mut submitted_prices: Vec<i128> = Vec::new(env);
    let oracle_sources = read_oracle_sources(env);
    for i in 0..oracle_sources.sources.len() {
        let src = oracle_sources.sources.get_unchecked(i);
        let sub_key = DataKey::Submission(addr.clone(), src);
        if let Some(entry) = env.storage().persistent().get::<_, PriceEntry>(&sub_key) {
            if entry.price > 0 {
                submitted_prices.push_back(entry.price);
            }
        }
    }
    let confidence_bps = compute_confidence_bps(&submitted_prices);
    env.storage()
        .persistent()
        .extend_ttl(&agg_key, LEDGER_THRESHOLD, LEDGER_BUMP);
    Some(crate::types::PriceDataWithConfidence {
        price: agg.price,
        timestamp: agg.timestamp,
        sources: agg.num_sources,
        confidence_bps,
    })
}

/// Latest price for `asset`, failing with a typed error when it is stale (#1004).
///
/// Unlike [`lastprice`], which silently returns `None` for a stale aggregate,
/// this endpoint distinguishes "no price" from "price too old" by panicking
/// with [`ErrorCode::StalePrice`] when the stored aggregate is older than
/// `max_age` seconds.
///
/// # Errors
///
/// * [`ErrorCode::AssetNotFound`] — non-`Stellar` asset, unregistered asset, or
///   no positive aggregate stored.
/// * [`ErrorCode::StalePrice`] — the stored aggregate is older than `max_age`.
pub fn lastprice_checked(env: &Env, asset: Asset, max_age: u64) -> PriceData {
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => panic_with_error!(env, ErrorCode::AssetNotFound),
    };
    let agg_key = DataKey::Aggregate(addr);
    let result: AggregatePrice = match env.storage().persistent().get(&agg_key) {
        Some(r) => r,
        None => panic_with_error!(env, ErrorCode::AssetNotFound),
    };
    // #453: v2 migration writes a zero placeholder for unpriced assets; never serve it.
    if result.price <= 0 {
        panic_with_error!(env, ErrorCode::AssetNotFound);
    }
    let ledger_time = env.ledger().timestamp();
    if result.timestamp.saturating_add(max_age) < ledger_time {
        panic_with_error!(env, ErrorCode::StalePrice);
    }
    env.storage()
        .persistent()
        .extend_ttl(&agg_key, LEDGER_THRESHOLD, LEDGER_BUMP);
    PriceData {
        price: result.price,
        timestamp: result.timestamp,
        last_updated: env.ledger().sequence(),
    }
}

/// Maximum number of assets accepted by [`lastprices`].
pub const MAX_LASTPRICES_BATCH: u32 = 50;

/// Batched variant of [`lastprice`]: returns the latest price for each asset in
/// `assets`, in the same order. Assets with no fresh price yield `None`.
///
/// # Errors
///
/// * [`ErrorCode::InvalidConfiguration`] — if `assets.len()` exceeds
///   [`MAX_LASTPRICES_BATCH`].
pub fn lastprices(env: &Env, assets: Vec<Asset>) -> Vec<Option<PriceData>> {
    if assets.len() > MAX_LASTPRICES_BATCH {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    let mut out: Vec<Option<PriceData>> = Vec::new(env);
    for i in 0..assets.len() {
        out.push_back(lastprice(env, assets.get_unchecked(i)));
    }
    out
}

pub fn price(env: &Env, asset: Asset, timestamp: u64) -> Option<PriceData> {
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => return None,
    };
    let reg_key = DataKey::AssetRegistered(addr.clone());
    if !env.storage().persistent().get(&reg_key).unwrap_or(false) {
        return None;
    }
    let agg_key = DataKey::Aggregate(addr.clone());
    if let Some(agg) = env
        .storage()
        .persistent()
        .get::<_, AggregatePrice>(&agg_key)
    {
        if agg.timestamp == timestamp {
            return Some(PriceData {
                price: agg.price,
                timestamp: agg.timestamp,
                last_updated: env.ledger().sequence(),
            });
        }
    }
    let current_ledger = env.ledger().sequence();
    let start = current_ledger.saturating_sub(1000);
    let mut ledger = current_ledger;
    loop {
        if let Some(entry) = crate::history::read_history_entry(env, &addr, ledger) {
            if entry.timestamp <= timestamp {
                return Some(PriceData {
                    price: entry.price,
                    timestamp: entry.timestamp,
                    last_updated: ledger,
                });
            }
        }
        if ledger == start {
            break;
        }
        ledger -= 1;
    }
    None
}

pub fn prices(env: &Env, asset: Asset, records: u32) -> Option<Vec<PriceData>> {
    // #510: while the dead-man switch is tripped the contract is in its
    // degraded state, where nothing is served. A stored value handed out now
    // would look live while nobody is attesting to its freshness, so the read
    // returns `None` rather than the last aggregate.
    if crate::dead_man::is_degraded(env) {
        return None;
    }
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => return None,
    };
    let reg_key = DataKey::AssetRegistered(addr.clone());
    if !env.storage().persistent().get(&reg_key).unwrap_or(false) {
        return None;
    }
    if records == 0 {
        return Some(Vec::new(env));
    }
    let max_history = get_max_history_length(env);
    if records > max_history || records > crate::history::MAX_PAGE_SIZE {
        panic_with_error!(env, ErrorCode::RecordsLimitExceeded);
    }
    let mut result: Vec<PriceData> = Vec::new(env);
    let current_ledger = env.ledger().sequence();
    let max_to_check = (records * 10).min(10000);
    let start = current_ledger.saturating_sub(max_to_check);
    let mut ledger = current_ledger;
    loop {
        if let Some(entry) = crate::history::read_history_entry(env, &addr, ledger) {
            result.push_back(PriceData {
                price: entry.price,
                timestamp: entry.timestamp,
                last_updated: ledger,
            });
            if result.len() >= records {
                break;
            }
        }
        if ledger == start {
            break;
        }
        ledger -= 1;
    }
    if result.is_empty() {
        let agg_key = DataKey::Aggregate(addr);
        if let Some(agg) = env
            .storage()
            .persistent()
            .get::<_, AggregatePrice>(&agg_key)
        {
            result.push_back(PriceData {
                price: agg.price,
                timestamp: agg.timestamp,
                last_updated: current_ledger,
            });
        }
    }
    Some(result)
}

pub fn get_twap(
    env: &Env,
    asset: Asset,
    window_ledgers: u32,
    method: TwapMethod,
) -> Option<PriceData> {
    get_twap_ex(env, asset, window_ledgers, method).map(|r| PriceData {
        price: r.price,
        timestamp: r.timestamp,
        last_updated: r.last_updated,
    })
}

pub const MAX_TWAP_MIN_CARDINALITY: u32 = 64;

/// Returns the configured TWAP cardinality floor (default 1).
pub fn get_twap_min_cardinality(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::TwapMinCardinality)
        .unwrap_or(1)
}

/// Sets the TWAP cardinality floor. Admin only; must be in `1..=64`.
pub fn set_twap_min_cardinality(env: &Env, min_cardinality: u32) {
    let admin = get_admin(env);
    admin.require_auth();
    if min_cardinality == 0 || min_cardinality > MAX_TWAP_MIN_CARDINALITY {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    env.storage()
        .persistent()
        .set(&DataKey::TwapMinCardinality, &min_cardinality);
    env.storage().persistent().extend_ttl(
        &DataKey::TwapMinCardinality,
        LEDGER_THRESHOLD,
        LEDGER_BUMP,
    );
}

/// TWAP with observation statistics. Fails closed with
/// `TwapInsufficientObservations` when the window holds fewer distinct
/// observations than the configured floor.
pub fn get_twap_ex(
    env: &Env,
    asset: Asset,
    window_ledgers: u32,
    method: TwapMethod,
) -> Option<TwapResult> {
    let addr = match asset {
        Asset::Stellar(a) => a,
        Asset::Other(_) => return None,
    };
    let reg_key = DataKey::AssetRegistered(addr.clone());
    if !env.storage().persistent().get(&reg_key).unwrap_or(false) {
        return None;
    }
    if window_ledgers == 0 || window_ledgers > get_max_history_length(env) {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    let current_ledger = env.ledger().sequence();
    let start_ledger = current_ledger.saturating_sub(window_ledgers.saturating_sub(1));
    let result = compute_twap_stats(env, &addr, start_ledger, current_ledger, method)?;
    if result.cardinality < get_twap_min_cardinality(env) {
        panic_with_error!(env, ErrorCode::TwapInsufficientObservations);
    }
    Some(result)
}

pub fn override_price(env: &Env, asset: Address, price: i128, reason: String, expiry_ledger: u32) {
    let admin = get_admin(env);
    admin.require_auth();
    check_registered_asset(env, &asset);

    const MAX_REASON_LENGTH: u32 = 256;
    if reason.len() > MAX_REASON_LENGTH {
        panic_with_error!(env, ErrorCode::ReasonTooLong);
    }

    let current_ledger = env.ledger().sequence();
    if price <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }
    if expiry_ledger <= current_ledger {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    let entry = PriceOverrideEntry {
        price,
        reason: reason.clone(),
        expiry_ledger,
        set_ledger: current_ledger,
    };
    env.storage()
        .persistent()
        .set(&DataKey::PriceOverride(asset.clone()), &entry);
    env.storage().persistent().extend_ttl(
        &DataKey::PriceOverride(asset.clone()),
        LEDGER_THRESHOLD,
        LEDGER_BUMP,
    );

    PriceOverrideSetEvent {
        asset: asset.clone(),
        admin: admin.clone(),
        price,
        reason,
        expiry_ledger,
    }
    .publish(env);
}

pub fn remove_price_override(env: &Env, asset: Address) {
    let admin = get_admin(env);
    admin.require_auth();
    check_registered_asset(env, &asset);

    let override_key = DataKey::PriceOverride(asset.clone());
    if !env.storage().persistent().has(&override_key) {
        panic_with_error!(env, ErrorCode::NoData);
    }
    env.storage().persistent().remove(&override_key);

    PriceOverrideRemovedEvent {
        asset: asset.clone(),
        admin: admin.clone(),
    }
    .publish(env);
}

pub fn get_price_override(env: &Env, asset: Address) -> Option<PriceOverrideEntry> {
    check_registered_asset(env, &asset);
    let override_key = DataKey::PriceOverride(asset);
    if env.storage().persistent().has(&override_key) {
        env.storage()
            .persistent()
            .extend_ttl(&override_key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    env.storage().persistent().get(&override_key)
}

/// Not currently wired into any public contract endpoint.
#[allow(dead_code)]
pub fn historical_price_change_percent(
    env: &Env,
    asset: Address,
    current_price: AggregatePrice,
    ledgers_back: u32,
) -> Option<i128> {
    let current_ledger = env.ledger().sequence();
    let target_ledger = current_ledger.saturating_sub(ledgers_back);

    let historical_entry = crate::history::read_history_entry(env, &asset, target_ledger);

    let old_price = {
        let entry = historical_entry?;
        entry.price
    };

    if old_price == 0 {
        return None;
    }

    let diff = current_price.price.saturating_sub(old_price);
    let change_percent = diff.saturating_mul(100) / old_price;
    Some(change_percent)
}

/// #69: Trigger aggregation manually. Callable by anyone, subject to cooldown.
pub fn trigger_aggregation(env: &Env, asset: Address) {
    check_registered_asset(env, &asset);

    let current_ledger = env.ledger().sequence();
    let cooldown = get_aggregation_cooldown(env);

    // Check cooldown
    let last_trigger_key = DataKey::LastAggregationTrigger(asset.clone());
    if let Some(last_triggered) = env.storage().persistent().get::<_, u32>(&last_trigger_key) {
        if current_ledger.saturating_sub(last_triggered) < cooldown {
            panic_with_error!(env, ErrorCode::InvalidConfiguration);
        }
    }

    // Re-aggregate from stored submissions
    let oracle_sources: OracleSources = read_oracle_sources(env);
    let total_sources = oracle_sources.sources.len();
    let min_required = crate::policy::effective_policy(env, &asset).min_sources;
    let decimals = get_decimals(env);

    let mut valid_prices: Vec<i128> = Vec::new(env);
    let mut valid_volumes: Vec<i128> = Vec::new(env);
    let mut latest_timestamp: u64 = 0;
    let mut contributing_sources: u32 = 0;

    let min_interval = get_min_submission_interval(env);

    for i in 0..total_sources {
        let src = oracle_sources.sources.get_unchecked(i);

        if min_interval > 0 {
            let last_sub_key = DataKey::LastSubmissionLedger(src.clone(), asset.clone());
            let last_sub: Option<u32> = env.storage().persistent().get(&last_sub_key);
            if let Some(last) = last_sub {
                if current_ledger.saturating_sub(last) > min_interval {
                    continue;
                }
            } else {
                continue;
            }
        }

        let sub_key = DataKey::Submission(asset.clone(), src.clone());
        if let Some(entry_data) = env.storage().persistent().get::<_, PriceEntry>(&sub_key) {
            if entry_data.timestamp > latest_timestamp {
                latest_timestamp = entry_data.timestamp;
            }
            valid_prices.push_back(entry_data.price);
            valid_volumes.push_back(entry_data.volume.unwrap_or(0));
            contributing_sources += 1;
        }
    }

    if contributing_sources >= min_required && !valid_prices.is_empty() {
        let agg_price = aggregate_prices(env, &asset, &valid_prices, &valid_volumes);

        let aggregate = AggregatePrice {
            price: agg_price,
            timestamp: latest_timestamp,
            num_sources: contributing_sources,
            decimals,
            is_override: false,
            version: 0,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Aggregate(asset.clone()), &aggregate);
        env.storage().persistent().extend_ttl(
            &DataKey::Aggregate(asset.clone()),
            LEDGER_THRESHOLD,
            LEDGER_BUMP,
        );

        env.storage()
            .persistent()
            .set(&last_trigger_key, &current_ledger);

        AggregationTriggeredEvent {
            asset,
            price: agg_price,
            num_sources: contributing_sources,
            triggered_at_ledger: current_ledger,
        }
        .publish(env);
    } else {
        panic_with_error!(env, ErrorCode::InsufficientSources);
    }
}

/// #70: Returns sources that are currently compliant for a given asset.
pub fn get_compliant_sources(env: &Env, asset: Address) -> Vec<Address> {
    check_registered_asset(env, &asset);
    let oracle_sources = read_oracle_sources(env);
    let min_interval = get_min_submission_interval(env);
    let current_ledger = env.ledger().sequence();
    let mut result: Vec<Address> = Vec::new(env);

    for i in 0..oracle_sources.sources.len() {
        let src = oracle_sources.sources.get_unchecked(i);

        if min_interval > 0 {
            let last_sub_key = DataKey::LastSubmissionLedger(src.clone(), asset.clone());
            let last_sub: Option<u32> = env.storage().persistent().get(&last_sub_key);
            match last_sub {
                Some(last) if current_ledger.saturating_sub(last) <= min_interval => {
                    result.push_back(src);
                }
                _ => {} // not compliant
            }
        } else {
            result.push_back(src);
        }
    }
    result
}

// =============================================================================
// #187 — Commit-Reveal MEV Resistance
// =============================================================================

/// Default commit window: sources have 20 ledgers to submit their commit hash.
const DEFAULT_COMMIT_WINDOW: u32 = 20;
/// Default reveal window: sources have 20 ledgers after the commit deadline to reveal.
const DEFAULT_REVEAL_WINDOW: u32 = 20;
/// Maximum number of prices a source can reveal in a single batch transaction.
const MAX_BATCH_REVEALS: u32 = 100;

// --- Config accessors ---

pub fn set_commit_window(env: &Env, ledgers: u32) {
    let admin = get_admin(env);
    admin.require_auth();
    if ledgers == 0 {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    env.storage()
        .persistent()
        .set(&DataKey::CfgCommitWindow, &ledgers);
    crate::events::CommitWindowChangedEvent { value: ledgers }.publish(env);
}

pub fn get_commit_window(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::CfgCommitWindow)
        .unwrap_or(DEFAULT_COMMIT_WINDOW)
}

pub fn set_reveal_window(env: &Env, ledgers: u32) {
    let admin = get_admin(env);
    admin.require_auth();
    if ledgers == 0 {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }
    env.storage()
        .persistent()
        .set(&DataKey::CfgRevealWindow, &ledgers);
    crate::events::RevealWindowChangedEvent { value: ledgers }.publish(env);
}

pub fn get_reveal_window(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::CfgRevealWindow)
        .unwrap_or(DEFAULT_REVEAL_WINDOW)
}

// --- Round ledger helper ---

/// Derives the canonical round ledger for the current ledger.
///
/// A "round" starts every `commit_window` ledgers, beginning from ledger 0.
/// This makes the round boundary predictable to all sources.
///
/// ```
/// round_ledger = (current_ledger / commit_window) * commit_window
/// ```
pub fn current_round_ledger(env: &Env) -> u32 {
    let current = env.ledger().sequence();
    let window = get_commit_window(env);
    if window == 0 {
        return current;
    }
    (current / window) * window
}

// --- Commit phase ---

/// Commits a price hash for a specific asset in the current round.
///
/// The source must call this during the commit window for the round.
/// A commit is a 32-byte hash computed as:
///   `sha256(price_le_bytes || salt_bytes || round_ledger_le_bytes || source_xdr)`
/// where `price` is i128 (16 bytes LE), `salt` is arbitrary caller-chosen bytes,
/// and `round_ledger` is u32 (4 bytes LE).
///
/// The hash is stored in **temporary storage** with a TTL of
/// `commit_window + reveal_window + 1` ledgers, automatically expiring without
/// revealing (bounding storage costs against griefing).
///
/// # Errors
/// - `SourceNotFound` — source is not registered.
/// - `AssetNotRegistered` — asset is not registered.
/// - `AlreadyCommitted` — source already committed this round for this asset.
/// - `RevealWindowClosed` — called outside the commit window for this round.
pub fn commit_price(env: &Env, source: Address, asset: Address, hash: soroban_sdk::BytesN<32>) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);
    check_registered_asset(env, &asset);

    let current_ledger = env.ledger().sequence();
    let round_ledger = current_round_ledger(env);
    let commit_window = get_commit_window(env);

    // The commit phase is [round_ledger, round_ledger + commit_window).
    // After the commit window closes, commits for this round are rejected.
    if current_ledger >= round_ledger + commit_window {
        panic_with_error!(env, ErrorCode::RevealWindowClosed);
    }

    let commit_key = DataKey::PriceCommit(asset.clone(), source.clone(), round_ledger);

    // Reject double-commit.
    if env.storage().temporary().has(&commit_key) {
        panic_with_error!(env, ErrorCode::AlreadyCommitted);
    }

    let commit = crate::types::PriceCommit {
        hash: hash.clone(),
        committed_ledger: round_ledger,
        source: source.clone(),
        asset: asset.clone(),
        revealed: false,
    };

    // Use temporary storage so the commitment expires automatically after the reveal window,
    // preventing griefing through permanent storage bloat. The TTL is measured
    // from the commit itself and keeps the entry alive for one extra reveal
    // window past `reveal_end`, so expired commits remain slashable.
    let reveal_window = get_reveal_window(env);
    let reveal_end = round_ledger + commit_window + reveal_window;
    let ttl = reveal_end.saturating_sub(current_ledger) + reveal_window + 2;
    env.storage().temporary().set(&commit_key, &commit);
    env.storage().temporary().extend_ttl(&commit_key, ttl, ttl);

    crate::events::PriceCommittedEvent {
        asset,
        source,
        round_ledger,
        committed_at_ledger: current_ledger,
        hash,
    }
    .publish(env);
}

// --- Reveal phase ---

/// Reveals a committed price for a specific round.
///
/// The source provides `(asset, price, salt, round_ledger)`. The contract recomputes
/// `sha256(price_le_bytes || salt_bytes || round_ledger_le_bytes || source_xdr)` and verifies it
/// matches the stored commit hash. If it matches, the price is stored as a normal
/// `PriceEntry` and aggregation is triggered.
///
/// The reveal must happen in the window:
/// `[round_ledger + commit_window, round_ledger + commit_window + reveal_window)`
///
/// # Errors
/// - `CommitNotFound` — no commit for this (source, asset, round).
/// - `CommitExpired` — the reveal window has closed.
/// - `RevealWindowClosed` — called before the reveal window opens.
/// - `CommitHashMismatch` — the recomputed hash does not match the commit.
pub fn reveal_price(
    env: &Env,
    source: Address,
    asset: Address,
    price: i128,
    salt: soroban_sdk::Bytes,
    round_ledger: u32,
) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);
    check_registered_asset(env, &asset);

    _do_reveal(env, &source, &asset, price, salt, round_ledger);
}

/// Reveals up to `MAX_BATCH_REVEALS` committed prices in a single transaction.
///
/// Each tuple is `(asset, price, salt, round_ledger)`. Atomic: if any entry fails,
/// the whole transaction reverts.
pub fn reveal_prices_batch(
    env: &Env,
    source: Address,
    reveals: Vec<(Address, i128, soroban_sdk::Bytes, u32)>,
) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);

    if reveals.len() > MAX_BATCH_REVEALS {
        panic_with_error!(env, ErrorCode::InvalidConfiguration);
    }

    for i in 0..reveals.len() {
        let (asset, price, salt, round_ledger) = reveals.get_unchecked(i);
        check_registered_asset(env, &asset);
        check_source_asset(env, &source, &asset);
        // #506 — the batch count is already capped by `MAX_BATCH_REVEALS`
        // above; each element additionally carries a variable-length salt, so
        // bound that too. The cap is the same one the single-item `reveal_price`
        // endpoint uses, so a batch cannot accept a salt a single reveal would
        // refuse.
        crate::input_validation::validate_bytes(env, "reveal_price", "salt", &salt);
        _do_reveal(env, &source, &asset, price, salt, round_ledger);
    }
}

/// Internal reveal logic shared by single and batch reveal.
fn _do_reveal(
    env: &Env,
    source: &Address,
    asset: &Address,
    price: i128,
    salt: soroban_sdk::Bytes,
    round_ledger: u32,
) {
    let current_ledger = env.ledger().sequence();
    let commit_window = get_commit_window(env);
    let reveal_window = get_reveal_window(env);

    let reveal_start = round_ledger + commit_window;
    let reveal_end = reveal_start + reveal_window;

    // Enforce reveal window boundaries.
    if current_ledger < reveal_start {
        // Commit phase hasn't closed yet.
        panic_with_error!(env, ErrorCode::RevealWindowClosed);
    }
    if current_ledger >= reveal_end {
        // Reveal window has expired.
        panic_with_error!(env, ErrorCode::CommitExpired);
    }

    let commit_key = DataKey::PriceCommit(asset.clone(), source.clone(), round_ledger);

    let mut commit: crate::types::PriceCommit = env
        .storage()
        .temporary()
        .get(&commit_key)
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::CommitNotFound));

    if commit.revealed {
        // Already revealed — prevent double-reveal.
        panic_with_error!(env, ErrorCode::AlreadyCommitted);
    }

    // Recompute the expected hash: sha256(price_le || salt || round_ledger_le || source_xdr)
    let expected_hash = _compute_commit_hash(env, source, price, &salt, round_ledger);

    if expected_hash != commit.hash {
        panic_with_error!(env, ErrorCode::CommitHashMismatch);
    }

    // Mark revealed to prevent double-reveal.
    commit.revealed = true;
    env.storage().temporary().set(&commit_key, &commit);

    // Price is valid — store as a regular PriceEntry and trigger aggregation.
    let decimals = get_decimals(env);
    let ledger_time = env.ledger().timestamp();
    let threshold = get_timestamp_threshold(env);
    // The timestamp for commit-reveal submissions is the current ledger time.
    // We use current time because the commit was blinded; no user-provided timestamp needed.
    if ledger_time > ledger_time.saturating_add(threshold) {
        // Shouldn't trigger, but defensive guard.
        panic_with_error!(env, ErrorCode::InvalidTimestamp);
    }

    if price <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    let min_price = crate::assets::get_min_price(env, asset.clone());
    if price < min_price {
        panic_with_error!(env, ErrorCode::PriceBelowMinimum);
    }

    // #1046: align the reveal timestamp to the resolution grid.
    let timestamp = validate_submission_timestamp(env, ledger_time);

    let entry = PriceEntry {
        price,
        timestamp,
        source: source.clone(),
        decimals,
        last_updated: current_ledger,
        ledger_timestamp: ledger_time,
        volume: None,
    };

    env.storage()
        .persistent()
        .set(&DataKey::Submission(asset.clone(), source.clone()), &entry);

    // Track last submission for compliance and #186 reactivation.
    env.storage().persistent().set(
        &DataKey::LastSubmissionLedger(source.clone(), asset.clone()),
        &current_ledger,
    );
    // #1014: source liveness — cheap read for operators/consumers.
    env.storage().persistent().set(
        &DataKey::SrcLastSeen(source.clone(), asset.clone()),
        &current_ledger,
    );
    crate::sources::record_price_submitted(env, source, current_ledger);

    // Clear non-compliance flag.
    let nc_key = DataKey::SourceNonCompliant(source.clone(), asset.clone());
    if env.storage().persistent().has(&nc_key) {
        env.storage().persistent().remove(&nc_key);
    }

    PriceSubmittedEvent {
        asset: asset.clone(),
        source: source.clone(),
        price,
        timestamp,
    }
    .publish(env);

    crate::events::PriceRevealedEvent {
        asset: asset.clone(),
        source: source.clone(),
        price,
        round_ledger,
        revealed_at_ledger: current_ledger,
    }
    .publish(env);

    if !maybe_aggregate_after_submission(env, asset, current_ledger) {
        return;
    }
    aggregate_asset(env, asset, current_ledger, decimals);
}

/// Computes `sha256(price_le_bytes || salt_bytes || round_le_bytes || source_xdr)`.
///
/// - `price` is encoded as 16 bytes little-endian (i128).
/// - `salt` is arbitrary bytes provided by the caller.
/// - `round_ledger` is encoded as 4 bytes little-endian (u32).
/// - `source` is the committer's address in XDR form. Binding the committer
///   into the preimage means a copied commitment can never be revealed by the
///   copier, even after the victim's reveal discloses price and salt (#447).
fn _compute_commit_hash(
    env: &Env,
    source: &Address,
    price: i128,
    salt: &soroban_sdk::Bytes,
    round_ledger: u32,
) -> soroban_sdk::BytesN<32> {
    let price_bytes = price.to_le_bytes();
    let round_bytes = round_ledger.to_le_bytes();

    let mut preimage = soroban_sdk::Bytes::new(env);
    // Append price bytes (16 bytes).
    for b in price_bytes.iter() {
        preimage.push_back(*b);
    }
    // Append salt.
    preimage.append(salt);
    // Append round_ledger bytes (4 bytes).
    for b in round_bytes.iter() {
        preimage.push_back(*b);
    }
    // Append the committer's address (XDR).
    preimage.append(&soroban_sdk::xdr::ToXdr::to_xdr(source.clone(), env));

    env.crypto().sha256(&preimage).into()
}

/// Internal submit_price helper used by fee_market and zk_verify modules.
///
/// Skips `source.require_auth()` and pause check — callers are responsible
/// for performing those checks before invoking this function.
pub fn submit_price_internal(
    env: &Env,
    source: Address,
    asset: Address,
    price: i128,
    timestamp: u64,
) {
    check_source(env, &source);
    check_registered_asset(env, &asset);
    check_source_asset(env, &source, &asset);
    enforce_commit_reveal_for_bft(env);

    if price <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    // #1046: normalise to the resolution grid and enforce the timestamp window.
    let timestamp = validate_submission_timestamp(env, timestamp);

    if check_deviation_circuit_breaker(env, &source, &asset, price) {
        return;
    }

    let decimals = get_decimals(env);
    let current_ledger = env.ledger().sequence();

    let entry = PriceEntry {
        price,
        timestamp,
        source: source.clone(),
        decimals,
        last_updated: current_ledger,
        ledger_timestamp: env.ledger().timestamp(),
        volume: None,
    };

    env.storage()
        .persistent()
        .set(&DataKey::Submission(asset.clone(), source.clone()), &entry);

    record_successful_submission(env, source.clone());

    PriceSubmittedEvent {
        asset: asset.clone(),
        source: source.clone(),
        price,
        timestamp,
    }
    .publish(env);

    if !maybe_aggregate_after_submission(env, &asset, current_ledger) {
        return;
    }
    aggregate_asset(env, &asset, current_ledger, decimals);
}

// =============================================================================
// simulate_aggregation — pure computation, no storage writes
// =============================================================================

/// Simulates what the aggregate price WOULD be for `asset` given a set of
/// hypothetical (source, price) pairs, without writing anything to storage.
///
/// Applies the same aggregation method (median / mean / trimmed-mean) that is
/// currently configured.  The caller can use this to preview the expected
/// aggregate before committing a real submission.
///
/// # Arguments
/// * `env`                 - Soroban execution environment.
/// * `asset`               - Asset to simulate (must be registered).
/// * `hypothetical_prices` - Vec of `(source_address, price)` pairs.
///
/// # Returns
/// The simulated aggregate price, or `None` if fewer sources than
/// `min_sources_required` are supplied.
pub fn simulate_aggregation(
    env: &Env,
    asset: Address,
    hypothetical_prices: Vec<(Address, i128)>,
) -> Option<i128> {
    check_registered_asset(env, &asset);

    let min_required = get_min_sources_required(env);
    let mut prices: Vec<i128> = Vec::new(env);

    for i in 0..hypothetical_prices.len() {
        let (_, price) = hypothetical_prices.get_unchecked(i);
        if price > 0 {
            prices.push_back(price);
        }
    }

    if prices.len() < min_required {
        return None;
    }

    let method = get_aggregation_method(env);
    let result = match method {
        0 => compute_median(&prices),
        1 => compute_mean(&prices),
        2 => compute_trimmed_mean(&prices, 10),
        _ => compute_median(&prices),
    };

    Some(result)
}

// =============================================================================
// submit_price_merkle — batch submission with on-chain merkle proof verification
// =============================================================================

/// A single leaf in a merkle batch: one source's price for one asset.
#[derive(Clone)]
#[soroban_sdk::contracttype]
pub struct MerkleLeaf {
    pub source: Address,
    pub asset: Address,
    pub price: i128,
    pub timestamp: u64,
}

/// A merkle proof for one leaf: the sibling hashes from leaf to root.
#[derive(Clone)]
#[soroban_sdk::contracttype]
pub struct MerkleProof {
    /// The leaf data this proof covers.
    pub leaf: MerkleLeaf,
    /// Sibling hashes from leaf level up to (but not including) the root.
    pub siblings: Vec<soroban_sdk::BytesN<32>>,
    /// Bit-vector: bit `i` is 1 if the sibling at level `i` is on the LEFT.
    pub left_bitmap: u32,
}

/// Hashes a `MerkleLeaf` to a 32-byte digest using the Soroban SHA-256 host function.
///
/// Pre-image: `price` (16 bytes LE) || `timestamp` (8 bytes LE).
fn hash_leaf(env: &Env, leaf: &MerkleLeaf) -> soroban_sdk::BytesN<32> {
    let mut data = soroban_sdk::Bytes::new(env);
    data.append(&soroban_sdk::Bytes::from_slice(
        env,
        &leaf.price.to_le_bytes(),
    ));
    data.append(&soroban_sdk::Bytes::from_slice(
        env,
        &leaf.timestamp.to_le_bytes(),
    ));
    env.crypto().sha256(&data).into()
}

/// Hashes two 32-byte nodes together to produce the parent node hash.
fn hash_pair(
    env: &Env,
    left: &soroban_sdk::BytesN<32>,
    right: &soroban_sdk::BytesN<32>,
) -> soroban_sdk::BytesN<32> {
    let mut data = soroban_sdk::Bytes::new(env);
    data.append(&soroban_sdk::Bytes::from_slice(
        env,
        left.to_array().as_ref(),
    ));
    data.append(&soroban_sdk::Bytes::from_slice(
        env,
        right.to_array().as_ref(),
    ));
    env.crypto().sha256(&data).into()
}

/// Verifies a merkle proof and returns `true` if the proof is valid for `root`.
fn verify_proof(env: &Env, root: &soroban_sdk::BytesN<32>, proof: &MerkleProof) -> bool {
    let mut current = hash_leaf(env, &proof.leaf);
    for i in 0..proof.siblings.len() {
        let sibling = proof.siblings.get_unchecked(i);
        let left_bit = (proof.left_bitmap >> i) & 1;
        current = if left_bit == 1 {
            hash_pair(env, &sibling, &current)
        } else {
            hash_pair(env, &current, &sibling)
        };
    }
    current == *root
}

/// Submits a batch of prices verified against a merkle root in a single transaction.
///
/// The caller (source) provides:
/// 1. A 32-byte merkle `root` that was computed off-chain over all leaf data.
/// 2. An ordered list of `MerkleProof` entries, each covering one (source, asset, price, timestamp).
///
/// The contract verifies every proof against the root before accepting any
/// submission, then stores and aggregates all valid prices atomically.
///
/// This dramatically reduces calldata cost for multi-source submissions because
/// only the proofs—not all raw price data—need to be transmitted per source.
///
/// # Arguments
/// * `env`    - Soroban execution environment.
/// * `source` - The caller who signs the transaction.
/// * `root`   - 32-byte merkle root computed over all leaves in this batch.
/// * `proofs` - Individual merkle proofs, one per price submission.
pub fn submit_price_merkle(
    env: &Env,
    source: Address,
    root: soroban_sdk::BytesN<32>,
    proofs: Vec<MerkleProof>,
) {
    check_not_paused(env);
    source.require_auth();
    check_source(env, &source);

    if crate::sources::is_source_suspended(env, source.clone()) {
        panic_with_error!(env, ErrorCode::NotAuthorized);
    }

    let decimals = get_decimals(env);
    let ledger_time = env.ledger().timestamp();
    let threshold = get_timestamp_threshold(env);
    let current_ledger = env.ledger().sequence();

    // Phase 1: verify all proofs and validate each leaf — atomicity guaranteed.
    for i in 0..proofs.len() {
        let proof = proofs.get_unchecked(i);
        if !verify_proof(env, &root, &proof) {
            panic_with_error!(env, ErrorCode::InvalidConfiguration);
        }
        check_registered_asset(env, &proof.leaf.asset);
        check_source_asset(env, &proof.leaf.source, &proof.leaf.asset);
        if proof.leaf.price <= 0 {
            panic_with_error!(env, ErrorCode::InvalidPrice);
        }
        // #1046: normalise to the resolution grid and enforce the timestamp window.
        if validate_submission_timestamp(env, proof.leaf.timestamp)
            > ledger_time.saturating_add(threshold)
        {
            panic_with_error!(env, ErrorCode::InvalidTimestamp);
        }
    }

    // Phase 2: store all submissions (batch storage writes, single loop).
    let mut assets_to_aggregate: Vec<Address> = Vec::new(env);
    for i in 0..proofs.len() {
        let proof = proofs.get_unchecked(i);
        let leaf = proof.leaf;
        // #1046: store the resolution-aligned timestamp.
        let timestamp = validate_submission_timestamp(env, leaf.timestamp);
        let entry = PriceEntry {
            price: leaf.price,
            timestamp,
            source: leaf.source.clone(),
            decimals,
            last_updated: current_ledger,
            ledger_timestamp: ledger_time,
            volume: None,
        };
        env.storage().persistent().set(
            &DataKey::Submission(leaf.asset.clone(), leaf.source.clone()),
            &entry,
        );
        PriceSubmittedEvent {
            asset: leaf.asset.clone(),
            source: leaf.source.clone(),
            price: leaf.price,
            timestamp,
        }
        .publish(env);
        assets_to_aggregate.push_back(leaf.asset);
    }

    // Phase 3: aggregate each unique asset once.
    for i in 0..assets_to_aggregate.len() {
        let asset = assets_to_aggregate.get_unchecked(i);
        aggregate_asset(env, &asset, current_ledger, decimals);
    }
}

// =============================================================================
// #292 — Standalone Commit-Reveal Mode & Slashing
// =============================================================================

/// Sets the global flag to enable standalone commit-reveal mode.
/// When enabled, direct submissions are rejected and sources must commit/reveal.
pub fn set_commit_reveal_enabled(env: &Env, enabled: bool) {
    let admin = get_admin(env);
    admin.require_auth();
    crate::feature_flags::mark(env, crate::feature_flags::COMMIT_REVEAL);
    env.storage()
        .persistent()
        .set(&DataKey::CommitRevealEnabled, &enabled);
}

/// Returns whether standalone commit-reveal mode is enabled.
pub fn get_commit_reveal_enabled(env: &Env) -> bool {
    if !crate::feature_flags::on(env, crate::feature_flags::COMMIT_REVEAL) {
        return false;
    }
    env.storage()
        .persistent()
        .get(&DataKey::CommitRevealEnabled)
        .unwrap_or(false)
}

/// Sets the slash amount applied to sources who commit but do not reveal.
pub fn set_commit_reveal_slash_amount(env: &Env, amount: i128) {
    let admin = get_admin(env);
    admin.require_auth();
    env.storage()
        .persistent()
        .set(&DataKey::CommitRevealSlashAmount, &amount);
}

/// Returns the configured slash amount for non-revealing sources.
pub fn get_commit_reveal_slash_amount(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::CommitRevealSlashAmount)
        .unwrap_or(0)
}

/// Permissionless keeper endpoint: slashes a source that committed but failed
/// to reveal for the given round. Must be called after the reveal window expires.
pub fn slash_expired_commits(env: &Env, asset: Address, source: Address, round_ledger: u32) {
    let current_ledger = env.ledger().sequence();
    let commit_window = get_commit_window(env);
    let reveal_window = get_reveal_window(env);
    let reveal_end = round_ledger + commit_window + reveal_window;

    if current_ledger < reveal_end {
        panic_with_error!(env, ErrorCode::CommitExpired);
    }

    let commit_key = DataKey::PriceCommit(asset.clone(), source.clone(), round_ledger);
    let commit: crate::types::PriceCommit = env
        .storage()
        .temporary()
        .get(&commit_key)
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::CommitNotFound));

    if commit.revealed {
        panic_with_error!(env, ErrorCode::CommitExpired);
    }

    let slash_amount = read_commit_reveal_slash_amount(env);
    if slash_amount <= 0 {
        panic_with_error!(env, ErrorCode::SlashFailed);
    }

    // Slash from the source's deposited bond.
    let bond_key = DataKey::SourceBond(source.clone());
    let current_bond: i128 = env.storage().persistent().get(&bond_key).unwrap_or(0);

    let actual_slash = current_bond.min(slash_amount);
    if actual_slash <= 0 {
        panic_with_error!(env, ErrorCode::SlashFailed);
    }

    let remaining = current_bond.saturating_sub(actual_slash);
    env.storage().persistent().set(&bond_key, &remaining);
    env.storage()
        .persistent()
        .extend_ttl(&bond_key, LEDGER_THRESHOLD, LEDGER_BUMP);

    let treasury_key = DataKey::TreasuryBalance;
    let treasury: i128 = env.storage().persistent().get(&treasury_key).unwrap_or(0);
    env.storage()
        .persistent()
        .set(&treasury_key, &treasury.saturating_add(actual_slash));
    env.storage()
        .persistent()
        .extend_ttl(&treasury_key, LEDGER_THRESHOLD, LEDGER_BUMP);

    env.storage().temporary().remove(&commit_key);

    crate::events::SourceSlashedEvent {
        source: source.clone(),
        slash_amount: actual_slash,
        remaining_stake: remaining,
        slash_percent: 0,
    }
    .publish(env);

    crate::events::CommitWithheldEvent {
        asset,
        source,
        round_ledger,
        slashed_amount: actual_slash,
    }
    .publish(env);
}
