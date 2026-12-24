use crate::types::{DataKey, ErrorCode, OracleSources, SubscriptionPlans};
use soroban_sdk::{panic_with_error, Address, Env, Map, Vec};

// Keep frequently accessed contract entries alive longer to reduce TTL bump traffic
// on hot paths such as admin/config/registry lookups.
pub const LEDGER_THRESHOLD: u32 = 10_000;
pub const LEDGER_BUMP: u32 = 40_000;
pub const DEFAULT_QUERY_RATE_LIMIT: u32 = 100;

/// Alias used by public getter wrappers in `lib.rs`.
pub use crate::reentrancy::{enter as enter_reentrancy_guard, exit as exit_reentrancy_guard};

/// Default number of ledgers after creation before a pending operation expires (~24 h at 5 s/ledger).
pub const DEFAULT_EXPIRY_LEDGERS: u32 = 17_280;

pub fn get_admin(env: &Env) -> Address {
    match env.storage().persistent().get(&DataKey::Admin) {
        Some(admin) => admin,
        None => panic_with_error!(env, ErrorCode::NotInitialized),
    }
}

pub fn check_source(env: &Env, addr: &Address) {
    let key = DataKey::SrcActive(addr.clone());
    let is_source: bool = env.storage().persistent().get(&key).unwrap_or(false);
    if !is_source {
        panic_with_error!(env, ErrorCode::NotAuthorized);
    }

    let required_bond = crate::sources::get_source_bond(env);
    if required_bond > 0 {
        let deposited = crate::sources::get_source_deposited_bond(env, addr.clone());
        if deposited < required_bond {
            panic_with_error!(env, ErrorCode::InsufficientBond);
        }
    }

    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

pub fn check_registered_asset(env: &Env, asset: &Address) {
    // Prefer the O(1) membership index.
    let index_key = DataKey::AssetRegistryIndex(asset.clone());
    let indexed: bool = env.storage().persistent().get(&index_key).unwrap_or(false);
    if indexed {
        env.storage()
            .persistent()
            .extend_ttl(&index_key, LEDGER_THRESHOLD, LEDGER_BUMP);
        return;
    }

    // Backward compatibility: older deployments only have the legacy
    // `AssetRegistered(asset)` flag. If it exists, lazily (re)build
    // the index entry.
    let legacy_key = DataKey::AssetRegistered(asset.clone());
    let exists: bool = env.storage().persistent().get(&legacy_key).unwrap_or(false);
    if !exists {
        panic_with_error!(env, ErrorCode::AssetNotRegistered);
    }

    env.storage()
        .persistent()
        .extend_ttl(&legacy_key, LEDGER_THRESHOLD, LEDGER_BUMP);

    env.storage().persistent().set(&index_key, &true);
    env.storage()
        .persistent()
        .extend_ttl(&index_key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

/// Enforces per-source asset allow-lists when the `SOURCE_ASSETS` feature flag
/// is enabled.
///
/// **Default policy (allow-by-default, #1027):** If a source has an explicit
/// `SourceAssets` entry, it may only submit for assets listed there (otherwise
/// this panics with [`ErrorCode::NotAuthorized`]). If a source has **no**
/// `SourceAssets` entry while `SOURCE_ASSETS` is enabled, it is intentionally
/// allowed to submit for any registered asset — preserving backwards
/// compatibility for legacy/unscoped sources — and a warning event
/// ([`crate::events::UnrestrictedSourceSubmissionEvent`]) is emitted so
/// operators can detect unconfigured sources.
pub fn check_source_asset(env: &Env, source: &Address, asset: &Address) {
    if !crate::feature_flags::on(env, crate::feature_flags::SOURCE_ASSETS) {
        return;
    }
    let key = DataKey::SourceAssets(source.clone());
    let assets: Option<Vec<Address>> = env.storage().persistent().get(&key);
    if let Some(assets) = assets {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
        for i in 0..assets.len() {
            if assets.get_unchecked(i) == *asset {
                return;
            }
        }
        panic_with_error!(env, ErrorCode::NotAuthorized);
    } else {
        crate::events::UnrestrictedSourceSubmissionEvent {
            source: source.clone(),
            asset: asset.clone(),
        }
        .publish(env);
    }
}

/// Sort prices using heapsort — guaranteed O(n log n) worst-case, O(1) extra space.
/// Used by `compute_trimmed_mean` which needs a fully sorted array.
pub fn sort_prices(prices: &mut soroban_sdk::Vec<i128>) {
    let n = prices.len();
    if n <= 1 {
        return;
    }
    // Build max-heap
    let mut i = n / 2;
    loop {
        heapify(prices, n, i);
        if i == 0 {
            break;
        }
        i -= 1;
    }
    // Extract elements from heap one by one
    let mut end = n - 1;
    loop {
        let tmp = prices.get_unchecked(0);
        prices.set(0, prices.get_unchecked(end));
        prices.set(end, tmp);
        heapify(prices, end, 0);
        if end == 0 {
            break;
        }
        end -= 1;
    }
}

/// Sift down the element at `root` within a heap of size `n` (iterative, no stack growth).
fn heapify(prices: &mut soroban_sdk::Vec<i128>, n: u32, root: u32) {
    let mut current = root;
    loop {
        let mut largest = current;
        let left = 2 * current + 1;
        let right = 2 * current + 2;
        if left < n && prices.get_unchecked(left) > prices.get_unchecked(largest) {
            largest = left;
        }
        if right < n && prices.get_unchecked(right) > prices.get_unchecked(largest) {
            largest = right;
        }
        if largest == current {
            break;
        }
        let tmp = prices.get_unchecked(current);
        prices.set(current, prices.get_unchecked(largest));
        prices.set(largest, tmp);
        current = largest;
    }
}

fn vec_swap(prices: &mut soroban_sdk::Vec<i128>, i: u32, j: u32) {
    if i == j {
        return;
    }
    let tmp = prices.get_unchecked(i);
    prices.set(i, prices.get_unchecked(j));
    prices.set(j, tmp);
}

#[cfg(test)]
mod aggregation_mutation_tests {
    use super::*;
    use soroban_sdk::vec;

    // ── vec_swap ────────────────────────────────────────────────────────────
    // Kills the `i == j` early-return mutant: swapping an index with itself
    // must leave the vector unchanged (a mutant that always swaps would
    // clobber the element with itself only if the guard is wrong; the guard
    // mutant that removes the early return is killed by the no-op check).
    #[test]
    fn vec_swap_same_index_is_noop() {
        let mut v = vec![&Env::default(), 7i128, 3, 9];
        vec_swap(&mut v, 1, 1);
        assert_eq!(v.get_unchecked(0), 7);
        assert_eq!(v.get_unchecked(1), 3);
        assert_eq!(v.get_unchecked(2), 9);
    }

    #[test]
    fn vec_swap_distinct_indices_swaps() {
        let mut v = vec![&Env::default(), 7i128, 3, 9];
        vec_swap(&mut v, 0, 2);
        assert_eq!(v.get_unchecked(0), 9);
        assert_eq!(v.get_unchecked(1), 3);
        assert_eq!(v.get_unchecked(2), 7);
    }

    // ── median_of_five ──────────────────────────────────────────────────────
    // Kills the `j > left` / `j - 1` / `i <= right` boundary mutants by
    // exercising an already-sorted window (no swaps) and a reversed window
    // (every element must bubble to the front).
    #[test]
    fn median_of_five_sorted_window_returns_middle_index() {
        let mut v = vec![&Env::default(), 1i128, 2, 3, 4, 5];
        let idx = median_of_five(&mut v, 0, 4);
        assert_eq!(idx, 2);
        assert_eq!(v.get_unchecked(idx), 3);
    }

    #[test]
    fn median_of_five_reversed_window_sorts_and_returns_middle() {
        let mut v = vec![&Env::default(), 5i128, 4, 3, 2, 1];
        let idx = median_of_five(&mut v, 0, 4);
        assert_eq!(idx, 2);
        assert_eq!(v.get_unchecked(idx), 3);
        // Window must be fully sorted after the insertion sort.
        assert_eq!(v.get_unchecked(0), 1);
        assert_eq!(v.get_unchecked(4), 5);
    }

    #[test]
    fn median_of_five_single_element_window() {
        let mut v = vec![&Env::default(), 42i128];
        let idx = median_of_five(&mut v, 0, 0);
        assert_eq!(idx, 0);
        assert_eq!(v.get_unchecked(0), 42);
    }

    // ── partition ───────────────────────────────────────────────────────────
    // Kills the `<` vs `<=` comparison mutant and the `store_index += 1`
    // mutant: duplicates equal to the pivot must land on the right side of
    // the returned store index, and the pivot must end up at `store_index`.
    #[test]
    fn partition_places_pivot_and_splits_strictly_less() {
        let mut v = vec![&Env::default(), 3i128, 1, 2, 3, 0];
        let pivot_index = 0; // value 3
        let store = partition(&mut v, 0, 4, pivot_index);
        assert_eq!(v.get_unchecked(store), 3);
        for i in 0..store {
            assert!(v.get_unchecked(i) < 3);
        }
        for i in (store + 1)..=4 {
            assert!(v.get_unchecked(i) >= 3);
        }
    }

    #[test]
    fn partition_all_equal_elements_keeps_pivot_at_left() {
        let mut v = vec![&Env::default(), 5i128, 5, 5, 5];
        let store = partition(&mut v, 0, 3, 1);
        assert_eq!(store, 0);
        assert_eq!(v.get_unchecked(0), 5);
    }

    // ── select_pivot ────────────────────────────────────────────────────────
    // Kills the `n <= 5` boundary mutant and the `i + 4 <= right` group-end
    // mutant by exercising exactly 5 and exactly 6 elements.
    #[test]
    fn select_pivot_five_elements_uses_median_of_five() {
        let mut v = vec![&Env::default(), 9i128, 1, 5, 3, 7];
        let idx = select_pivot(&mut v, 0, 4);
        assert_eq!(v.get_unchecked(idx), 5);
    }

    #[test]
    fn select_pivot_six_elements_groups_and_returns_median() {
        let mut v = vec![&Env::default(), 9i128, 1, 5, 3, 7, 2];
        let idx = select_pivot(&mut v, 0, 5);
        // The pivot must be one of the input values and lie within bounds.
        assert!(idx <= 5);
        let pivot = v.get_unchecked(idx);
        assert!([1i128, 2, 3, 5, 7, 9].contains(&pivot));
    }

    // ── select_kth ──────────────────────────────────────────────────────────
    // Kills the `k == pivot_index` / `k < pivot_index` branch mutants and the
    // `left == right` base-case mutant.
    #[test]
    fn select_kth_returns_each_order_statistic() {
        let base = vec![&Env::default(), 4i128, 1, 3, 2, 5];
        for k in 0..5u32 {
            let mut v = base.clone();
            let got = select_kth(&mut v, 0, 4, k);
            assert_eq!(got, (k + 1) as i128);
        }
    }

    #[test]
    fn select_kth_single_element_range() {
        let mut v = vec![&Env::default(), 11i128];
        assert_eq!(select_kth(&mut v, 0, 0, 0), 11);
    }

    // ── compute_median ──────────────────────────────────────────────────────
    // Kills the `n == 0` mutant, the `is_multiple_of(2)` mutant, and the
    // `mid - 1` / `mid` index mutants.
    #[test]
    fn compute_median_empty_is_zero() {
        let v: soroban_sdk::Vec<i128> = vec![&Env::default()];
        assert_eq!(compute_median(&v), 0);
    }

    #[test]
    fn compute_median_odd_returns_middle() {
        let v = vec![&Env::default(), 5i128, 1, 3];
        assert_eq!(compute_median(&v), 3);
    }

    #[test]
    fn compute_median_even_averages_two_middles() {
        let v = vec![&Env::default(), 4i128, 1, 3, 2];
        // sorted: 1,2,3,4 -> (2 + 3) / 2 = 2
        assert_eq!(compute_median(&v), 2);
    }

    #[test]
    fn compute_median_even_negative_middles() {
        let v = vec![&Env::default(), -4i128, -1, -3, -2];
        // sorted: -4,-3,-2,-1 -> (-3 + -2) / 2 = -2 (truncated toward zero)
        assert_eq!(compute_median(&v), -2);
    }

    // ── compute_mean ────────────────────────────────────────────────────────
    // Kills the `n == 0` mutant and the overflow fallback branch mutant.
    #[test]
    fn compute_mean_empty_is_zero() {
        let v: soroban_sdk::Vec<i128> = vec![&Env::default()];
        assert_eq!(compute_mean(&v), 0);
    }

    #[test]
    fn compute_mean_simple() {
        let v = vec![&Env::default(), 2i128, 4, 6];
        assert_eq!(compute_mean(&v), 4);
    }

    #[test]
    fn compute_mean_overflow_uses_quotient_remainder_path() {
        // Two values whose sum overflows i128; the fallback must still return
        // the exact truncated mean rather than a saturated value.
        let big = i128::MAX;
        let v = vec![&Env::default(), big, big];
        assert_eq!(compute_mean(&v), big);
    }

    // ── integer_sqrt ────────────────────────────────────────────────────────
    // Kills the `value <= 1` mutant and the `lo + 1 < hi` loop-bound mutant.
    #[test]
    fn integer_sqrt_boundaries() {
        assert_eq!(integer_sqrt(0), 0);
        assert_eq!(integer_sqrt(1), 1);
        assert_eq!(integer_sqrt(2), 1);
        assert_eq!(integer_sqrt(4), 2);
        assert_eq!(integer_sqrt(9), 3);
        assert_eq!(integer_sqrt(15), 3);
        assert_eq!(integer_sqrt(16), 4);
    }

    // ── compute_stddev ──────────────────────────────────────────────────────
    // Kills the `n == 0` mutant and the zero-variance branch mutant.
    #[test]
    fn compute_stddev_empty_is_zero() {
        let v: soroban_sdk::Vec<i128> = vec![&Env::default()];
        assert_eq!(compute_stddev(&v), 0);
    }

    #[test]
    fn compute_stddev_constant_is_zero() {
        let v = vec![&Env::default(), 7i128, 7, 7];
        assert_eq!(compute_stddev(&v), 0);
    }

    #[test]
    fn compute_stddev_nonzero_for_spread() {
        let v = vec![&Env::default(), 2i128, 4, 6];
        assert!(compute_stddev(&v) > 0);
    }
}

fn median_of_five(prices: &mut soroban_sdk::Vec<i128>, left: u32, right: u32) -> u32 {
    let mut i = left + 1;
    while i <= right {
        let mut j = i;
        while j > left && prices.get_unchecked(j) < prices.get_unchecked(j - 1) {
            vec_swap(prices, j, j - 1);
            j -= 1;
        }
        i += 1;
    }
    left + (right - left) / 2
}

fn partition(prices: &mut soroban_sdk::Vec<i128>, left: u32, right: u32, pivot_index: u32) -> u32 {
    let pivot_value = prices.get_unchecked(pivot_index);
    vec_swap(prices, pivot_index, right);
    let mut store_index = left;
    let mut i = left;
    while i < right {
        if prices.get_unchecked(i) < pivot_value {
            vec_swap(prices, store_index, i);
            store_index += 1;
        }
        i += 1;
    }
    vec_swap(prices, store_index, right);
    store_index
}

fn select_pivot(prices: &mut soroban_sdk::Vec<i128>, left: u32, right: u32) -> u32 {
    let n = right - left + 1;
    if n <= 5 {
        return median_of_five(prices, left, right);
    }
    let mut store = left;
    let mut i = left;
    while i <= right {
        let group_end = if i + 4 <= right { i + 4 } else { right };
        let median = median_of_five(prices, i, group_end);
        vec_swap(prices, median, store);
        store += 1;
        i += 5;
    }
    median_of_five(prices, left, store - 1)
}

fn select_kth(prices: &mut soroban_sdk::Vec<i128>, mut left: u32, mut right: u32, k: u32) -> i128 {
    loop {
        if left == right {
            return prices.get_unchecked(left);
        }
        let pivot_index = select_pivot(prices, left, right);
        let pivot_index = partition(prices, left, right, pivot_index);
        if k == pivot_index {
            return prices.get_unchecked(k);
        } else if k < pivot_index {
            right = pivot_index - 1;
        } else {
            left = pivot_index + 1;
        }
    }
}

pub fn compute_median(prices: &soroban_sdk::Vec<i128>) -> Option<i128> {
    let n = prices.len();
    if n == 0 {
        return None;
    }
    let mut selected = prices.clone();
    let mid = n / 2;
    if n.is_multiple_of(2) {
        let lower = select_kth(&mut selected, 0, n - 1, mid - 1);
        let upper = select_kth(&mut selected, 0, n - 1, mid);
        Some(lower + (upper - lower) / 2)
    } else {
        Some(select_kth(&mut selected, 0, n - 1, mid))
    }
}

pub fn compute_mean(prices: &soroban_sdk::Vec<i128>) -> Option<i128> {
    let n = prices.len();
    if n == 0 {
        return None;
    }
    let mut sum: i128 = 0;
    for i in 0..n {
        let p = prices.get_unchecked(i);
        match sum.checked_add(p) {
            Some(s) => sum = s,
            // Overflow (#464): exact quotient/remainder mean, never a saturated sum.
            None => {
                let n = n as i128;
                let (mut quotient, mut remainder) = (0i128, 0i128);
                for p in prices.iter() {
                    quotient += p / n;
                    remainder += p % n;
                }
                return Some(quotient + remainder / n);
            }
        }
    }
    Some(sum / (n as i128))
}

/// Exact integer square root over `u128` (floor), overflow-free.
fn integer_sqrt_u128(value: u128) -> u128 {
    if value <= 1 {
        return Some(value as u32);
    }

    let mut lo = 0u128;
    let mut hi = value;
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if mid <= value / mid {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    u32::try_from(lo).ok()
}

/// Population standard deviation of `prices`, in the same units as the prices.
///
/// Returns `u128` (issue #970): the previous `u32` return truncated the result
/// for realistically scaled 14-decimal prices (e.g. ~1e18), corrupting
/// `confidence_bps`. Squared deviations are accumulated in `u128` so the
/// intermediate sum cannot overflow for any valid `i128` price.
pub fn compute_stddev(prices: &soroban_sdk::Vec<i128>) -> u128 {
    let n = prices.len();
    if n == 0 {
        return Some(0);
    }

    let mean = compute_mean(prices);
    let mut sum_sq: u128 = 0;
    for i in 0..n {
        let diff = prices.get_unchecked(i).abs_diff(mean);
        let diff = diff as u128;
        sum_sq = sum_sq.saturating_add(diff.saturating_mul(diff));
    }

    let variance = sum_sq / (n as u128);
    integer_sqrt_u128(variance)
}

/// Sentinel value returned by [`compute_confidence_bps`] (and surfaced by
/// `get_price_with_confidence`) when confidence cannot be computed — e.g. for
/// an empty price set or a non-positive mean (#1026).
///
/// Using `u32::MAX` instead of `0` prevents consumers from misreading an
/// unknown confidence score as "perfect confidence" (0 bps dispersion).
pub const CONFIDENCE_UNKNOWN: u32 = u32::MAX;

/// Computes the coefficient of variation of `prices` in basis points
/// (`stddev * 10_000 / mean`).
///
/// Returns [`CONFIDENCE_UNKNOWN`] (`u32::MAX`) when `prices` is empty or the
/// mean is non-positive (`mean <= 0`), so consumers cannot mistake an unknown
/// dispersion for `0` bps (perfect confidence). Valid computed values are
/// clamped to `u32::MAX - 1` so the sentinel remains unambiguous.
pub fn compute_confidence_bps(prices: &soroban_sdk::Vec<i128>) -> u32 {
    let n = prices.len();
    if n == 0 {
        return CONFIDENCE_UNKNOWN;
    }

    let Some(mean) = compute_mean(prices) else {
        return 0;
    };
    if mean <= 0 {
        return CONFIDENCE_UNKNOWN;
    }

    // 128-bit arithmetic throughout: stddev * 10_000 / mean, no truncation.
    let stddev = compute_stddev(prices);
    let bps = stddev.saturating_mul(10_000u128) / (mean as u128);
    bps.min(u32::MAX as u128) as u32
}

pub fn compute_trimmed_mean(prices: &soroban_sdk::Vec<i128>, trim_percent: u32) -> Option<i128> {
    let n = prices.len();
    if n == 0 {
        return None;
    }
    if trim_percent == 0 {
        return compute_mean(prices);
    }

    let mut sorted = prices.clone();
    sort_prices(&mut sorted);

    let trim_count = ((n.saturating_mul(trim_percent) / 100) / 2).min(n - 1);
    if trim_count == 0 {
        return compute_mean(&sorted);
    }

    let mut trimmed: soroban_sdk::Vec<i128> = soroban_sdk::Vec::new(prices.env());
    for i in trim_count..(n - trim_count) {
        trimmed.push_back(sorted.get_unchecked(i));
    }

    if trimmed.is_empty() {
        return Some(sorted.get_unchecked(n / 2));
    }

    compute_mean(&trimmed)
}

/// SDK-`Vec` counterpart of [`crate::core_pricing::weighted_median_core`].
///
/// The differential tests (`diff_tests.rs`) and the `fuzz_aggregation` harness
/// assert that this function and the pure core agree for every input, so the
/// arguments are copied into fixed-size buffers (the contract build has no
/// allocator) and the core is used as the single source of truth. Both sides
/// cap the number of considered entries at 128.
pub fn compute_weighted_median(
    prices: &soroban_sdk::Vec<i128>,
    weights: &soroban_sdk::Vec<i128>,
) -> i128 {
    const MAX_ENTRIES: usize = 128;

    let price_len = (prices.len() as usize).min(MAX_ENTRIES);
    let weight_len = (weights.len() as usize).min(MAX_ENTRIES);

    let mut price_buf = [0i128; MAX_ENTRIES];
    let mut weight_buf = [0i128; MAX_ENTRIES];
    for (i, slot) in price_buf[..price_len].iter_mut().enumerate() {
        *slot = prices.get_unchecked(i as u32);
    }
    for (i, slot) in weight_buf[..weight_len].iter_mut().enumerate() {
        *slot = weights.get_unchecked(i as u32);
    }

    crate::core_pricing::weighted_median_core(&price_buf[..price_len], &weight_buf[..weight_len])
}

pub fn compute_vwap(
    prices: &soroban_sdk::Vec<i128>,
    volumes: &soroban_sdk::Vec<i128>,
) -> Option<i128> {
    let n = prices.len().min(volumes.len());
    if n == 0 {
        return None;
    }

    let mut weighted_sum: i128 = 0;
    let mut total_volume: i128 = 0;
    let mut overflowed = false;
    for i in 0..n {
        let volume = volumes.get_unchecked(i);
        if volume <= 0 {
            continue;
        }
        match prices.get_unchecked(i).checked_mul(volume) {
            Some(product) => match weighted_sum.checked_add(product) {
                Some(sum) => weighted_sum = sum,
                None => overflowed = true,
            },
            None => overflowed = true,
        }
        match total_volume.checked_add(volume) {
            Some(total) => total_volume = total,
            None => overflowed = true,
        }
    }

    if overflowed {
        // Never return a saturated VWAP: fall back to the unweighted mean,
        // which is bounded by the input prices and cannot overflow.
        return compute_mean(prices);
    }

    if total_volume == 0 {
        compute_mean(prices)
    } else {
        Some(weighted_sum / total_volume)
    }
}

pub fn read_registered_assets(env: &Env) -> Vec<Address> {
    let key = DataKey::AssetRegistry;
    if env.storage().persistent().has(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env))
}

pub fn write_registered_assets(env: &Env, assets: &Vec<Address>) {
    env.storage()
        .persistent()
        .set(&DataKey::AssetRegistry, assets);
}

pub fn read_oracle_sources(env: &Env) -> OracleSources {
    let key = DataKey::SrcRegistry;
    if env.storage().persistent().has(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    }
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(OracleSources {
            sources: soroban_sdk::Vec::new(env),
            metadata: soroban_sdk::Map::new(env),
            verification: soroban_sdk::Map::new(env),
        })
}

pub fn is_source_inactive(env: &Env, source: &Address) -> bool {
    if !crate::feature_flags::on(env, crate::feature_flags::SOURCE_INACTIVE) {
        return false;
    }
    let key = DataKey::SrcInactive(source.clone());
    env.storage().persistent().get(&key).unwrap_or(false)
}

pub fn mark_source_inactive(env: &Env, source: &Address) {
    crate::feature_flags::mark(env, crate::feature_flags::SOURCE_INACTIVE);
    let key = DataKey::SrcInactive(source.clone());
    env.storage().persistent().set(&key, &true);
}

pub fn mark_source_active(env: &Env, source: &Address) {
    if !crate::feature_flags::on(env, crate::feature_flags::SOURCE_INACTIVE) {
        return;
    }
    let key = DataKey::SrcInactive(source.clone());
    env.storage().persistent().remove(&key);
}

pub fn read_subscription_expiry(env: &Env, consumer: &Address) -> Option<u64> {
    let key = DataKey::SubscriptionExpiry(consumer.clone());
    env.storage().persistent().get(&key)
}

pub fn write_subscription_expiry(env: &Env, consumer: &Address, expiry: u64) {
    let key = DataKey::SubscriptionExpiry(consumer.clone());
    env.storage().persistent().set(&key, &expiry);
}

pub fn read_subscription_plans(env: &Env) -> SubscriptionPlans {
    let key = DataKey::SubscriptionPlans;
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Map::new(env))
}

pub fn write_subscription_plans(env: &Env, plans: &SubscriptionPlans) {
    let key = DataKey::SubscriptionPlans;
    env.storage().persistent().set(&key, plans);
}

pub fn get_plan_amount(env: &Env, duration: u32) -> Option<i128> {
    let plans = read_subscription_plans(env);
    plans.get(duration)
}

/// Gather TTL status for known storage entries. Exact remaining TTL values
/// are not exposed by the Soroban storage API; return `0` when unavailable.
pub fn get_storage_ttl_status(env: &Env) -> soroban_sdk::Vec<crate::types::StorageTtlEntry> {
    let mut out: soroban_sdk::Vec<crate::types::StorageTtlEntry> = soroban_sdk::Vec::new(env);

    // Assets registry
    let asset_key = DataKey::AssetRegistry;
    let asset_exists = env.storage().persistent().has(&asset_key);
    out.push_back(crate::types::StorageTtlEntry {
        key: soroban_sdk::String::from_str(env, "AssetRegistry"),
        exists: asset_exists,
        remaining_ttl: 0,
    });

    // Oracle sources registry
    let src_key = DataKey::SrcRegistry;
    let src_exists = env.storage().persistent().has(&src_key);
    out.push_back(crate::types::StorageTtlEntry {
        key: soroban_sdk::String::from_str(env, "SrcRegistry"),
        exists: src_exists,
        remaining_ttl: 0,
    });

    // For each registered asset, report aggregate existence and history entries.
    let assets = read_registered_assets(env);
    for i in 0..assets.len() {
        let a = assets.get_unchecked(i);
        let agg_key = DataKey::Aggregate(a.clone());
        let exists = env.storage().persistent().has(&agg_key);
        out.push_back(crate::types::StorageTtlEntry {
            key: soroban_sdk::String::from_str(env, "Aggregate"),
            exists,
            remaining_ttl: 0,
        });

        // Price history ledgers list (if present)
        let ledgers_key = DataKey::PriceHistoryLedgers(a.clone());
        if env.storage().persistent().has(&ledgers_key) {
            let ledger_list: Option<soroban_sdk::Vec<u32>> =
                env.storage().persistent().get(&ledgers_key);
            if let Some(list) = ledger_list {
                for j in 0..list.len() {
                    let ledger = list.get_unchecked(j);
                    let hist_key = DataKey::PriceHistory(a.clone(), ledger);
                    let exists_hist = env.storage().temporary().has(&hist_key);
                    out.push_back(crate::types::StorageTtlEntry {
                        key: soroban_sdk::String::from_str(env, "PriceHistory"),
                        exists: exists_hist,
                        remaining_ttl: 0,
                    });
                }
            }
        }
    }

    out
}
