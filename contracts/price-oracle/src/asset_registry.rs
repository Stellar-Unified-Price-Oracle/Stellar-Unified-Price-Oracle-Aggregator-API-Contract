//! # Canonical Cross-Chain Asset Registry
//!
//! A single source of truth mapping a Stellar asset address to its
//! representation(s) on foreign chains (contract/token address, decimals).
//! Cross-chain modules — Axelar GMP ([`crate::axelar_gmp`]), LayerZero
//! ([`crate::layerzero`]), and manual cross-reference checks
//! ([`crate::cross_chain_verify`]) — resolve foreign asset identifiers
//! through this registry instead of maintaining their own ad-hoc mappings.
//!
//! ## Schema
//!
//! A mapping is keyed by `(chain, foreign_address)`:
//! * `chain` — a short canonical chain identifier (e.g. `"ethereum"`,
//!   `"polygon"`). Bridge integrations that identify chains differently
//!   (LayerZero's numeric `src_eid`, for example) translate their own
//!   identifier onto this canonical namespace rather than inventing a
//!   parallel one — see [`crate::layerzero::set_lz_chain_name`].
//! * `foreign_address` — the 32-byte canonical representation of the
//!   asset's contract/token address on that chain (left-padded for
//!   shorter addresses such as 20-byte EVM addresses).
//!
//! Each mapping also carries the foreign asset's `decimals` so callers can
//! rescale a price without a second lookup, and an `enabled` flag so admins
//! can suspend a mapping without losing its history.
//!
//! ## Onboarding sandbox
//!
//! Before a source is approved it can run a non-production certification
//! pass with [`certify_source`]. The sandbox validates authentication,
//! asset identifiers, units (decimals), and timing against the live
//! registry and returns a [`SourceCertification`] report. It never writes
//! to production storage: the report is returned to the caller and no
//! mapping, price, or source record is mutated.
//!
//! ## Source removal impact preview
//!
//! Before an administrator removes a source, [`preview_source_removal`]
//! computes — without mutating state — which assets the source currently
//! serves, the remaining quorum after removal, and whether any asset would
//! lose service. The preview is a pure read so it can be run repeatedly and
//! compared against the actual post-removal state.

use soroban_sdk::{panic_with_error, Address, BytesN, Env, String, Vec};

use crate::events::{
    ForeignAssetMappedEvent, ForeignAssetMappingRemovedEvent, ForeignAssetMappingUpdatedEvent,
};
use crate::events::AssetIndexMigratedEvent;
use crate::storage::{
    check_registered_asset, get_admin, read_oracle_sources, read_registered_assets, LEDGER_BUMP,
    LEDGER_THRESHOLD,
};
use crate::types::{DataKey, ErrorCode, ForeignAssetMapping};

/// Maximum number of decimals a foreign asset may declare. Mirrors the
/// widest representation the oracle can rescale without overflow.
pub const MAX_FOREIGN_DECIMALS: u32 = 18;

/// Upper bound on the number of legacy `AssetRegistered` entries a single
/// [`migrate_asset_index`] call will backfill into `AssetRegistryIndex`.
pub const MAX_ASSET_INDEX_MIGRATION_BATCH: u32 = 100;

/// Result of a sandbox certification run for a prospective source.
///
/// Every field is a diagnostic flag so a test source receives clear,
/// actionable feedback before approval. A source is certified only when
/// all flags are `true`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCertification {
    /// The source's authentication was accepted (address is non-zero and
    /// the caller authorized the sandbox run).
    pub auth_ok: bool,
    /// The Stellar asset identifier is registered in the oracle.
    pub asset_ok: bool,
    /// The foreign asset identifier resolves to a known mapping.
    pub foreign_asset_ok: bool,
    /// The declared decimals are within the supported unit range.
    pub units_ok: bool,
    /// The declared observation timestamp is not in the future relative to
    /// the ledger close time.
    pub timing_ok: bool,
    /// Aggregate: `true` only when every individual check passed.
    pub certified: bool,
}

