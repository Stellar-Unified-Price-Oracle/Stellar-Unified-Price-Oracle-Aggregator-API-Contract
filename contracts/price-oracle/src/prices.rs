use soroban_sdk::{panic_with_error, Address, Bytes, BytesN, Env, String, Vec};

use crate::admin::{
    get_aggregation_cooldown, get_aggregation_method, get_asset_resolution, get_decimals,
    get_max_aggregation_sources, get_max_events_per_call, get_max_history_length,
    get_max_history_per_asset, get_min_sources_required, get_min_submission_interval,
    get_timestamp_threshold,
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
/// Normalises `timestamp` down to the oracle resolution grid (a no-op when the
/// resolution is `0`), then rejects timestamps that are too far in the future
/// (beyond the configured timestamp threshold) or too far in the past (older
/// than the threshold relative to ledger time).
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

        if timestamp > ledger_time.saturating_add(threshold) {
            crate::sources::record_invalid_submission(env, source.clone());
            panic_with_error!(env, ErrorCode::InvalidTimestamp);
        }
    }

    // All valid — store submissions and trigger aggregation.
    for i in 0..asset_prices.len() {
        let (asset, price, timestamp) = asset_prices.get_unchecked(i);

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
        let mut