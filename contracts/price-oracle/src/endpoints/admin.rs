//! Admin, RBAC and emergency-pause entrypoints.
//!
//! Moved verbatim out of the monolithic `#[contractimpl]` block in `lib.rs`
//! (#998). Signatures are unchanged.

use soroban_sdk::{contractimpl, Address, Env, String, Vec};

use crate::storage::{enter_reentrancy_guard, exit_reentrancy_guard};
use crate::{admin, emergency_pause, rbac, reentrancy, PriceOracleContract};

#[contractimpl]
impl PriceOracleContract {
    /// Initializes the contract with its first administrator and global configuration.
    ///
    /// This function must be called exactly once after deployment. The calling `admin`
    /// address must authorize the invocation. Subsequent calls will panic.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `admin` - Address that will hold administrator privileges. Must authorize this call.
    /// * `min_sources_required` - Minimum number of contributing sources needed before an
    ///   aggregate price is published. Falls back to `1` when `0` is passed.
    /// * `max_history_length` - Maximum number of history entries retained per asset before
    ///   the oldest is pruned. Falls back to `100` when `0` is passed.
    /// * `decimals` - Fixed decimal precision applied to all prices stored in this oracle.
    /// * `description` - Human-readable description of this oracle instance (max 256 chars).
    ///
    /// # Panics
    ///
    /// * [`ErrorCode::AlreadyInitialized`] — if the contract has already been initialized.
    /// * [`ErrorCode::DescriptionTooLong`] — if `description` exceeds 256 characters.
    pub fn initialize(
        env: Env,
        admin: Address,
        min_sources_required: u32,
        max_history_length: u32,
        decimals: u32,
        description: String,
    ) {
        reentrancy::enter(&env);
        admin::initialize(
            &env,
            admin,
            min_sources_required,
            max_history_length,
            decimals,
            description,
        );
        reentrancy::exit(&env);
    }

    /// Replaces the contract's WASM with a new hash, upgrading the on-chain logic.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_wasm_hash` - 32-byte hash of the WASM module to upgrade to.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn upgrade(env: Env, new_wasm_hash: soroban_sdk::BytesN<32>) {
        reentrancy::enter(&env);
        admin::upgrade(&env, new_wasm_hash);
        reentrancy::exit(&env);
    }

    /// Turns every optional-setting flag on. Admin only.
    ///
    /// Call once after upgrading from a build that predates feature flags, so
    /// settings written before the upgrade keep being read. New deployments
    /// never need it.
    pub fn enable_all_feature_flags(env: Env) {
        reentrancy::enter(&env);
        crate::storage::get_admin(&env).require_auth();
        crate::feature_flags::mark_all(&env);
        reentrancy::exit(&env);
    }

    /// Transfers administrator privileges to a new address.
    ///
    /// The current admin must authorize this call. The new admin takes effect immediately.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_admin` - Address that will become the new administrator.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_admin(env: Env, new_admin: Address) {
        reentrancy::enter(&env);
        admin::set_admin(&env, new_admin);
        reentrancy::exit(&env);
    }

    /// Returns the current administrator's address.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// The `Address` of the current admin.
    pub fn get_admin_address(env: Env) -> Address {
        enter_reentrancy_guard(&env);
        let result = admin::get_admin_address(&env);
        exit_reentrancy_guard(&env);
        result
    }

    pub fn has_role(env: Env, caller: Address, role: crate::types::Role) -> bool {
        rbac::has_role(&env, &caller, role)
    }

    pub fn delegate_role(env: Env, delegatee: Address, role: crate::types::Role) {
        rbac::delegate_role(&env, delegatee, role);
    }

    pub fn revoke_role(env: Env, delegatee: Address, role: crate::types::Role) {
        rbac::revoke_role(&env, delegatee, role);
    }

    pub fn get_role_holders(env: Env, role: crate::types::Role) -> Vec<Address> {
        rbac::get_role_holders(&env, role)
    }

    pub fn get_roles_for_holder(env: Env, holder: Address) -> Vec<crate::types::Role> {
        rbac::get_roles_for_holder(&env, &holder)
    }

    pub fn emergency_pause(env: Env, reason: String, auto_unpause_ledgers: u32) {
        emergency_pause::emergency_pause(&env, reason, auto_unpause_ledgers);
    }

    pub fn extend_emergency_pause(env: Env, additional_ledgers: u32) {
        emergency_pause::extend_emergency_pause(&env, additional_ledgers);
    }

    pub fn cancel_emergency_pause(env: Env) {
        emergency_pause::cancel_emergency_pause(&env);
    }

    pub fn is_emergency_pause_active(env: Env) -> bool {
        emergency_pause::is_emergency_pause_active(&env)
    }
}