/// Impact preview for removing a source from the oracle.
///
/// Produced by [`preview_source_removal`] without mutating any state. It
/// reports which assets the source currently serves, the quorum that would
/// remain after removal, and whether any asset would lose service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRemovalPreview {
    /// Assets the source currently contributes to.
    pub affected_assets: Vec<Address>,
    /// Number of sources serving the oracle before removal.
    pub sources_before: u32,
    /// Number of sources that would remain after removal.
    pub sources_after: u32,
    /// Quorum required before removal.
    pub quorum_before: u32,
    /// Quorum that would remain after removal.
    pub quorum_after: u32,
    /// `true` when the remaining sources can still meet quorum.
    pub quorum_ok: bool,
    /// `true` when at least one affected asset would lose service (no
    /// remaining source can serve it).
    pub loses_service: bool,
    /// `true` when the removal is safe: quorum is preserved and no asset
    /// loses service.
    pub safe: bool,
}

fn mapping_key(chain: &String, foreign_address: &BytesN<32>) -> DataKey {
    DataKey::ForeignAssetMapping(chain.clone(), foreign_address.clone())
}

fn append_index(env: &Env, key: DataKey, entry: (String, BytesN<32>)) {
    let mut list: Vec<(String, BytesN<32>)> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env));
    list.push_back(entry);
    env.storage().persistent().set(&key, &list);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);
}

/// Backfills `AssetRegistryIndex` from legacy `AssetRegistered` entries in
/// bounded batches. Admin-only.
///
/// The migration is idempotent: entries already present in the index are
/// skipped, so the endpoint can be called repeatedly until it reports
/// completion. Each call processes at most `batch` legacy entries (clamped to
/// [`MAX_ASSET_INDEX_MIGRATION_BATCH`]) and emits an
/// [`AssetIndexMigratedEvent`] describing progress.
///
/// # Arguments
/// * `batch` — maximum number of legacy entries to inspect in this call.
///
/// # Returns
/// The number of legacy entries inspected in this call.
///
/// # Errors
///
/// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
pub fn migrate_asset_index(env: &Env, batch: u32) -> u32 {
    let admin = get_admin(env);
    admin.require_auth();

    let limit = if batch > MAX_ASSET_INDEX_MIGRATION_BATCH {
        MAX_ASSET_INDEX_MIGRATION_BATCH
    } else {
        batch
    };

    let legacy: Vec<Address> = env
        .storage()
        .persistent()
        .get(&DataKey::AssetRegistered)
        .unwrap_or(Vec::new(env));

    let mut index: Vec<Address> = env
        .storage()
        .persistent()
        .get(&DataKey::AssetRegistryIndex)
        .unwrap_or(Vec::new(env));

    let mut processed = 0u32;
    let mut migrated = 0u32;
    for asset in legacy.iter() {
        if processed >= limit {
            break;
        }
        processed += 1;
        if !index.contains(&asset) {
            index.push_back(asset);
            migrated += 1;
        }
    }

    if migrated > 0 {
        env.storage()
            .persistent()
            .set(&DataKey::AssetRegistryIndex, &index);
        env.storage().persistent().extend_ttl(
            &DataKey::AssetRegistryIndex,
            LEDGER_THRESHOLD,
            LEDGER_BUMP,
        );
    }

    AssetIndexMigratedEvent {
        processed,
        migrated,
        remaining: legacy.len().saturating_sub(processed),
    }
    .publish(env);

    processed
}

fn remove_from_index(env: &Env, key: DataKey, entry: &(String, BytesN<32>)) {
    let list: Vec<(String, BytesN<32>)> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env));
    let mut updated: Vec<(String, BytesN<32>)> = Vec::new(env);
    for item in list.iter() {
        if item != *entry {
            updated.push_back(item);
        }
    }
    env.storage().persistent().set(&key, &updated);
}

