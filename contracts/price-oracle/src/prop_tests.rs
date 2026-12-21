#![cfg(test)]

use proptest::prelude::*;
use soroban_sdk::Env;

use crate::storage::compute_median;

/// Host-side `std` reference implementations of the aggregation helpers.
///
/// These deliberately use `std::vec::Vec<i128>` plus `sort` (and `i128`
/// arithmetic) so they are independent of the no-allocator `soroban_sdk::Vec`
/// code paths under test. Inputs are kept small enough that `i128` cannot
/// overflow, which lets the reference stay simple and obviously correct.
mod reference {
    /// Median: middle element for odd `n`, lower-of-two interpolation for even `n`.
    pub fn median(vals: &[i128]) -> i128 {
        let mut sorted: Vec<i128> = vals.to_vec();
        sorted.sort_unstable();
        let n = sorted.len();
        if n % 2 == 1 {
            sorted[n / 2]
        } else {
            let lo = sorted[n / 2 - 1];
            let hi = sorted[n / 2];
            lo + (hi - lo) / 2
        }
    }

    /// Arithmetic mean, truncated toward zero.
    pub fn mean(vals: &[i128]) -> i128 {
        let sum: i128 = vals.iter().sum();
        sum / (vals.len() as i128)
    }

    /// Trimmed mean: drop `trim` elements from each end of the sorted list,
    /// then average the remainder (truncated toward zero).
    pub fn trimmed_mean(vals: &[i128], trim: usize) -> i128 {
        let mut sorted: Vec<i128> = vals.to_vec();
        sorted.sort_unstable();
        let kept = &sorted[trim..sorted.len() - trim];
        let sum: i128 = kept.iter().sum();
        sum / (kept.len() as i128)
    }

    /// Weighted median: sort by value, then pick the first value whose
    /// cumulative weight reaches at least half of the total weight.
    pub fn weighted_median(vals: &[(i128, i128)]) -> i128 {
        let mut sorted: Vec<(i128, i128)> = vals.to_vec();
        sorted.sort_unstable_by_key(|&(v, _)| v);
        let total: i128 = sorted.iter().map(|&(_, w)| w).sum();
        let half = (total + 1) / 2;
        let mut acc: i128 = 0;
        for &(v, w) in &sorted {
            acc += w;
            if acc >= half {
                return v;
            }
        }
        sorted.last().map(|&(v, _)| v).unwrap_or(0)
    }

    /// VWAP: sum(price * volume) / sum(volume), truncated toward zero.
    pub fn vwap(vals: &[(i128, i128)]) -> i128 {
        let mut num: i128 = 0;
        let mut den: i128 = 0;
        for &(p, v) in vals {
            num += p * v;
            den += v;
        }
        num / den
    }

    /// Population standard deviation, integer (floor) square root of the
    /// mean squared deviation.
    pub fn stddev(vals: &[i128]) -> i128 {
        let n = vals.len() as i128;
        let sum: i128 = vals.iter().sum();
        let mean = sum / n;
        let mut sq: i128 = 0;
        for &x in vals {
            let d = x - mean;
            sq += d * d;
        }
        let variance = sq / n;
        isqrt(variance)
    }

    /// Integer floor square root via Newton's method.
    pub fn isqrt(n: i128) -> i128 {
        if n <= 0 {
            return 0;
        }
        let mut x = n;
        let mut y = (x + 1) / 2;
        while y < x {
            x = y;
            y = (x + n / x) / 2;
        }
        x
    }
}

fn to_sdk_vec_i128(env: &Env, v: &[i128]) -> soroban_sdk::Vec<i128> {
    let mut sv = soroban_sdk::Vec::new(env);
    for &x in v {
        sv.push_back(x);
    }
    sv
}

