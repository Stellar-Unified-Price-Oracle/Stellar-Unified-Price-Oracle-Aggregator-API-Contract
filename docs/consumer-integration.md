# Consumer Integration Guide: Safely Reading `lastprice`

This guide explains how another Soroban contract can safely consume the price oracle's `lastprice` endpoint. It covers:

1. Calling the oracle from a consumer contract
2. Checking staleness against the returned timestamp/ledger
3. Converting the oracle's fixed-point decimals into a usable value
4. Handling `None` / errors with sensible fallbacks

A complete, CI-tested example contract lives in [`examples/rust-consumer`](../examples/rust-consumer). The source is reproduced below so this guide and the example stay in sync — if you change one, change the other.

---

## 1. Calling the oracle

The oracle exposes `lastprice(asset: Symbol) -> Option<PriceData>`. `PriceData` carries the price, the decimals used for that price, and the timestamp at which it was recorded.

A consumer contract should depend on the oracle crate (or on a thin interface crate) and invoke it via the generated client. The example uses a minimal local interface so it can be compiled and tested without pulling in the full oracle implementation:

```rust
use soroban_sdk::{contractclient, Address, Env, Symbol};

#[derive(Clone, Debug, PartialEq)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
    pub decimals: u32,
}

#[contractclient(name = "OracleClient")]
pub trait Oracle {
    fn lastprice(env: Env, asset: Symbol) -> Option<PriceData>;
}
```

> **Note:** In a real integration, import `PriceData` and the client from the oracle crate rather than redefining them. The shape above mirrors the oracle's public API.

---

## 2. Checking staleness

`lastprice` returns the timestamp at which the price was last updated. A price that is too old must not be trusted for financial decisions. Compare the returned `timestamp` against the current ledger time (`env.ledger().timestamp()`) and reject anything older than your contract's maximum acceptable age.

```rust
const MAX_STALENESS_SECS: u64 = 300; // 5 minutes

fn is_fresh(env: &Env, data: &PriceData) -> bool {
    let now = env.ledger().timestamp();
    // Guard against timestamps from the future as well as stale ones.
    data.timestamp <= now && now.saturating_sub(data.timestamp) <= MAX_STALENESS_SECS
}
```

Choose `MAX_STALENESS_SECS` based on how often the oracle is expected to update and how sensitive your use case is. A lending protocol may want a tighter window than a display-only dashboard.

---

## 3. Converting decimals

Prices are returned as an `i128` scaled by `10^decimals`. Never assume a fixed number of decimals — always read `data.decimals` and scale accordingly. To convert to a target precision (for example, 7 decimals, the Stellar convention), rescale:

```rust
fn rescale(price: i128, from_decimals: u32, to_decimals: u32) -> Option<i128> {
    if from_decimals == to_decimals {
        return Some(price);
    }
    if from_decimals < to_decimals {
        let factor = 10i128.checked_pow(to_decimals - from_decimals)?;
        price.checked_mul(factor)
    } else {
        let factor = 10i128.checked_pow(from_decimals - to_decimals)?;
        Some(price / factor)
    }
}
```

Always use checked arithmetic (`checked_mul`, `checked_pow`) so an unexpected scale cannot overflow and panic the contract.

---

## 4. Handling `None` and errors with fallbacks

`lastprice` returns `Option<PriceData>`. A `None` means the oracle has no price for that asset. Your contract should decide explicitly what to do:

- **Reject the operation** (e.g. abort a trade) when a fresh price is required.
- **Fall back** to a cached last-known-good price stored in your own contract state.
- **Use a default** only for non-critical, display-only paths.

The example below stores the last good price and falls back to it when the oracle returns `None` or a stale value, while still surfacing an error if no usable price exists at all.

---

## Full example contract

Source: [`examples/rust-consumer/src/lib.rs`](../examples/rust-consumer/src/lib.rs)