/// Computes the impact of removing `source` from the oracle without
/// mutating any state.
///
/// The preview reads the current source set and per-asset source
/// assignments, then reports the assets the source serves, the quorum that
/// would remain, and whether any asset would lose service. Because it is a
/// pure read, the result matches the actual post-removal state produced by
/// the corresponding removal operation.
///
/// # Arguments
/// * `source` — the source address proposed for removal.
///
/// # Returns
/// A [`SourceRemovalPreview`] describing the operational consequences.
pub fn preview_source_removal(env: &Env, source: Address) -> SourceRemovalPreview {
    let sources: Vec<Address> = read_oracle_sources(env).sources;
    let quorum_before: u32 = crate::admin::get_min_sources_required(env);

    let sources_before = sources.len();
    let mut sources_after = 0u32;
    for s in sources.iter() {
        if s != source {
            sources_after += 1;
        }
    }

    // Quorum cannot exceed the number of remaining sources; the effective
    // quorum after removal is the configured quorum clamped to the
    // remaining source count.
    let quorum_after = if quorum_before > sources_after {
        sources_after
    } else {
        quorum_before
    };
    let quorum_ok = sources_after >= quorum_before;

    // Collect the assets the source currently serves and check whether any
    // of them would be left without a remaining source.
    let assets: Vec<Address> = read_registered_assets(env);

    let mut affected_assets: Vec<Address> = Vec::new(env);
    let mut loses_service = false;
    for asset in assets.iter() {
        // A source with no asset allow-list serves every asset (same rule as
        // `check_source_asset`).
        let mut asset_sources: Vec<Address> = Vec::new(env);
        for s in sources.iter() {
            let allowed: Option<Vec<Address>> = env
                .storage()
                .persistent()
                .get(&DataKey::SourceAssets(s.clone()));
            if allowed.is_none_or(|list| list.contains(&asset)) {
                asset_sources.push_back(s);
            }
        }

        let mut serves = false;
        let mut remaining = 0u32;
        for s in asset_sources.iter() {
            if s == source {
                serves = true;
            } else {
                remaining += 1;
            }
        }

        if serves {
            affected_assets.push_back(asset.clone());
            if remaining == 0 {
                loses_service = true;
            }
        }
    }

    let safe = quorum_ok && !loses_service;

    SourceRemovalPreview {
        affected_assets,
        sources_before,
        sources_after,
        quorum_before,
        quorum_after,
        quorum_ok,
        loses_service,
        safe,
    }
}

/// Runs a non-production certification pass for a prospective source.
///
/// The sandbox validates the source's authentication, asset identifiers,
/// units (decimals), and timing against the live registry and returns a
/// [`SourceCertification`] report. It performs **no** writes: no mapping,
/// price, or source record is created or mutated, so a test source cannot
/// write to production during certification.
///
/// # Arguments
/// * `source` — the prospective source address; must authorize the run.
/// * `stellar_asset` — the Stellar asset the source intends to report on.
/// * `chain` / `foreign_address` — the foreign identifier to resolve.
/// * `decimals` — the units the source will report in.
/// * `observed_at` — the source's observation timestamp (ledger seconds).
///
/// # Errors
///
/// * [`ErrorCode::NotAuthorized`] — `source` did not authorize the run.
/// * [`ErrorCode::InvalidString`] — `chain` is not a canonical identifier.
pub fn certify_source(
    env: &Env,
    source: Address,
    stellar_asset: Address,
    chain: String,
    foreign_address: BytesN<32>,
    decimals: u32,
    observed_at: u64,
) -> SourceCertification {
    // Authentication: the source must authorize the sandbox run. This is a
    // read-only check — no source record is persisted.
    source.require_auth();
    crate::input_validation::validate_string(env, "certify_source", "chain", &chain);

    let asset_ok = read_registered_assets(env).contains(&stellar_asset);

    let foreign_asset_ok = env
        .storage()
        .persistent()
        .has(&mapping_key(&chain, &foreign_address));

    let units_ok = decimals <= MAX_FOREIGN_DECIMALS;

    let now = env.ledger().timestamp();
    let timing_ok = observed_at <= now;

    let certified = asset_ok && foreign_asset_ok && units_ok && timing_ok;

    SourceCertification {
        auth_ok: true,
        asset_ok,
        foreign_asset_ok,
        units_ok,
        timing_ok,
        certified,
    }
}

/// Registers a new canonical mapping from `stellar_asset` to its representation
/// on `chain`. Admin-only.
///
/// # Errors
///
/// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
/// * [`ErrorCode::AssetNotRegistered`] — `stellar_asset` is not a registered asset.
/// * [`ErrorCode::ForeignAssetAlreadyMapped`] — a mapping already exists for
///   `(chain, foreign_address)`.
pub fn register_foreign_asset_mapping(
    env: &Env,
    stellar_asset: Address,
    chain: String,
    foreign_address: BytesN<32>,
    decimals: u32,
) {
    let admin = get_admin(env);
    admin.require_auth();
    crate::input_validation::validate_string(
        env,
        "register_foreign_asset_mapping",
        "chain",
        &chain,
    );
    check_registered_asset(env, &stellar_asset);

    let key = mapping_key(&chain, &foreign_address);
    if env.storage().persistent().has(&key) {
        panic_with_error!(env, ErrorCode::ForeignAssetAlreadyMapped);
    }

    let mapping = ForeignAssetMapping {
        stellar_asset: stellar_asset.clone(),
        chain: chain.clone(),
        foreign_address: foreign_address.clone(),
        decimals,
        enabled: true,
    };
    env.storage().persistent().set(&key, &mapping);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);

    append_index(
        env,
        DataKey::ForeignAssetRegistryList,
        (chain.clone(), foreign_address.clone()),
    );
    append_index(
        env,
        DataKey::AssetForeignMappings(stellar_asset.clone()),
        (chain.clone(), foreign_address.clone()),
    );

    ForeignAssetMappedEvent {
        stellar_asset,
        chain,
        foreign_address,
        decimals,
    }
    .publish(env);
}

