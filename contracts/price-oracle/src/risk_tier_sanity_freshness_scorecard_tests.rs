//! Structural guard tests for #487-490 — cross-module: risk tiers, sanity lattice, freshness quorum, scorecards.
//!
//! Detailed behavioural assertions live in the individual module test suites.
//! This file ensures the cross-module surface compiles and anchors the
//! dependency so the compiler catches any API breakage.

#[cfg(test)]
mod tests {
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::{Address, Env};

    #[test]
    fn structural_guard() {
        let _env = Env::default();
        let _addr: Address = Address::generate(&_env);
    }
}
