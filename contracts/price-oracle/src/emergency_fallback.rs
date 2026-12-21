//! Admin emergency fallback prices with mandatory expiry (#1013).
//!
//! When every oracle source fails, the admin (typically behind the contract's
//! multisig/timelock governance account) can post an emergency fallback price
//! for a registered asset. Every fallback **must** carry an explicit future
//! expiry timestamp bounded by [`MAX_EMERGENCY_FALLBACK_TTL_SECS`], and reads
//! return `None` the moment `ledger_timestamp >= expires_at` so a fallback can
//! never outlive its expiry.
//!
//! Consumers calling [`get_price_data_ex`] receive a [`PriceDataEx`] struct
//! whose `is_fallback` and `fallback_expires_at` fields explicitly flag when
//! the returned value came from an emergency admin fallback.

use soroban_sdk::{panic_with_error, symbol_short, Address, Bytes, Env, String};

use crate::events::{emit_admin_action, EmergencyFallbackClearedEvent, EmergencyFallbackSetEvent};
use crate::storage::{check_registered_asset, get_admin, LEDGER_BUMP, LEDGER_THRESHOLD};
use crate::types::{DataKey, EmergencyFallbackPrice, ErrorCode, PriceDataEx};

/// Maximum lifetime (7 days) allowed for any emergency fallback price.
pub const MAX_EMERGENCY_FALLBACK_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// Maximum byte length allowed for the fallback reason string.
const MAX_REASON_LEN: u32 = 128;

/// Sets an emergency fallback price for `asset` with a mandatory expiry.
///
/// Requires `admin.require_auth()`. Rejects non-positive prices, past or
/// zero expiry timestamps, expiries exceeding [`MAX_EMERGENCY_FALLBACK_TTL_SECS`],
/// and overly long reason strings.
pub fn set_emergency_fallback_price(
    env: &Env,
    asset: Address,
    price: i128,
    expires_at: u64,
    reason: String,
) {
    let admin = get_admin(env);
    admin.require_auth();

    check_registered_asset(env, &asset);

    if price <= 0 {
        panic_with_error!(env, ErrorCode::InvalidPrice);
    }

    let now = env.ledger().timestamp();
    if expires_at <= now {
        panic_with_error!(env, ErrorCode::InvalidDuration);
    }
    if expires_at - now > MAX_EMERGENCY_FALLBACK_TTL_SECS {
        panic_with_error!(env, ErrorCode::InvalidDuration);
    }
    if reason.len() > MAX_REASON_LEN {
        panic_with_error!(env, ErrorCode::ReasonTooLong);
    }

    let entry = EmergencyFallbackPrice {
        asset: asset.clone(),
        price,
        set_at: now,
        expires_at,
        set_by: admin.clone(),
        reason,
    };

    let key = DataKey::EmergencyFallback(asset.clone());
    env.storage().persistent().set(&key, &entry);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);

    EmergencyFallbackSetEvent {
        asset,
        admin: admin.clone(),
        price,
        expires_at,
    }
    .publish(env);
    emit_admin_action(env, symbol_short!("emrg_fb"), admin, Bytes::new(env));
}

/// Clears any emergency fallback price configured for `asset`.
pub fn clear_emergency_fallback_price(env: &Env, asset: Address) {
    let admin = get_admin(env);
    admin.require_auth();

    let key = DataKey::EmergencyFallback(asset.clone());
    if env.storage().persistent().has(&key) {
        env.storage().persistent().remove(&key);
    }

    EmergencyFallbackClearedEvent {
        asset,
        admin: admin.clone(),
    }
    .publish(env);
    emit_admin_action(env, symbol_short!("clr_fb"), admin, Bytes::new(env));
}

/// Returns the active emergency fallback for `asset`, or `None` if unset or
/// expired (`env.ledger().timestamp() >= entry.expires_at`).
pub fn get_emergency_fallback_price(env: &Env, asset: Address) -> Option<EmergencyFallbackPrice> {
    let key = DataKey::EmergencyFallback(asset);
    let entry: EmergencyFallbackPrice = env.storage().persistent().get(&key)?;
    if env.ledger().timestamp() >= entry.expires_at {
        // Auto-expire: a fallback can never outlive its expiry.
        env.storage().persistent().remove(&key);
        return None;
    }
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
    Some(entry)
}

/// Returns the latest live aggregate price as [`PriceDataEx`], or falls back
/// to an active (non-expired) emergency fallback price with `is_fallback = true`.
pub fn get_price_data_ex(env: &Env, asset: Address, max_age: u64) -> Option<PriceDataEx> {
    if let Some(agg) = crate::prices::get_price(env, asset.clone(), max_age) {
        return Some(PriceDataEx {
            price: agg.price,
            timestamp: agg.timestamp,
            last_updated: env.ledger().sequence(),
            is_fallback: false,
            fallback_expires_at: None,
        });
    }

    let fb = get_emergency_fallback_price(env, asset)?;
    Some(PriceDataEx {
        price: fb.price,
        timestamp: fb.set_at,
        last_updated: env.ledger().sequence(),
        is_fallback: true,
        fallback_expires_at: Some(fb.expires_at),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{ledger_default, register_test_asset, setup_contract};
    use soroban_sdk::Env;

    #[test]
    fn test_emergency_fallback_active_then_auto_expires() {
        let e = Env::default();
        ledger_default(&e, 100, 1_000);
        let (client, _) = setup_contract(&e);
        let asset = register_test_asset(&e, &client);

        let reason = String::from_str(&e, "All sources unreachable");
        client.set_emergency_fallback_price(&asset, &42_000i128, &1_600u64, &reason);

        let ex = client.get_price_data_ex(&asset, &300u64).unwrap();
        assert_eq!(ex.price, 42_000i128);
        assert!(ex.is_fallback);
        assert_eq!(ex.fallback_expires_at, Some(1_600u64));

        // Advance to expiry: fallback must no longer be served.
        ledger_default(&e, 120, 1_600);
        assert!(client.get_emergency_fallback_price(&asset).is_none());
        assert!(client.get_price_data_ex(&asset, &300u64).is_none());
    }

    #[test]
    fn test_emergency_fallback_rejects_missing_or_excessive_expiry() {
        let e = Env::default();
        ledger_default(&e, 100, 1_000);
        let (client, _) = setup_contract(&e);
        let asset = register_test_asset(&e, &client);
        let reason = String::from_str(&e, "Incident");

        // Past / equal expiry rejected.
        assert!(client
            .try_set_emergency_fallback_price(&asset, &100i128, &1_000u64, &reason)
            .is_err());

        // Expiry beyond MAX_EMERGENCY_FALLBACK_TTL_SECS rejected.
        assert!(client
            .try_set_emergency_fallback_price(
                &asset,
                &100i128,
                &(1_000u64 + MAX_EMERGENCY_FALLBACK_TTL_SECS + 1),
                &reason
            )
            .is_err());
    }

    #[test]
    fn test_emergency_fallback_can_be_cleared() {
        let e = Env::default();
        ledger_default(&e, 100, 1_000);
        let (client, _) = setup_contract(&e);
        let asset = register_test_asset(&e, &client);
        let reason = String::from_str(&e, "Maintenance");

        client.set_emergency_fallback_price(&asset, &500i128, &2_000u64, &reason);
        assert!(client.get_emergency_fallback_price(&asset).is_some());

        client.clear_emergency_fallback_price(&asset);
        assert!(client.get_emergency_fallback_price(&asset).is_none());
    }
}