/// Updates an existing mapping's `decimals` and `enabled` flag. Admin-only.
///
/// # Errors
///
/// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
/// * [`ErrorCode::ForeignAssetNotMapped`] — no mapping exists for `(chain, foreign_address)`.
pub fn update_foreign_asset_mapping(
    env: &Env,
    chain: String,
    foreign_address: BytesN<32>,
    decimals: u32,
    enabled: bool,
) {
    let admin = get_admin(env);
    admin.require_auth();
    crate::input_validation::validate_string(env, "update_foreign_asset_mapping", "chain", &chain);

    let key = mapping_key(&chain, &foreign_address);
    let mut mapping: ForeignAssetMapping = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::ForeignAssetNotMapped));

    mapping.decimals = decimals;
    mapping.enabled = enabled;
    env.storage().persistent().set(&key, &mapping);
    env.storage()
        .persistent()
        .extend_ttl(&key, LEDGER_THRESHOLD, LEDGER_BUMP);

    ForeignAssetMappingUpdatedEvent {
        stellar_asset: mapping.stellar_asset,
        chain,
        foreign_address,
        decimals,
        enabled,
    }
    .publish(env);
}

/// Permanently removes a foreign asset mapping. Admin-only.
///
/// # Errors
///
/// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
/// * [`ErrorCode::ForeignAssetNotMapped`] — no mapping exists for `(chain, foreign_address)`.
pub fn remove_foreign_asset_mapping(env: &Env, chain: String, foreign_address: BytesN<32>) {
    let admin = get_admin(env);
    admin.require_auth();
    crate::input_validation::validate_string(env, "remove_foreign_asset_mapping", "chain", &chain);

    let key = mapping_key(&chain, &foreign_address);
    let mapping: ForeignAssetMapping = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::ForeignAssetNotMapped));

    env.storage().persistent().remove(&key);

    let entry = (chain.clone(), foreign_address.clone());
    remove_from_index(env, DataKey::ForeignAssetRegistryList, &entry);
    remove_from_index(
        env,
        DataKey::AssetForeignMappings(mapping.stellar_asset.clone()),
        &entry,
    );

    ForeignAssetMappingRemovedEvent {
        stellar_asset: mapping.stellar_asset,
        chain,
        foreign_address,
    }
    .publish(env);
}

/// Returns the mapping for `(chain, foreign_address)`, if any — regardless of
/// its `enabled` state.
pub fn get_foreign_asset_mapping(
    env: &Env,
    chain: String,
    foreign_address: BytesN<32>,
) -> Option<ForeignAssetMapping> {
    // A lookup key is still untrusted input: a canonical chain name means an
    // attacker cannot probe for near-miss keys, and an oversized name is
    // rejected instead of being hashed into a storage key.
    crate::input_validation::validate_string(env, "get_foreign_asset_mapping", "chain", &chain);
    env.storage()
        .persistent()
        .get(&mapping_key(&chain, &foreign_address))
}

/// Returns every foreign-chain mapping currently registered for `asset`.
pub fn get_foreign_mappings_for_asset(env: &Env, asset: Address) -> Vec<ForeignAssetMapping> {
    let keys: Vec<(String, BytesN<32>)> = env
        .storage()
        .persistent()
        .get(&DataKey::AssetForeignMappings(asset))
        .unwrap_or(Vec::new(env));

    let mut result = Vec::new(env);
    for (chain, foreign_address) in keys.iter() {
        if let Some(mapping) = get_foreign_asset_mapping(env, chain, foreign_address) {
            result.push_back(mapping);
        }
    }
    result
}