```rust
#![no_std]

use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype, symbol_short, Address, Env,
    Symbol,
};

/// Mirrors the oracle's public `PriceData` shape.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
    pub decimals: u32,
}

/// Minimal client interface to the oracle's `lastprice` endpoint.
#[contractclient(name = "OracleClient")]
pub trait Oracle {
    fn lastprice(env: Env, asset: Symbol) -> Option<PriceData>;
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ConsumerError {
    NoPriceAvailable = 1,
    StalePrice = 2,
    Overflow = 3,
}

#[contracttype]
pub enum DataKey {
    Oracle,
    MaxStaleness,
    CachedPrice(Symbol),
}

const DEFAULT_MAX_STALENESS_SECS: u64 = 300;

#[contract]
pub struct ConsumerContract;

#[contractimpl]
impl ConsumerContract {
    /// Configure the oracle address and maximum acceptable price age.
    pub fn initialize(env: Env, oracle: Address, max_staleness_secs: u64) {
        env.storage().instance().set(&DataKey::Oracle, &oracle);
        env.storage()
            .instance()
            .set(&DataKey::MaxStaleness, &max_staleness_secs);
    }

    /// Read a fresh price for `asset`, falling back to the cached value when
    /// the oracle returns `None` or a stale timestamp.
    ///
    /// Returns the price rescaled to 7 decimals.
    pub fn get_price(env: Env, asset: Symbol) -> Result<i128, ConsumerError> {
        let oracle: Address = env
            .storage()
            .instance()
            .get(&DataKey::Oracle)
            .ok_or(ConsumerError::NoPriceAvailable)?;
        let max_staleness: u64 = env
            .storage()
            .instance()
            .get(&DataKey::MaxStaleness)
            .unwrap_or(DEFAULT_MAX_STALENESS_SECS);

        let client = OracleClient::new(&env, &oracle);

        if let Some(data) = client.lastprice(&asset) {
            if Self::is_fresh(&env, &data, max_staleness) {
                // Cache the good price for future fallbacks.
                env.storage()
                    .persistent()
                    .set(&DataKey::CachedPrice(asset.clone()), &data);
                return Self::rescale(data.price, data.decimals, 7)
                    .ok_or(ConsumerError::Overflow);
            }
        }

        // Fallback: use the last known-good price if we have one.
        if let Some(cached) = env
            .storage()
            .persistent()
            .get::<_, PriceData>(&DataKey::CachedPrice(asset))
        {
            return Self::rescale(cached.price, cached.decimals, 7)
                .ok_or(ConsumerError::Overflow);
        }

        Err(ConsumerError::NoPriceAvailable)
    }

    /// Strict variant: require a fresh price and never fall back.
    pub fn get_price_strict(env: Env, asset: Symbol) -> Result<i128, ConsumerError> {
        let oracle: Address = env
            .storage()
            .instance()
            .get(&DataKey::Oracle)
            .ok_or(ConsumerError::NoPriceAvailable)?;
        let max_staleness: u64 = env
            .storage()
            .instance()
            .get(&DataKey::MaxStaleness)
            .unwrap_or(DEFAULT_MAX_STALENESS_SECS);

        let client = OracleClient::new(&env, &oracle);
        let data = client
            .lastprice(&asset)
            .ok_or(ConsumerError::NoPriceAvailable)?;

        if !Self::is_fresh(&env, &data, max_staleness) {
            return Err(ConsumerError::StalePrice);
        }

        Self::rescale(data.price, data.decimals, 7).ok_or(ConsumerError::Overflow)
    }

    fn is_fresh(env: &Env, data: &PriceData, max_staleness: u64) -> bool {
        let now = env.ledger().timestamp();
        data.timestamp <= now && now.saturating_sub(data.timestamp) <= max_staleness
    }

    fn rescale(price: i128, from_decimals: u32, to_decimals: u32) -> Option<i128> {
        if from_decimals == to_decimals {
            return Some(price);
        }
        if from_decimals < to_decimals {
            let factor = 10i128.checked_pow(to_decimals - from_decimals)?;
            price.checked_mul(factor)
        } else {
            let factor = 10i128.checked_pow(from_decimals - to_decimals)?;
            Some(price / factor)
        }
    }
}

mod test;
```

The accompanying tests in [`examples/rust-consumer/src/test.rs`](../examples/rust-consumer/src/test.rs) exercise fresh prices, stale prices, `None` responses, decimal rescaling, and the fallback path. They run as part of CI via `cargo test -p rust-consumer`.

---

## Checklist for integrators

- [ ] Read `decimals` from `PriceData`; never hard-code it.
- [ ] Compare `timestamp` against `env.ledger().timestamp()` and enforce a maximum age.
- [ ] Reject future timestamps.
- [ ] Use checked arithmetic when rescaling.
- [ ] Decide explicitly between strict rejection and cached fallback.
- [ ] Cache last-known-good prices if you rely on fallbacks.
- [ ] Test fresh, stale, `None`, and overflow paths.