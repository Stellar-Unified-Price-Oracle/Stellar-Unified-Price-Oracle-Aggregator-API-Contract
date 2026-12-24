use soroban_sdk::{panic_with_error, symbol_short, Bytes, Env};

use crate::events::{emit_admin_action, ContractPausedEvent, ContractUnpausedEvent};
use crate::storage::get_admin;
use crate::types::{DataKey, ErrorCode};

pub fn pause(env: &Env) {
    let admin = get_admin(env);
    admin.require_auth();

    crate::config_history::snapshot_before_change(env, &admin);
    crate::feature_flags::mark(env, crate::feature_flags::PAUSE);
    env.storage()
        .persistent()
        .set(&DataKey::CfgPauseFlag, &true);

    ContractPausedEvent {
        admin: admin.clone(),
    }
    .publish(env);
    emit_admin_action(env, symbol_short!("pause"), admin, Bytes::new(env));
}

pub fn unpause(env: &Env) {
    let admin = get_admin(env);
    admin.require_auth();

    crate::config_history::snapshot_before_change(env, &admin);
    env.storage()
        .persistent()
        .set(&DataKey::CfgPauseFlag, &false);

    ContractUnpausedEvent {
        admin: admin.clone(),
    }
    .publish(env);
    emit_admin_action(env, symbol_short!("unpause"), admin, Bytes::new(env));
}

pub fn is_paused(env: &Env) -> bool {
    if !crate::feature_flags::on(env, crate::feature_flags::PAUSE) {
        return false;
    }
    env.storage()
        .persistent()
        .get(&DataKey::CfgPauseFlag)
        .unwrap_or(false)
}

/// Unified operational state of the contract (#965).
///
/// Every mutating endpoint must consult this single model instead of
/// checking the pause flag, the emergency-pause entry and the per-asset
/// freeze independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationalState {
    /// Normal operation: mutations allowed.
    Active,
    /// Admin pause (`pause.rs`) or an unexpired emergency pause
    /// (`emergency_pause.rs`): all mutations rejected.
    Paused,
    /// Per-asset price freeze (`freeze.rs`): mutations for that asset rejected.
    Frozen,
}

/// Returns the contract-wide operational state.
///
/// An emergency pause whose `auto_unpause_ledger` has passed is treated as
/// expired, so the contract reports [`OperationalState::Active`] again.
pub fn operational_state(env: &Env) -> OperationalState {
    if is_paused(env) {
        return OperationalState::Paused;
    }
    if crate::emergency_pause::is_emergency_pause_active(env) {
        return OperationalState::Paused;
    }
    OperationalState::Active
}

/// Returns the operational state for a specific asset, folding the
/// contract-wide state and the per-asset freeze into one answer.
pub fn asset_operational_state(env: &Env, asset: &soroban_sdk::Address) -> OperationalState {
    match operational_state(env) {
        OperationalState::Active => {
            if crate::freeze::is_price_frozen(env, asset.clone()) {
                OperationalState::Frozen
            } else {
                OperationalState::Active
            }
        }
        other => other,
    }
}

/// Single guard used by every mutating endpoint.
///
/// Panics with [`ErrorCode::ContractPaused`] when the contract is paused and
/// with [`ErrorCode::PriceFrozen`] when the given asset is frozen.
pub fn check_operational(env: &Env, asset: Option<&soroban_sdk::Address>) {
    match operational_state(env) {
        OperationalState::Paused => panic_with_error!(env, ErrorCode::ContractPaused),
        OperationalState::Active | OperationalState::Frozen => {}
    }
    if let Some(asset) = asset {
        crate::freeze::check_not_frozen(env, asset);
    }
}

pub fn check_not_paused(env: &Env) {
    check_operational(env, None);
}