/// Resolves an *enabled* mapping for `(chain, foreign_address)`, panicking if
/// the asset has no mapping or the mapping has been disabled.
///
/// Used internally by bridge integrations ([`crate::axelar_gmp`],
/// [`crate::layerzero`]) to turn a wire-format foreign asset id into the
/// Stellar asset it should update.
///
/// # Errors
///
/// * [`ErrorCode::ForeignAssetNotMapped`] — no mapping exists.
/// * [`ErrorCode::ForeignAssetMappingDisabled`] — the mapping exists but is disabled.
pub(crate) fn resolve_enabled_mapping(
    env: &Env,
    chain: &String,
    foreign_address: &BytesN<32>,
) -> ForeignAssetMapping {
    let mapping: ForeignAssetMapping = env
        .storage()
        .persistent()
        .get(&mapping_key(chain, foreign_address))
        .unwrap_or_else(|| panic_with_error!(env, ErrorCode::ForeignAssetNotMapped));

    if !mapping.enabled {
        panic_with_error!(env, ErrorCode::ForeignAssetMappingDisabled);
    }
    mapping
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::write_registered_assets;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        env.storage()
            .persistent()
            .set(&DataKey::Admin, &admin);
        (env, admin)
    }

    fn seed_legacy_assets(env: &Env, count: u32) -> Vec<Address> {
        let mut legacy: Vec<Address> = Vec::new(env);
        for _ in 0..count {
            legacy.push_back(Address::generate(env));
        }
        env.storage()
            .persistent()
            .set(&DataKey::AssetRegistered, &legacy);
        legacy
    }

    #[test]
    fn read_endpoints_do_not_write_persistent_storage() {
        let (env, _admin) = setup();
        let legacy = seed_legacy_assets(&env, 2);

        // Only the legacy key exists; the index has not been backfilled.
        assert!(!env
            .storage()
            .persistent()
            .has(&DataKey::AssetRegistryIndex));

        // A read path must not lazily populate the index.
        let _ = read_registered_assets(&env);
        assert!(!env
            .storage()
            .persistent()
            .has(&DataKey::AssetRegistryIndex));

        // The check itself must also stay read-only.
        check_registered_asset(&env, &legacy.get(0).unwrap());
        assert!(!env
            .storage()
            .persistent()
            .has(&DataKey::AssetRegistryIndex));
    }

    #[test]
    fn migrate_asset_index_is_batched_and_idempotent() {
        let (env, _admin) = setup();
        let legacy = seed_legacy_assets(&env, 5);

        // First batch migrates two entries.
        let processed = migrate_asset_index(&env, 2);
        assert_eq!(processed, 2);
        let index: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::AssetRegistryIndex)
            .unwrap();
        assert_eq!(index.len(), 2);

        // Second batch migrates the remaining three.
        let processed = migrate_asset_index(&env, 10);
        assert_eq!(processed, 3);
        let index: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::AssetRegistryIndex)
            .unwrap();
        assert_eq!(index.len(), 5);

        // Re-running is a no-op: nothing new is added.
        let processed = migrate_asset_index(&env, 10);
        assert_eq!(processed, 5);
        let index: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::AssetRegistryIndex)
            .unwrap();
        assert_eq!(index.len(), 5);

        // Every legacy asset is now resolvable through the index.
        for asset in legacy.iter() {
            assert!(index.contains(&asset));
        }
    }

    #[test]
    fn migrate_asset_index_clamps_batch_size() {
        let (env, _admin) = setup();
        seed_legacy_assets(&env, MAX_ASSET_INDEX_MIGRATION_BATCH + 5);

        let processed = migrate_asset_index(&env, u32::MAX);
        assert_eq!(processed, MAX_ASSET_INDEX_MIGRATION_BATCH);
    }

    #[test]
    fn migrate_asset_index_requires_admin() {
        let env = Env::default();
        let admin = Address::generate(&env);
        env.storage().persistent().set(&DataKey::Admin, &admin);
        seed_legacy_assets(&env, 1);

        // No auth mocked: the admin check must fail.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            migrate_asset_index(&env, 1)
        }));
        assert!(result.is_err());
    }

    #[test]
    fn write_registered_assets_keeps_index_in_sync() {
        let (env, _admin) = setup();
        let asset = Address::generate(&env);
        let mut assets: Vec<Address> = Vec::new(&env);
        assets.push_back(asset.clone());
        write_registered_assets(&env, &assets);

        let index: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::AssetRegistryIndex)
            .unwrap();
        assert!(index.contains(&asset));
    }
}