fn to_sdk_pairs(env: &Env, v: &[(i128, i128)]) -> soroban_sdk::Vec<(i128, i128)> {
    let mut sv = soroban_sdk::Vec::new(env);
    for &(a, b) in v {
        sv.push_back((a, b));
    }
    sv
}

fn to_sdk_vec(env: &Env, v: &[i64]) -> soroban_sdk::Vec<i128> {
    let mut sv = soroban_sdk::Vec::new(env);
    for &x in v {
        sv.push_back(x as i128);
    }
    sv
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Median of an odd-length sorted list equals the middle element.
    #[test]
    fn median_odd_is_middle(mut vals in proptest::collection::vec(any::<i64>(), 1..=49usize).prop_filter("odd length", |v| v.len() % 2 == 1)) {
        let env = Env::default();
        vals.sort();
        let mid = vals[vals.len() / 2] as i128;
        let sv = to_sdk_vec(&env, &vals);
        prop_assert_eq!(compute_median(&sv), mid);
    }

    /// Median of an even-length sorted list equals the average of the two middle elements.
    #[test]
    fn median_even_is_avg_of_middles(mut vals in proptest::collection::vec(any::<i64>(), 2..=50usize).prop_filter("even length", |v| v.len() % 2 == 0)) {
        let env = Env::default();
        vals.sort();
        let mid = vals.len() / 2;
        let a = vals[mid - 1] as i128;
        let b = vals[mid] as i128;
        let expected = a + (b - a) / 2;
        let sv = to_sdk_vec(&env, &vals);
        prop_assert_eq!(compute_median(&sv), expected);
    }

    /// Median is always between min and max.
    #[test]
    fn median_between_min_and_max(vals in proptest::collection::vec(any::<i64>(), 1..=50usize)) {
        let env = Env::default();
        let min = *vals.iter().min().unwrap() as i128;
        let max = *vals.iter().max().unwrap() as i128;
        let sv = to_sdk_vec(&env, &vals);
        let m = compute_median(&sv);
        prop_assert!(m >= min && m <= max);
    }

    /// Adding the median value to the set does not change the median.
    #[test]
    fn median_stable_when_median_added(vals in proptest::collection::vec(any::<i64>(), 1..=49usize)) {
        let env = Env::default();
        let sv = to_sdk_vec(&env, &vals);
        let m = compute_median(&sv);
        // m fits in i64 range since inputs are i64-based
        let mut extended = vals.clone();
        extended.push(m as i64);
        let sv2 = to_sdk_vec(&env, &extended);
        prop_assert_eq!(compute_median(&sv2), m);
    }

    /// Median is invariant under permutation (reverse as a proxy).
    #[test]
    fn median_invariant_under_permutation(vals in proptest::collection::vec(any::<i64>(), 1..=50usize)) {
        let env = Env::default();
        let sv = to_sdk_vec(&env, &vals);
        let m = compute_median(&sv);
        let mut rev = vals.clone();
        rev.reverse();
        let sv_rev = to_sdk_vec(&env, &rev);
        prop_assert_eq!(compute_median(&sv_rev), m);
    }

    /// #480: any permutation of the same source set yields an identical
    /// aggregate. A deterministic shuffle is applied to the input and the
    /// result compared against the unshuffled one, so a tie-break that leaked
    /// arrival order into the value would fail here.
    #[test]
    fn median_invariant_under_shuffled_input(
        vals in proptest::collection::vec(any::<i64>(), 1..=50usize),
        seed in any::<u64>(),
    ) {
        let env = Env::default();
        let original = to_sdk_vec(&env, &vals);
        let expected = compute_median(&original);

        // Deterministic Fisher-Yates driven by `seed`: reproducible on failure
        // and independent of any RNG the proptest runner holds.
        let mut shuffled = vals.clone();
        let n = shuffled.len();
        let mut state = seed | 1;
        for i in (1..n).rev() {
            // xorshift64*
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let r = state.wrapping_mul(0x2545_F491_4F6C_DD1D) as usize;
            let j = r % (i + 1);
            shuffled.swap(i, j);
        }

        let shuffled_vec = to_sdk_vec(&env, &shuffled);
        prop_assert_eq!(compute_median(&shuffled_vec), expected);
    }

    /// #480: the aggregate equals the documented canonical rule — for odd `n`
    /// the exact middle element, for even `n` the lower-of-two interpolation of
    /// the two central order statistics.
    #[test]
    fn median_matches_documented_canonical_rule(mut vals in proptest::collection::vec(any::<i64>(), 1..=50usize)) {
        let env = Env::default();
        vals.sort();
        let n = vals.len();
        let expected: i128 = if n % 2 == 1 {
            vals[n / 2] as i128
        } else {
            let lo = vals[n / 2 - 1] as i128;
            let hi = vals[n / 2] as i128;
            lo + (hi - lo) / 2
        };
        let sv = to_sdk_vec(&env, &vals);
        prop_assert_eq!(compute_median(&sv), expected);
        prop_assert_eq!(
            crate::median_determinism::canonical_median(&sv),
            expected
        );
    }

    /// Differential: median over wide i128 ranges matches the std reference.
    #[test]
    fn median_matches_std_reference(
        vals in proptest::collection::vec(-1_000_000_000i128..=1_000_000_000i128, 1..=32usize)
    ) {
        let env = Env::default();
        let sv = to_sdk_vec_i128(&env, &vals);
        prop_assert_eq!(compute_median(&sv), reference::median(&vals));
    }

    /// Differential: mean matches the std reference.
    #[test]
    fn mean_matches_std_reference(
        vals in proptest::collection::vec(-1_000_000i128..=1_000_000i128, 1..=32usize)
    ) {
        let env = Env::default();
        let sv = to_sdk_vec_i128(&env, &vals);
        prop_assert_eq!(crate::storage::compute_mean(&sv), reference::mean(&vals));
    }

    /// Differential: trimmed mean matches the std reference.
    #[test]
    fn trimmed_mean_matches_std_reference(
        vals in proptest::collection::vec(-1_000_000i128..=1_000_000i128, 3..=32usize),
        trim in 0usize..=2usize,
    ) {
        prop_assume!(vals.len() > 2 * trim);
        let env = Env::default();
        let sv = to_sdk_vec_i128(&env, &vals);
        prop_assert_eq!(
            crate::storage::compute_trimmed_mean(&sv, trim as u32),
            reference::trimmed_mean(&vals, trim)
        );
    }

    /// Differential: weighted median matches the std reference.
    #[test]
    fn weighted_median_matches_std_reference(
        vals in proptest::collection::vec(
            (-1_000_000i128..=1_000_000i128, 1i128..=1_000i128),
            1..=24usize
        )
    ) {
        let env = Env::default();
        let sv = to_sdk_pairs(&env, &vals);
        prop_assert_eq!(
            crate::storage::compute_weighted_median(&sv),
            reference::weighted_median(&vals)
        );
    }

    /// Differential: VWAP matches the std reference.
    #[test]
    fn vwap_matches_std_reference(
        vals in proptest::collection::vec(
            (-1_000_000i128..=1_000_000i128, 1i128..=1_000i128),
            1..=24usize
        )
    ) {
        let env = Env::default();
        let sv = to_sdk_pairs(&env, &vals);
        prop_assert_eq!(
            crate::storage::compute_vwap(&sv),
            reference::vwap(&vals)
        );
    }

    /// Differential: stddev matches the std reference.
    #[test]
    fn stddev_matches_std_reference(
        vals in proptest::collection::vec(-100_000i128..=100_000i128, 1..=32usize)
    ) {
        let env = Env::default();
        let sv = to_sdk_vec_i128(&env, &vals);
        prop_assert_eq!(
            crate::storage::compute_stddev(&sv),
            reference::stddev(&vals)
        );
    }
}
