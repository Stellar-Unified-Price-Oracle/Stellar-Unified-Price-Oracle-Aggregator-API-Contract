#![no_std]
// NOTE: soroban-sdk 26 deprecates `Events::publish` in favour of the
// `#[contractevent]` macro. Deprecation allowances are applied narrowly at each
// remaining call-site (see `events.rs`, `spread_indicator.rs`) rather than
// crate-wide, so new deprecated usages are still flagged.
// Soroban entrypoints are ABI surface: their parameter lists are fixed by the
// SEP-40 interface and by the `#[contractimpl]`/`#[contractclient]`-generated
// client, so clippy's argument-count heuristic cannot be acted on without
// breaking every caller.
#![allow(clippy::too_many_arguments)]

// Link `std` for the native test build only. Several generated test files rely on
// `format!`/`vec!`/`to_string()` and `std::panic::catch_unwind`, which are not
// available in the default `no_std` test harness. The contract WASM build is
// unaffected: this item is gated out for every wasm target.
#[cfg(all(test, not(target_family = "wasm")))]
#[macro_use]
extern crate std;

// #997 — `core` profile: only SEP-40, sources and admin are compiled.
// Every module below that is not part of the core surface is gated with
// `#[cfg(not(feature = "core"))]`; the core modules (admin, sources, prices,
// types, errors, events, storage, core_pricing, input_validation, rbac,
// whitelisting, assets, metadata, health, pause, reentrancy, rate_limiting,
// gas_metering, constant_time, admin_op_limits) stay unconditional.
#[cfg(not(feature = "core"))]
#[allow(dead_code, unused_imports)]
mod adaptive_quorum;
#[allow(dead_code, unused_imports)]
mod admin;
#[allow(dead_code, unused_imports)]
mod admin_op_limits;
// #964 — single consolidated alert module (was alert_severity + alerting + alerts).
#[allow(dead_code, unused_imports)]
mod alerts;
#[allow(dead_code, unused_imports)]
mod amm;
// #859 — Aquarius / Phoenix Soroban AMM price-source adapters.
#[allow(dead_code, unused_imports)]
mod amm_adapters;
#[allow(dead_code, unused_imports)]
mod asset_inactivity;
#[allow(dead_code, unused_imports)]
mod assets;
#[allow(dead_code, unused_imports)]
mod auto_renewal;
#[allow(dead_code, unused_imports)]
mod basket;
#[allow(dead_code, unused_imports)]
mod breaker;
#[allow(dead_code, unused_imports)]
mod feature_flags;
// #480 — normative median definition (used by tests and docs).
#[allow(dead_code, unused_imports)]
mod consensus_rounds;
#[allow(dead_code, unused_imports)]
mod constant_time;
#[allow(dead_code, unused_imports)]
mod derived_feeds;
#[allow(dead_code, unused_imports)]
mod emergency_fallback;
#[allow(dead_code, unused_imports)]
mod median_determinism;
// #980 — differential test: minimal-oracle vs price-oracle on identical inputs.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod minimal_oracle_diff_tests;
#[allow(dead_code, unused_imports)]
pub mod param_registry;
#[allow(dead_code, unused_imports)]
pub mod proposal_impact;
#[allow(dead_code, unused_imports)]
mod storage_tier;
#[allow(dead_code, unused_imports)]
pub mod transparency_report;
#[allow(dead_code, unused_imports)]
pub mod treasury_budget;
// The core module is always compiled (it has no Env deps).
// When the `fuzz` feature is enabled it is also re-exported so that the
// fuzz crate can call `price_oracle::core_pricing::*` directly.
#[cfg(feature = "fuzz")]
#[allow(dead_code, unused_imports)]
pub mod core_pricing;
#[cfg(not(feature = "fuzz"))]
#[allow(dead_code, unused_imports)]
pub(crate) mod core_pricing;
// The fuzz harness differentially tests the SDK-Vec aggregation wrappers
// against the pure core, so expose storage under the same feature.
#[allow(dead_code, unused_imports)]
mod audit_log;
#[allow(dead_code, unused_imports)]
mod batch_storage;
#[allow(dead_code, unused_imports)]
mod blue_green;
#[allow(dead_code, unused_imports)]
mod config_history;
#[allow(dead_code, unused_imports)]
mod contribution_quality;
#[allow(dead_code, unused_imports)]
mod correlation;
#[allow(dead_code, unused_imports)]
mod coverage;
#[allow(dead_code, unused_imports)]
mod cross_reference;
#[allow(dead_code, unused_imports)]
mod dead_man;
#[allow(dead_code, unused_imports)]
mod deadline_rebate;
#[allow(dead_code, unused_imports)]
mod degradation;
#[allow(dead_code, unused_imports)]
mod dex;
// #1006 — SDEX order-book depth-weighted mid-price adapter.
#[allow(dead_code, unused_imports)]
mod drift;
#[allow(dead_code, unused_imports)]
mod emergency_pause;
#[allow(dead_code, unused_imports)]
mod errors;
#[allow(dead_code, unused_imports)]
mod event_indexing;
#[allow(dead_code, unused_imports)]
mod sdex_adapter;
#[cfg(feature = "fuzz")]
#[allow(dead_code, unused_imports)]
pub mod storage;
#[cfg(not(feature = "fuzz"))]
#[allow(dead_code, unused_imports)]
pub(crate) mod storage;
// #223 — Price freeze mechanism for market emergencies (wired in from disk).
#[allow(dead_code, unused_imports)]
mod events;
#[allow(dead_code, unused_imports)]
mod exotic_pricing;
#[allow(dead_code, unused_imports)]
mod explanation;
#[allow(dead_code, unused_imports)]
mod export_history;
#[allow(dead_code, unused_imports)]
mod fee_market;
#[allow(dead_code, unused_imports)]
mod finality;
#[allow(dead_code, unused_imports)]
mod flash_swing;
#[allow(dead_code, unused_imports)]
mod freeze;
#[allow(dead_code, unused_imports)]
mod gas_metering;
#[allow(dead_code, unused_imports)]
mod health;
#[allow(dead_code, unused_imports)]
mod history;
#[allow(dead_code, unused_imports)]
mod incremental_aggregate;
// #506 — canonicalization & validation for every string/bytes parameter.
#[allow(dead_code, unused_imports)]
mod challenger;
#[allow(dead_code, unused_imports)]
mod input_validation;
#[allow(dead_code, unused_imports)]
mod metadata;
#[allow(dead_code, unused_imports)]
mod migration;
#[allow(dead_code, unused_imports)]
mod multisig;
#[allow(dead_code, unused_imports)]
mod notifications;
#[allow(dead_code, unused_imports)]
mod operations;
#[allow(dead_code, unused_imports)]
mod optimistic;
#[allow(dead_code, unused_imports)]
mod pause;
#[allow(dead_code, unused_imports)]
mod per_asset_decimals;
#[allow(dead_code, unused_imports)]
mod price_callback;
#[allow(dead_code, unused_imports)]
mod price_proof;
#[allow(dead_code, unused_imports)]
mod prices;
#[allow(dead_code, unused_imports)]
mod pruning;
#[allow(dead_code, unused_imports)]
mod rate_limiting;
#[allow(dead_code, unused_imports)]
mod rbac;
#[allow(dead_code, unused_imports)]
mod recovery;
#[allow(dead_code, unused_imports)]
mod reentrancy;
// #235 — Price challenge / dispute mechanism (wired in from disk).
#[allow(dead_code, unused_imports)]
mod confidence_band;
#[allow(dead_code, unused_imports)]
mod relayer;
#[allow(dead_code, unused_imports)]
mod relayer_bonds;
#[allow(dead_code, unused_imports)]
mod relayer_dashboard;
#[allow(dead_code, unused_imports)]
mod reputation;
#[allow(dead_code, unused_imports)]
mod rotation;
#[allow(dead_code, unused_imports)]
mod scheduling;
#[allow(dead_code, unused_imports)]
mod signed_submission;
#[allow(dead_code, unused_imports)]
mod simulate_batch;
#[allow(dead_code, unused_imports)]
mod source_deviation;
#[allow(dead_code, unused_imports)]
mod source_diversity;
#[allow(dead_code, unused_imports)]
mod sources;
#[allow(dead_code, unused_imports)]
mod state_channel;
#[allow(dead_code, unused_imports)]
mod state_introspection;
#[allow(dead_code, unused_imports)]
mod submission_deadline;
#[allow(dead_code, unused_imports)]
mod subscription;
// #304 — Consumer contract authorization (wired in from disk).
#[allow(dead_code, unused_imports)]
mod consumer_auth;
#[allow(dead_code, unused_imports)]
mod influence_cap;
// #305 — Price update subscription registry (wired in from disk).
#[allow(dead_code, unused_imports)]
mod price_update_subscription;
#[allow(dead_code, unused_imports)]
mod soroswap_twap;
#[allow(dead_code, unused_imports)]
mod timelock;
#[allow(dead_code, unused_imports)]
mod triggers;
#[allow(dead_code, unused_imports)]
mod ttl_batching;
#[allow(dead_code, unused_imports)]
mod types;
#[allow(dead_code, unused_imports)]
mod vdf_sampler;
#[allow(dead_code, unused_imports)]
mod verification;
#[allow(dead_code, unused_imports)]
mod whitelisting;
#[allow(dead_code, unused_imports)]
mod wormhole_relay;
#[allow(dead_code, unused_imports)]
mod zk_verify;

// ── Data-quality modules (#491 outlier filter, #492 latency analytics,
// #493 provenance, #494 disagreement index) ──
#[allow(dead_code, unused_imports)]
mod disagreement;
#[allow(dead_code, unused_imports)]
mod latency;
#[allow(dead_code, unused_imports)]
mod outlier_filter;
#[allow(dead_code, unused_imports)]
mod provenance;

// =============================================================================
// #283 — Stellar DID Integration
// =============================================================================
#[allow(dead_code, unused_imports)]
mod did;

// =============================================================================
// #282 — Bridge Oracle for Non-Stellar Assets
// =============================================================================
#[allow(dead_code, unused_imports)]
mod bridge_oracle;

// =============================================================================
// #285 — Ecosystem Metadata Registration
// =============================================================================
#[allow(dead_code, unused_imports)]
mod ecosystem_metadata;

// =============================================================================
// #284 — Event Streaming to External Databases
// =============================================================================
#[allow(dead_code, unused_imports)]
mod event_streaming;

// =============================================================================
// Canonical Cross-Chain Asset Registry
// =============================================================================
#[allow(dead_code, unused_imports)]
mod asset_registry;

// =============================================================================
// Axelar GMP Integration
// =============================================================================
#[allow(dead_code, unused_imports)]
mod axelar_gmp;

// =============================================================================
// LayerZero Integration
// =============================================================================
#[allow(dead_code, unused_imports)]
mod layerzero;

// Shared wire format / submission plumbing used by the bridge integrations above.
#[allow(dead_code, unused_imports)]
mod bridge_common;

// #226 — Cross-chain reference-price verification. Existed on disk but was never
// wired into the crate (same class of dropped-wiring bug called out at the top of
// this file); wired in now because `bridge_common` extends it for Axelar/LayerZero.
#[allow(dead_code, unused_imports)]
mod cross_chain_verify;

#[allow(dead_code, unused_imports)]
mod cross_chain_relay;
// #182 — Cross-chain relay (validator-set / event-proof verification, wired in
// from disk).

// Cross-contract governance delegation (narrow, allow-listed governor powers).
#[allow(dead_code, unused_imports)]
mod external_governance;

// Per-asset aggregation policy and freshness-weighted median.
#[allow(dead_code, unused_imports)]
mod freshness_weight;
#[allow(dead_code, unused_imports)]
mod policy;

#[allow(dead_code, unused_imports)]
mod recompute;

// #953 — modules that existed on disk but were never declared in the crate.
// Wired in so they are compiled (and their tests run) instead of rotting.
#[allow(dead_code, unused_imports)]
mod analytics;
#[allow(dead_code, unused_imports)]
mod calibration;
#[allow(dead_code, unused_imports)]
mod eth_bridge;
#[allow(dead_code, unused_imports)]
mod fixed;
#[allow(dead_code, unused_imports)]
mod gas_tracking;
#[allow(dead_code, unused_imports)]
mod hermetic_harness;
#[allow(dead_code, unused_imports)]
mod history_ring_buffer;
#[allow(dead_code, unused_imports)]
mod ibc_oracle;
#[allow(dead_code, unused_imports)]
mod market_impact;
#[allow(dead_code, unused_imports)]
mod ohlcv;
#[allow(dead_code, unused_imports)]
mod treasury;
// #484: two-tier (soft clamp / hard reject) price bounds.
#[allow(dead_code, unused_imports)]
mod price_bounds;
// #484: two-tier (soft clamp / hard reject) price bounds.
#[allow(dead_code, unused_imports)]
mod deferral;
// #485: quorum-within-window deferred publication for illiquid assets.
#[allow(dead_code, unused_imports)]
mod corrections;
#[allow(dead_code, unused_imports)]
mod staged_rollout;
// #486: authorized price corrections with an immutable revision chain.
#[allow(dead_code, unused_imports)]
mod dq_pipeline;
// #398: pre-aggregation data-quality pipeline.
#[allow(dead_code, unused_imports)]
mod watermark;
// #712: historical query completeness watermark.
#[allow(dead_code, unused_imports)]
mod spread_indicator;
// #713: consumer-visible uncertainty and confidence semantics.
#[allow(dead_code, unused_imports)]
mod retention_policy;
// #714: data retention and correction trace policy.
#[allow(dead_code, unused_imports)]
mod blackout;
// #400: blackout / quiet-period windows.
#[allow(dead_code, unused_imports)]
mod source_comparison;
// #401: cross-source comparison dashboard data.
#[allow(dead_code, unused_imports)]
mod source_lifecycle;
// #402: source onboarding / offboarding lifecycle.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod source_lifecycle_blackout_comparison_tests;

#[allow(dead_code, unused_imports)]
mod risk_tier;
// #487: closed set of asset risk tiers that supply aggregation parameters.
#[allow(dead_code, unused_imports)]
mod sanity_lattice;
// #488: cross-asset consistency relations with reject/flag/quarantine actions.
// #489: freshness-aware quorum that excludes expired submissions.
#[allow(dead_code, unused_imports)]
mod freshness_quorum;
#[allow(dead_code, unused_imports)]
mod scorecards;
// #490: per-source rolling accuracy scorecards against a leave-one-out reference.

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod circuit_breaker_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod cross_module_seam_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod case_study_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod timelock_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod config_bounds_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod cross_ref_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod override_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod timing_shape_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod multisig_rotation_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod dead_man_switch_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod capability_matrix_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod prop_tests;

// #956 — economics and relayer test suites were orphaned (never compiled).
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod fee_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod staking_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod treasury_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod quota_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod relayer_batch_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod relayer_bond_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod relayer_dashboard_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod whitelist_tests;

// #955 — storage and upgrade test suites were orphaned (never compiled).
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod storage_migration_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod storage_round_trip_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod ttl_boundary_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod snapshot_upgrade_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod explicit_history_pruning_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod compaction_sharding_budget_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod history_ring_buffer_tests;

// #505 — independent reference implementation + differential suite against it.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod reference_diff_tests;
// #505 — independent reference implementation + differential suite against it.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod reference_pricing;

// =============================================================================
// #370 — Governance Analytics Dashboard Tests
// =============================================================================
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod governance_analytics_tests;

// =============================================================================
// #372 — Timelock Queue Viewer Tests
// =============================================================================
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod timelock_queue_viewer_tests;

// =============================================================================
// #371 — Proposal Simulation Tests
// =============================================================================
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod proposal_simulation_tests;

// =============================================================================
// #373 — Treasury Management Tests
// =============================================================================
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod treasury_management_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod twap_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod optimistic_oracle_tests;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod soroswap_twap_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod string_boundary_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod fuzz_coverage_tests;
// #504 — the endpoint fuzz-surface manifest must match lib.rs.

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod input_validation_tests;
// #506 — canonicalization & validation audit (completeness, boundary, adversarial).

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod challenger_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod challenger_griefing_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod optimistic_liveness_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod fixed_point_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod channel_vdf_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod audit_log_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod rbac_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod emergency_pause_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod config_history_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod state_introspection_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod dex_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod amm_integration_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod l2_sequencer_oracle_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod oracle_sync_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod early_submission_discount_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod upgrade_simulation_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod sdk_v27_compatibility_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod cross_contract_governance_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod delta_encoding_storage_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod model_state_machine_tests;
// #513 — Model-based state-machine tests: an independently written model of the
// aggregate lifecycle, driven by deterministic random traces with shrinking.
// See docs/security/state-machine-model.md.

#[cfg(kani)]
#[allow(dead_code, unused_imports)]
mod kani_proofs;
// #512 — Bounded formal proofs (Kani) for the aggregation math. Compiled only
// under `cfg(kani)`, so it costs nothing in the contract or test builds. Run
// with `make kani-gate`. See docs/security/formal-verification.md.

// #958 — SEP-40 conformance and minimal-oracle differential suites back the
// conformance claims, so they are wired into the test build.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod sep40_integration_tests;

// #511 — Attack-regression corpus. Runs as its own CI job (make attack-gate)
// so the security corpus has an explicit time budget separate from the rest of
// the suite. See docs/security/attack-regression-corpus.md.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod attack_regression_tests;
// #511 — Attack-regression corpus. Runs as its own CI job (make attack-gate)
// so the security corpus has an explicit time budget separate from the rest of
// the suite. See docs/security/attack-regression-corpus.md.

// #954 — security suites that were previously never compiled or run.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod admin_compromise_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod adversarial_security_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod ci_security_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod cross_chain_replay_audit_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod cross_chain_security_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod decoder_forgery_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod dos_protection_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod timelock_bypass_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod wasm_binary_size_tests;

#[cfg(all(test, feature = "wasm-conformance"))]
mod wasm_conformance_tests;
// #823 — Core suites (SEP-40 conformance + attack-regression pins) run against
// the compiled release WASM, not only the native build. Gated behind the
// `wasm-conformance` feature because it needs a pre-built artifact.
// See docs/wasm-conformance.md.

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod risk_tier_sanity_freshness_scorecard_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod upgrade_artifact_binding_tests;
// #689 — Upgrade authorization is bound to the approved release artifact: a
// substituted WASM hash is refused before any mutation. See
// docs/blue-green-upgrade.md.

pub use types::{
    AdminOpLimit,
    AdminOperationType,
    AggregatePrice,
    AggregationMethod,
    AggregationRound,
    AlertSubscription,
    AmmPool,
    AmmWeightConfig,
    AnomalyExplanation,
    AnomalyRule,
    Asset,
    AssetDecimalConfig,
    AssetMetadata,
    AssetMetadataUpdate,
    AssetPricingConfig,
    AssetProofRequirement,
    AssetType,
    AuditEntry,
    AutoRenewRecord,
    BatchItem,
    BatchOperation,
    BatchSimulationResult,
    BftAggregationMethod,
    BridgeOracleConfig,
    BridgedPrice,
    CallbackRegistration,
    Challenge,
    CompactionMetadata,
    // #712 — Historical query completeness watermark
    CompletenessWatermark,
    ConfigSnapshot,
    ConfirmedPrice,
    ConsumerAccessMode,
    ConsumerInfo,
    ConsumerTier,
    ContractMetadata,
    ContribQualityRecord,
    CorrelationBand,
    CorrelationPair,
    CoverageReport,
    CrossChainPriceEntry,
    CrossChainPricePayload,
    CrossChainRelayConfig,
    CrossReferenceResult,
    DataKey,
    // #714 — Data retention and correction trace policy
    DataRetentionPolicy,
    DeadManConfig,
    DeadManState,
    DecentralizationReport,
    DegradationConfig,
    DegradationState,
    DegradationStats,
    DemeritConfig,
    DerivedFeed,
    DerivedFeedInput,
    DerivedFeedKind,
    DeviationReport,
    DexPrice,
    DisagreementRecord,
    DisqualificationStatus,
    DiversityThresholds,
    DriftReport,
    EcosystemMetadata,
    EffectivePolicy,
    EmergencyPause,
    ErrorCode,
    ExportedEntry,
    ExportedHistorySnapshot,
    ExternalDataProof,
    FeeMarketSubmission,
    FeedMetadata,
    FinalityStatus,
    FinalizedPrice,
    ForeignAssetMapping,
    FreshnessCurve,
    FrozenPrice,
    GasRecord,
    Groth16Proof,
    Groth16VerifyingKey,
    GuardianRecovery,
    HealthReport,
    HistoryStorageTier,
    LatencyReport,
    LatencySample,
    MigrationState,
    MigrationStatus,
    MultiSigOperation,
    NotificationPreference,
    Operation,
    OperationKind,
    OperationPriority,
    OperationSimulationResult,
    OperationStatus,
    OperationTemplate,
    OperationType,
    OptimisticProposal,
    OptimisticProposalStatus,
    OracleSources,
    OutlierConfig,
    OutlierExclusion,
    PendingBatch,
    PendingFeeSubmissions,
    PendingFinalityEntry,
    PendingOperation,
    PolicyOverride,
    PriceBounds,
    PriceCommit,
    PriceData,
    PriceDataWithConfidence,
    PriceEntry,
    PriceEventPayload,
    PriceHistoryEntry,
    PriceOverrideEntry,
    PriceProof,
    ProvenanceEntry,
    ProvenanceHead,
    ProvenanceRecord,
    PythAdapterConfig,
    PythFeedMapping,
    PythPriceAttestation,
    ReferenceOracleEntry,
    RelayedSubmission,
    RelayerAssetStat,
    RelayerDashboard,
    RelayerFailureReason,
    RelayerInfo,
    RenewalAttempt,
    RenewalAuthorization,
    Role,
    RoundConfig,
    RoundStatus,
    RoundTally,
    RoundVote,
    SimulationWarning,
    SoroswapPool,
    SourceDemeritState,
    SourceDidLink,
    SourceDiversityReport,
    SourceEnrollment,
    SourceGeoMetadata,
    SourceGovernance,
    SourceHealthStatus,
    SourceProposal,
    SourceRelayerDelegation,
    SourceRotationSchedule,
    SourceStakeRecord,
    SourceVerification,
    // #713 — Consumer-visible uncertainty and confidence semantics
    SpreadIndicator,
    SpreadInterpretation,
    StateAnalysis,
    StateChannel,
    StateDiff,
    StateDiffEntry,
    StateDump,
    StellarHeader,
    StorageBatchRequest,
    StorageBatchResult,
    StorageBudget,
    StorageTierDowngradeRequest,
    StorageTierInfo,
    StorageTtlEntry,
    SubscriptionExpiry,
    SubscriptionPayment,
    SubscriptionPlan,
    SubscriptionPlans,
    TemplateStep,
    TotalStorageBudget,
    TwapMethod,
    TwapResult,
    VersionedAggregatePrice,
    WeightedAggregate,
    WormholeGuardianSet,
    WormholePricePayload,
    WormholeVaa,
    ZkPriceAttestation,
};
// Types used by endpoints restored from git history.
pub use types::{
    BasketConfig, BasketConstituent, BasketContribution, BasketValue, BreakerPolicy, BreakerStatus,
    QuorumRegime, ResolvedTier, RiskTier, RoundQuorum, TierParams, VolatilityBuckets,
};
pub use types::{
    BasketRebalancePolicy, BasketStalenessPolicy, BASKET_WEIGHT_SCALE, MAX_BASKET_CONSTITUENTS,
};

use soroban_sdk::{
    constructor, contract, contractimpl, panic_with_error, Address, Bytes, BytesN, Env, Map,
    String, Symbol, Vec,
};

use crate::storage::read_registered_assets;

/// Runs `f` under the contract's single reentrancy guard idiom.
///
/// Every guarded entrypoint goes through this wrapper so the guard is entered
/// and exited in exactly one place. The guard is released on the normal return
/// path; a panic unwinds the whole invocation, so no explicit exit is needed
/// there.
fn with_reentrancy_guard<T>(env: &Env, f: impl FnOnce() -> T) -> T {
    reentrancy::enter(env);
    let result = f();
    reentrancy::exit(env);
    result
}

/// Stellar Unified Price Oracle — a multi-source, aggregating price oracle smart contract.
///
/// The contract collects price submissions from a set of whitelisted oracle sources, aggregates
/// them (median by default), and exposes both a native query API and a SEP-40 compatible
/// interface. Administrative functions are protected by admin authentication, and sensitive
/// governance operations are additionally gated behind a configurable timelock.
#[contract]
pub struct PriceOracleContract;

/// Shared body of [`PriceOracleContract::submit_price`] and
/// [`PriceOracleContract::submit_price_with_nonce`]: the two entrypoints differ
/// only in how the replay nonce is selected (`None` = assigned automatically).
fn submit_price_inner(
    env: &Env,
    source: Address,
    asset: Address,
    price: i128,
    timestamp: u64,
    nonce: Option<u64>,
) {
    with_reentrancy_guard(env, || {
        // Measure budget before and after to record last submit_price cost.
        let before_cpu = crate::gas_metering::cpu_usage(env);
        let before_mem = crate::gas_metering::mem_usage(env);
        match nonce {
            Some(nonce) => prices::submit_price(env, source, asset, price, timestamp, nonce),
            None => prices::submit_price_auto(env, source, asset, price, timestamp),
        }
        let after_cpu = crate::gas_metering::cpu_usage(env);
        let after_mem = crate::gas_metering::mem_usage(env);
        let cpu_delta = after_cpu.saturating_sub(before_cpu);
        let mem_delta = after_mem.saturating_sub(before_mem);
        crate::gas_metering::write_last_gas(
            env,
            String::from_str(env, "submit_price"),
            cpu_delta,
            mem_delta,
        );
    });
}

#[contractimpl]
impl PriceOracleContract {
    // --- Admin ---

    /// Initializes the contract atomically at deploy time (Protocol 22+).
    ///
    /// This is the `__constructor` entrypoint: it runs in the same transaction as
    /// the contract deployment, so there is no window between deploy and init in
    /// which a front-runner could claim the admin role. It must not be called
    /// directly; the Soroban host invokes it during `create_contract`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `admin` - Address that will hold administrator privileges.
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
    #[constructor]
    pub fn __constructor(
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

    /// Legacy initialisation entrypoint, retained only for contracts deployed
    /// before the `__constructor` migration (#1037).
    ///
    /// New deployments are initialised atomically by [`Self::__constructor`] and
    /// must never call this. The endpoint is therefore restricted to the
    /// migration path: it is a no-op once the contract is initialised (the
    /// underlying `admin::initialize` panics with
    /// [`ErrorCode::AlreadyInitialized`]), and it requires the supplied `admin`
    /// to authorize the call so an uninitialised legacy instance cannot be
    /// claimed by an arbitrary caller.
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

    /// Transfers administrator privileges to a new address in a single step.
    ///
    /// The current admin must authorize this call. The new admin takes effect immediately.
    ///
    /// # Deprecated
    ///
    /// Prefer the two-step flow ([`propose_admin`](Self::propose_admin) /
    /// [`accept_admin`](Self::accept_admin)): a typo or an address nobody
    /// controls would otherwise lock the contract out of every admin path.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_admin` - Address that will become the new administrator.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    #[deprecated(note = "use propose_admin + accept_admin (two-step transfer)")]
    pub fn set_admin(env: Env, new_admin: Address) {
        with_reentrancy_guard(&env, || admin::set_admin(&env, new_admin));
    }

    /// Proposes `new_admin` as the next administrator (step 1 of 2).
    ///
    /// The current admin must authorize this call. The admin role does **not**
    /// change until `new_admin` calls [`accept_admin`](Self::accept_admin).
    /// Proposing again replaces any pending proposal.
    pub fn propose_admin(env: Env, new_admin: Address) {
        reentrancy::enter(&env);
        admin::propose_admin(&env, new_admin);
        reentrancy::exit(&env);
    }

    /// Accepts a pending admin proposal (step 2 of 2).
    ///
    /// Must be called — and authorized — by the proposed new admin. The admin
    /// role changes only after this call succeeds.
    pub fn accept_admin(env: Env) {
        reentrancy::enter(&env);
        admin::accept_admin(&env);
        reentrancy::exit(&env);
    }

    /// Cancels a pending admin proposal. Admin only.
    pub fn cancel_admin_proposal(env: Env) {
        reentrancy::enter(&env);
        admin::cancel_admin_proposal(&env);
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
        with_reentrancy_guard(&env, || admin::get_admin_address(&env))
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

    pub fn get_emergency_pause(env: Env) -> Option<crate::types::EmergencyPause> {
        emergency_pause::get_emergency_pause(&env)
    }

    pub fn set_correlation_pair(
        env: Env,
        base_asset: Address,
        quote_asset: Address,
        min_ratio: u128,
        max_ratio: u128,
        enabled: bool,
    ) {
        correlation::set_correlation_pair(
            &env,
            base_asset,
            quote_asset,
            min_ratio,
            max_ratio,
            enabled,
        );
    }

    pub fn is_correlation_flagged(env: Env, source: Address, asset: Address) -> bool {
        correlation::is_correlation_flagged(&env, &source, &asset)
    }

    pub fn clear_correlation_flag(env: Env, source: Address, asset: Address) {
        correlation::clear_correlation_flag(&env, source, asset);
    }

    pub fn challenge_price(
        env: Env,
        challenger: Address,
        asset: Address,
        expected_price: i128,
        proof_data: Bytes,
    ) {
        challenger::challenge_price(&env, challenger, asset, expected_price, proof_data);
    }

    pub fn resolve_challenge(env: Env, challenge_id: u32, is_valid: bool) {
        challenger::resolve_challenge(&env, challenge_id, is_valid);
    }

    pub fn get_challenge_history(
        env: Env,
        asset: Address,
        limit: u32,
    ) -> Vec<crate::types::Challenge> {
        challenger::get_challenge_history(&env, asset, limit)
    }

    pub fn get_challenger_rewards(env: Env, challenger: Address) -> i128 {
        challenger::get_challenger_rewards(&env, challenger)
    }

    /// Number of unresolved challenges against `asset`; non-zero means disputed.
    pub fn get_open_challenge_count(env: Env, asset: Address) -> u32 {
        challenger::get_open_challenge_count(&env, asset)
    }

    pub fn get_audit_log_count(env: Env) -> u32 {
        audit_log::get_audit_log_count(&env)
    }

    pub fn get_admin_audit_log(
        env: Env,
        from_id: u32,
        limit: u32,
    ) -> Vec<crate::types::AuditEntry> {
        audit_log::get_admin_audit_log(&env, from_id, limit)
    }

    pub fn get_audit_log_head(env: Env) -> Bytes {
        audit_log::get_audit_log_head(&env)
    }

    pub fn verify_audit_chain(env: Env) -> bool {
        audit_log::verify_audit_chain(&env)
    }

    pub fn simulate_aggregation(
        env: Env,
        asset: Address,
        hypothetical_prices: Vec<(Address, i128)>,
    ) -> Option<i128> {
        crate::input_validation::validate_list_len(
            &env,
            "simulate_aggregation",
            "hypothetical_prices",
            hypothetical_prices.len(),
        );
        prices::simulate_aggregation(&env, asset, hypothetical_prices)
    }

    pub fn submit_price_merkle(
        env: Env,
        source: Address,
        root: BytesN<32>,
        proofs: Vec<prices::MerkleProof>,
    ) {
        crate::input_validation::validate_list_len(
            &env,
            "submit_price_merkle",
            "proofs",
            proofs.len(),
        );
        prices::submit_price_merkle(&env, source, root, proofs);
    }

    /// Updates the minimum number of oracle sources required before a price is aggregated.
    ///
    /// The new value must be greater than zero and must not exceed the total number of
    /// currently registered sources (when sources are already present).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_min` - New minimum-sources threshold (must be ≥ 1).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `new_min` is `0` or exceeds the
    ///   number of currently registered sources.
    pub fn set_min_sources_required(env: Env, new_min: u32) {
        with_reentrancy_guard(&env, || admin::set_min_sources_required(&env, new_min));
    }

    /// Returns the current minimum-sources threshold.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Minimum number of sources required for aggregation. Defaults to `1`.
    pub fn get_min_sources_required(env: Env) -> u32 {
        with_reentrancy_guard(&env, || admin::get_min_sources_required(&env))
    }

    /// Updates the maximum number of historical price entries retained per asset.
    ///
    /// When a new aggregate is written and the history exceeds this limit, the oldest
    /// entry is pruned and a [`HistoryPrunedEvent`](crate::events::HistoryPrunedEvent) is emitted.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_max` - New maximum history length.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_max_history_length(env: Env, new_max: u32) {
        reentrancy::enter(&env);
        admin::set_max_history_length(&env, new_max);
        reentrancy::exit(&env);
    }

    /// Returns the current maximum history length.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Maximum number of history entries kept per asset. Defaults to `100`.
    pub fn get_max_history_length(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_max_history_length(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the price resolution window in seconds (SEP-40 `resolution` field).
    ///
    /// When `resolution > 0`, [`get_price`] and the SEP-40 read methods return `None`
    /// for prices whose timestamp falls outside the window.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_resolution` - Resolution window in seconds. Use `0` to disable staleness
    ///   filtering by resolution.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_resolution(env: Env, new_resolution: u32) {
        reentrancy::enter(&env);
        admin::set_resolution(&env, new_resolution);
        reentrancy::exit(&env);
    }

    /// Returns the current price resolution window in seconds.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Resolution in seconds, or `0` if not set. Defaults to `0`.
    pub fn get_resolution(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_resolution(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Updates the decimal precision used for all prices stored by this oracle.
    ///
    /// Changing decimals does **not** retroactively rescale existing price entries.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_decimals` - New decimal precision (e.g. `18` means prices are in units of
    ///   `10^-18`).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_decimals(env: Env, new_decimals: u32) {
        reentrancy::enter(&env);
        admin::set_decimals(&env, new_decimals);
        reentrancy::exit(&env);
    }

    /// Returns the contract-wide decimal precision.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Number of decimals. Defaults to `18`.
    pub fn get_decimals(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_decimals(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Updates the human-readable description of this oracle instance.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `new_description` - New description string (max 256 characters).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::DescriptionTooLong`] — if the string exceeds 256 characters.
    pub fn set_description(env: Env, new_description: String) {
        reentrancy::enter(&env);
        admin::set_description(&env, new_description);
        reentrancy::exit(&env);
    }

    /// Returns the current oracle description string.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// The description `String`. Defaults to `"Stellar Price Oracle"`.
    pub fn get_description(env: Env) -> String {
        enter_reentrancy_guard(&env);
        let result = admin::get_description(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the maximum allowed gap (in seconds) between a submitted timestamp and
    /// the current ledger time.
    ///
    /// Submissions with a timestamp more than `threshold` seconds ahead of the ledger
    /// clock are rejected with [`ErrorCode::InvalidTimestamp`].
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `threshold` - Maximum tolerated future timestamp offset in seconds.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_timestamp_threshold(env: Env, threshold: u64) {
        reentrancy::enter(&env);
        admin::set_timestamp_threshold(&env, threshold);
        reentrancy::exit(&env);
    }

    /// Returns the current timestamp validity threshold in seconds.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Threshold in seconds. Defaults to `300` (5 minutes).
    pub fn get_timestamp_threshold(env: Env) -> u64 {
        enter_reentrancy_guard(&env);
        let result = admin::get_timestamp_threshold(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the maximum allowed price deviation, expressed in basis points (100 bp = 1 %).
    ///
    /// Submissions that deviate from the current aggregate by more than this amount are
    /// flagged. Must be in the range `[0, 100_000]`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `deviation_basis_points` - Deviation ceiling in basis points (max `100_000`).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `deviation_basis_points > 100_000`.
    pub fn set_max_price_deviation(env: Env, deviation_basis_points: u32) {
        reentrancy::enter(&env);
        admin::set_max_price_deviation(&env, deviation_basis_points);
        reentrancy::exit(&env);
    }

    /// Returns the current maximum price deviation in basis points.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Maximum deviation in basis points. Defaults to `500` (5 %).
    pub fn get_max_price_deviation(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_max_price_deviation(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the heartbeat interval — the period after which a silent source is considered
    /// inactive.
    ///
    /// Must be greater than zero.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `interval` - Heartbeat interval in seconds (must be ≥ 1).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `interval` is `0`.
    pub fn set_heartbeat_interval(env: Env, interval: u64) {
        reentrancy::enter(&env);
        admin::set_heartbeat_interval(&env, interval);
        reentrancy::exit(&env);
    }

    /// Returns the current heartbeat interval in seconds.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Heartbeat interval in seconds. Defaults to `3600` (1 hour).
    pub fn get_heartbeat_interval(env: Env) -> u64 {
        enter_reentrancy_guard(&env);
        let result = admin::get_heartbeat_interval(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the query rate limit — the maximum number of queries allowed per ledger.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `max_per_ledger` - Maximum queries per ledger (must be > 0).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_query_rate_limit(env: Env, max_per_ledger: u32) {
        admin::set_query_rate_limit(&env, max_per_ledger);
    }

    /// Returns the current query rate limit.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Query rate limit per ledger. Defaults to `100`.
    pub fn get_query_rate_limit(env: Env) -> u32 {
        admin::get_query_rate_limit(&env)
    }

    // --- Subscription ---

    /// Creates a new subscription for the consumer with the given duration plan.
    ///
    /// The `consumer` address must authorize this call. The `duration` must match
    /// a registered plan. The expiry timestamp is set to `ledger_timestamp + duration`
    /// in seconds.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `consumer` - Address of the consumer purchasing the subscription.
    /// * `duration` - Duration in seconds. Must match an existing plan.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` does not authorize the call.
    /// * [`ErrorCode::InvalidDuration`] — if `duration` does not match any registered plan.
    pub fn subscribe(env: Env, consumer: Address, duration: u32) {
        subscription::subscribe(&env, consumer, duration);
    }

    /// Renews an existing active subscription by extending its expiry with the remaining duration.
    ///
    /// The `consumer` address must authorize this call. The current subscription
    /// must not have expired. Expiry is extended by the remaining time on the subscription.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `consumer` - Address of the consumer renewing their subscription.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` does not authorize the call.
    /// * [`ErrorCode::NoData`] — if no subscription exists for `consumer`.
    /// * [`ErrorCode::SubscriptionExpired`] — if the current subscription has expired.
    pub fn renew_subscription(env: Env, consumer: Address) {
        subscription::renew_subscription(&env, consumer);
    }

    /// Returns the expiry timestamp for a consumer's subscription, or `0` if none exists.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `consumer` - Address of the consumer to query.
    ///
    /// # Returns
    ///
    /// `expiry_timestamp` if a subscription exists; `0` otherwise.
    pub fn get_subscription_expiry(env: Env, consumer: Address) -> u64 {
        subscription::get_subscription_expiry(&env, consumer)
    }

    /// Returns all available subscription plans.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// A [`SubscriptionPlans`] map of duration (seconds) to amount (stroops).
    pub fn get_subscription_plans(env: Env) -> SubscriptionPlans {
        subscription::get_subscription_plans(&env)
    }

    /// Sets the price for a subscription plan.
    ///
    /// The admin must authorize this call. If a plan with the same duration already
    /// exists, it is updated.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `duration` - Duration in seconds identifying the plan.
    /// * `amount` - Cost amount in stroops.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_subscription_price(env: Env, duration: u32, amount: i128) {
        admin::set_subscription_price(&env, duration, amount);
    }

    // --- #306: SAC Token Integration for Subscriptions ---

    /// Sets the SAC token contract used for subscription payments.  Admin-only.
    ///
    /// When configured, calls to [`subscribe`](Self::subscribe) will transfer
    /// `plan_amount` tokens from the consumer to this contract.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_subscription_token(env: Env, token_contract: Address) {
        subscription::set_subscription_token(&env, token_contract);
    }

    /// Returns the currently configured SAC token contract address, or `None`.
    pub fn get_subscription_token(env: Env) -> Option<Address> {
        subscription::get_subscription_token(&env)
    }

    /// Cancels `consumer`'s subscription and returns a pro-rated token refund
    /// for the unused portion (when a SAC token is configured).
    ///
    /// `consumer` must authorize this call.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`]       — `consumer` did not authorize the call.
    /// * [`ErrorCode::NoActiveSubscription`] — no active subscription found.
    pub fn cancel_subscription(env: Env, consumer: Address) {
        subscription::cancel_subscription(&env, consumer);
    }

    // --- #294: Native token fee collection for subscriptions ---

    /// Distributes collected subscription fees to treasury and sources/relayers.
    ///
    /// Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::NoData`] — no payment exists for consumer.
    pub fn distribute_subscription_fees(env: Env, consumer: Address) {
        reentrancy::enter(&env);
        subscription::distribute_subscription_fees(&env, &consumer);
        reentrancy::exit(&env);
    }

    /// Refunds a consumer's subscription payment.
    ///
    /// Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::NoData`] — no payment exists for consumer.
    pub fn refund_subscription(env: Env, consumer: Address) {
        reentrancy::enter(&env);
        subscription::refund_subscription_payment(&env, &consumer);
        reentrancy::exit(&env);
    }

    // --- #304: Consumer Contract Authorization ---

    /// Grants explicit access to `consumer`.  Admin-only.
    ///
    /// In `AllowedOnly` mode this consumer may query price data.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn add_authorized_consumer(env: Env, consumer: Address) {
        consumer_auth::add_authorized_consumer(&env, consumer);
    }

    /// Revokes explicit access for `consumer`.  Admin-only.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn remove_authorized_consumer(env: Env, consumer: Address) {
        consumer_auth::remove_authorized_consumer(&env, consumer);
    }

    /// Sets the global consumer access mode.  Admin-only.
    ///
    /// | `mode` | Behaviour |
    /// |--------|-----------|
    /// | `0`    | `Public` — no restrictions (default) |
    /// | `1`    | `AllowedOnly` — only allowlisted consumers |
    /// | `2`    | `BlockedOnly` — all except blocklisted consumers |
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`]     — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `mode` is not `0`, `1`, or `2`.
    pub fn set_consumer_access_mode(env: Env, mode: u32) {
        consumer_auth::set_consumer_access_mode(&env, mode);
    }

    /// Returns the current consumer access mode as a [`ConsumerAccessMode`] variant.
    pub fn get_consumer_access_mode(env: Env) -> ConsumerAccessMode {
        consumer_auth::get_consumer_access_mode(&env)
    }

    /// Returns whether `consumer` is currently authorized to query prices.
    pub fn is_consumer_authorized(env: Env, consumer: Address) -> bool {
        consumer_auth::is_consumer_authorized(&env, &consumer)
    }

    // --- #303: On-chain Price Deviation Report ---

    /// Returns deviation statistics for a source's last `num_rounds` price submissions.
    ///
    /// Each submission's deviation from the aggregate at submission time is recorded
    /// automatically by [`submit_price`](Self::submit_price).
    ///
    /// # Returns
    ///
    /// A [`DeviationReport`] with `avg_deviation_bps`, `max_deviation_bps`,
    /// `outlier_count`, `trend` (linear regression slope), and `num_rounds`.
    pub fn get_source_deviation_report(
        env: Env,
        source: Address,
        asset: Address,
        num_rounds: u32,
    ) -> DeviationReport {
        source_deviation::get_source_deviation_report(&env, source, asset, num_rounds)
    }

    // --- #305: Price Update Subscription Registry (pull-based) ---

    /// Registers `consumer` as interested in price updates for `asset`.
    ///
    /// Off-chain relayers call [`get_subscribed_consumers`](Self::get_subscribed_consumers)
    /// to discover registered consumers and dispatch pull-requests on their behalf.
    ///
    /// `consumer` must authorize this call.  Idempotent if already subscribed.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn subscribe_price_updates(env: Env, consumer: Address, asset: Address) {
        price_update_subscription::subscribe_price_updates(&env, consumer, asset);
    }

    /// Removes `consumer`'s price-update subscription for `asset`.
    ///
    /// `consumer` must authorize this call.  Idempotent if not subscribed.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn unsubscribe_price_updates(env: Env, consumer: Address, asset: Address) {
        price_update_subscription::unsubscribe_price_updates(&env, consumer, asset);
    }

    /// Returns the list of all consumers currently subscribed to `asset`.
    ///
    /// Off-chain relayers read this list and dispatch individual calls to each
    /// subscriber after a price update.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn get_subscribed_consumers(env: Env, asset: Address) -> Vec<Address> {
        price_update_subscription::get_subscribed_consumers(&env, asset)
    }

    // --- #67: Per-asset resolution ---

    /// Sets a per-asset resolution override in seconds.
    ///
    /// When set, `get_price` and SEP-40 `lastprice` use this value instead of the
    /// contract-wide resolution for the given asset. Pass `0` to clear the override
    /// (reverts to contract-wide resolution).
    pub fn set_asset_resolution(env: Env, asset: Address, resolution: u32) {
        admin::set_asset_resolution(&env, asset, resolution);
    }

    /// Returns the effective resolution in seconds for an asset.
    ///
    /// Returns the per-asset override if set, otherwise the contract-wide resolution.
    pub fn get_asset_resolution(env: Env, asset: Address) -> u32 {
        admin::get_asset_resolution(&env, asset)
    }

    // --- #69: Periodic aggregation trigger ---

    /// Triggers a price aggregation re-computation for an asset.
    ///
    /// Callable by anyone. Subject to the configured aggregation cooldown.
    /// Panics with [`ErrorCode::InvalidConfiguration`] if called within the cooldown,
    /// or [`ErrorCode::InsufficientSources`] if too few compliant sources exist.
    pub fn trigger_aggregation(env: Env, asset: Address) {
        prices::trigger_aggregation(&env, asset);
    }

    /// Sets the minimum number of ledgers that must elapse between `trigger_aggregation` calls.
    pub fn set_aggregation_cooldown(env: Env, cooldown_ledgers: u32) {
        admin::set_aggregation_cooldown(&env, cooldown_ledgers);
    }

    /// Returns the current aggregation cooldown in ledgers. Defaults to `10`.
    pub fn get_aggregation_cooldown(env: Env) -> u32 {
        admin::get_aggregation_cooldown(&env)
    }

    // --- #191: Aggregation method selection ---

    /// Sets the active price aggregation method. Admin-only.
    ///
    /// | `method` | Algorithm |
    /// |----------|-----------|
    /// | `0` | **Median** (default) — O(n) quickselect, resistant to outliers |
    /// | `1` | **Mean** — arithmetic average of all prices |
    /// | `2` | **TrimmedMean** — mean after removing top/bottom 10% |
    /// | `3` | **VWAP** — volume-weighted average |
    /// | `4` | **WeightedMedian** — median weighted by source stake/reputation |
    ///
    /// Emits `AggregationMethodChangedEvent`.
    pub fn set_aggregation_method(env: Env, method: u32) {
        reentrancy::enter(&env);
        admin::set_aggregation_method(&env, method);
        reentrancy::exit(&env);
    }

    /// Returns the current aggregation method discriminant.
    /// * `0` = Median, `1` = Mean, `2` = TrimmedMean, `3` = WeightedMedian
    pub fn get_aggregation_method(env: Env) -> u32 {
        admin::get_aggregation_method(&env)
    }

    /// Sets or clears the aggregation method for one registered asset.
    /// Pass `None` to inherit the effective class/global method.
    pub fn set_asset_aggregation_method(env: Env, asset: Address, method: Option<u32>) {
        reentrancy::enter(&env);
        admin::set_asset_aggregation_method(&env, &asset, method);
        reentrancy::exit(&env);
    }

    /// Returns the asset's explicit aggregation method override, if configured.
    pub fn get_asset_aggregation_method(env: Env, asset: Address) -> Option<u32> {
        admin::get_asset_aggregation_method(&env, &asset)
    }

    /// Returns the newest retained core-configuration snapshots.
    ///
    /// Ordering is newest-first. `count == 0` returns an empty vector. At most
    /// 100 retained snapshots are ever returned.
    pub fn get_config_history(env: Env, count: u32) -> Vec<ConfigSnapshot> {
        config_history::get_config_history(&env, count)
    }

    /// Restores a previously captured core-configuration snapshot.
    ///
    /// Snapshots the current live config first (append-only), then applies the
    /// selected version. Admin-only.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::ConfigVersionNotFound`] — if `version` is missing or pruned.
    pub fn rollback_config(env: Env, version: u32) {
        reentrancy::enter(&env);
        config_history::rollback_config(&env, version);
        reentrancy::exit(&env);
    }

    // --- #70: Min submission interval ---

    /// Sets the minimum submission interval in ledgers.
    ///
    /// Sources that have not submitted within this many ledgers since their last
    /// submission are excluded from aggregation and flagged as non-compliant.
    /// Set to `0` to disable enforcement (default).
    pub fn set_min_submission_interval(env: Env, interval_ledgers: u32) {
        admin::set_min_submission_interval(&env, interval_ledgers);
    }

    /// Returns the current minimum submission interval in ledgers. Defaults to `0` (disabled).
    pub fn get_min_submission_interval(env: Env) -> u32 {
        admin::get_min_submission_interval(&env)
    }

    /// Returns the list of sources currently compliant with the submission interval for an asset.
    pub fn get_compliant_sources(env: Env, asset: Address) -> Vec<Address> {
        prices::get_compliant_sources(&env, asset)
    }

    // --- #68: Batch operations ---

    /// Proposes a batch of admin operations to be executed atomically after the timelock delay.
    ///
    /// Returns the unique batch ID. Each `BatchOperation` carries an `op_type` (0–7) and
    /// encoded `data` matching the same format as `propose_operation`.
    pub fn propose_batch(env: Env, operations: Vec<BatchOperation>) -> u32 {
        crate::input_validation::validate_list_len(
            &env,
            "propose_batch",
            "operations",
            operations.len(),
        );
        timelock::propose_batch(&env, operations)
    }

    /// Executes a proposed batch after its timelock delay has elapsed.
    ///
    /// All operations run sequentially. Any failure rolls back the entire transaction.
    pub fn execute_batch(env: Env, batch_id: u32) {
        timelock::execute_batch(&env, batch_id);
    }

    /// Cancels a pending batch operation without executing it.
    pub fn cancel_batch(env: Env, batch_id: u32) {
        timelock::cancel_batch(&env, batch_id);
    }

    /// Dry-runs `operations` and returns a [`BatchSimulationResult`] describing what
    /// *would* happen if the batch were executed — **without committing any state changes**.
    ///
    /// Use this before calling [`propose_batch`] to catch misconfigured operations early.
    ///
    /// # Returns
    ///
    /// A [`BatchSimulationResult`] with per-operation results, warning counts, and an
    /// `all_succeed` flag indicating whether the full batch is safe to submit.
    pub fn simulate_batch(env: Env, operations: Vec<BatchOperation>) -> BatchSimulationResult {
        crate::input_validation::validate_list_len(
            &env,
            "simulate_batch",
            "operations",
            operations.len(),
        );
        simulate_batch::simulate_batch(&env, operations)
    }

    // --- Sources ---

    /// Registers a new oracle source authorized to submit prices.
    ///
    /// The admin must authorize this call. The source address must not already be registered.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the oracle source to register.
    /// * `name` - Human-readable display name for the source.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::SourceAlreadyExists`] — if `source` is already registered.
    pub fn add_source(env: Env, source: Address, name: String) {
        reentrancy::enter(&env);
        sources::add_source(&env, source, name);
        reentrancy::exit(&env);
    }

    /// Opens a pending, evidence-backed enrollment for `source` (admin only).
    /// The source becomes active only after [`Self::submit_source_evidence`]
    /// and [`Self::activate_source`].
    pub fn enroll_source(env: Env, source: Address, name: String) {
        crate::input_validation::validate_string(&env, "enroll_source", "name", &name);
        reentrancy::enter(&env);
        sources::enroll_source(&env, source, name);
        reentrancy::exit(&env);
    }

    /// Submits the four required enrollment evidence values. Must be
    /// authorized by `source`. Evidence is public on-chain.
    pub fn submit_source_evidence(
        env: Env,
        source: Address,
        identity_evidence: String,
        endpoint_ownership_evidence: String,
        operational_contact: String,
        reliability_evidence: String,
    ) {
        for (param, value) in [
            ("identity_evidence", &identity_evidence),
            ("endpoint_ownership_evidence", &endpoint_ownership_evidence),
            ("operational_contact", &operational_contact),
            ("reliability_evidence", &reliability_evidence),
        ] {
            crate::input_validation::validate_string(&env, "submit_source_evidence", param, value);
        }
        reentrancy::enter(&env);
        sources::submit_source_evidence(
            &env,
            source,
            identity_evidence,
            endpoint_ownership_evidence,
            operational_contact,
            reliability_evidence,
        );
        reentrancy::exit(&env);
    }

    /// Activates a fully evidenced enrollment (admin only).
    pub fn activate_source(env: Env, source: Address) {
        reentrancy::enter(&env);
        sources::activate_source(&env, source);
        reentrancy::exit(&env);
    }

    /// Returns the enrollment record for `source`, if any.
    pub fn get_source_enrollment(env: Env, source: Address) -> Option<SourceEnrollment> {
        sources::get_source_enrollment(&env, source)
    }

    /// Sets the maximum number of oracle sources that may be registered. `0` = unlimited.
    pub fn set_max_sources(env: Env, new_max: u32) {
        admin::set_max_sources(&env, new_max);
    }

    /// Returns the current maximum registered-source cap. Defaults to `0` (unlimited).
    pub fn get_max_sources(env: Env) -> u32 {
        admin::get_max_sources(&env)
    }

    /// Sets the maximum number of price history entries retained per asset (issue #94).
    pub fn set_max_history_per_asset(env: Env, new_max: u32) {
        admin::set_max_history_per_asset(&env, new_max);
    }

    /// Returns the current per-asset history cap. Defaults to `1000`.
    pub fn get_max_history_per_asset(env: Env) -> u32 {
        admin::get_max_history_per_asset(&env)
    }

    /// Sets the maximum number of events emitted per aggregation call (issue #92).
    pub fn set_max_events_per_call(env: Env, new_max: u32) {
        admin::set_max_events_per_call(&env, new_max);
    }

    /// Returns the current per-call event cap. Defaults to `20`.
    pub fn get_max_events_per_call(env: Env) -> u32 {
        admin::get_max_events_per_call(&env)
    }

    /// Sets the maximum number of sources used per aggregation; `0` = no limit (issue #93).
    pub fn set_max_aggregation_sources(env: Env, new_max: u32) {
        admin::set_max_aggregation_sources(&env, new_max);
    }

    /// Returns the current maximum aggregation-sources limit. Defaults to `0` (no limit).
    pub fn get_max_aggregation_sources(env: Env) -> u32 {
        admin::get_max_aggregation_sources(&env)
    }

    /// Removes an oracle source from the authorized set.
    ///
    /// The admin must authorize this call. Existing price submissions from the source
    /// are not deleted but will no longer contribute to future aggregations.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the oracle source to remove.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::SourceNotFound`] — if `source` is not currently registered.
    pub fn remove_source(env: Env, source: Address) {
        reentrancy::enter(&env);
        sources::remove_source(&env, source);
        reentrancy::exit(&env);
    }

    /// Returns whether the given address is a registered oracle source.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address to query.
    ///
    /// # Returns
    ///
    /// `true` if `source` is registered; `false` otherwise.
    pub fn is_source(env: Env, source: Address) -> bool {
        enter_reentrancy_guard(&env);
        let result = sources::is_source(&env, source);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the full registry of oracle sources and their metadata.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// An [`OracleSources`] struct containing all source addresses and their display names.
    pub fn get_oracle_sources(env: Env) -> OracleSources {
        enter_reentrancy_guard(&env);
        let result = sources::get_oracle_sources(&env);
        exit_reentrancy_guard(&env);
        result
    }

    pub fn add_source_with_assets(env: Env, source: Address, name: String, assets: Vec<Address>) {
        reentrancy::enter(&env);
        crate::input_validation::validate_list_len(
            &env,
            "add_source_with_assets",
            "assets",
            assets.len(),
        );
        sources::add_source_with_assets(&env, source, name, assets);
        reentrancy::exit(&env);
    }

    pub fn get_source_assets(env: Env, source: Address) -> Vec<Address> {
        sources::get_source_assets(&env, source)
    }

    pub fn add_source_asset(env: Env, source: Address, asset: Address) {
        reentrancy::enter(&env);
        sources::add_source_asset(&env, source, asset);
        reentrancy::exit(&env);
    }

    pub fn remove_source_asset(env: Env, source: Address, asset: Address) {
        reentrancy::enter(&env);
        sources::remove_source_asset(&env, source, asset);
        reentrancy::exit(&env);
    }

    pub fn set_source_verification(
        env: Env,
        source: Address,
        verified: bool,
        verification_method: String,
        verifier: Address,
    ) {
        reentrancy::enter(&env);
        sources::set_source_verification(&env, source, verified, verification_method, verifier);
        reentrancy::exit(&env);
    }

    pub fn get_source_verification(env: Env, source: Address) -> Option<SourceVerification> {
        sources::get_source_verification(&env, source)
    }

    pub fn rotate_source_key(env: Env, source: Address, new_address: Address) {
        reentrancy::enter(&env);
        sources::rotate_source_key(&env, source, new_address);
        reentrancy::exit(&env);
    }

    /// Records a liveness heartbeat for a source, resetting its inactivity timer.
    ///
    /// The `source` address must authorize this call. If the source was previously marked
    /// inactive, it is restored to active status and a
    /// [`SourceActiveAgainEvent`](crate::events::SourceActiveAgainEvent) is emitted.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the oracle source submitting the heartbeat.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::SourceNotFound`] — if `source` is not a registered oracle source.
    pub fn submit_heartbeat(env: Env, source: Address) {
        reentrancy::enter(&env);
        sources::submit_heartbeat(&env, source);
        reentrancy::exit(&env);
    }

    /// Returns whether the given source is currently considered inactive.
    ///
    /// A source is inactive if it has been explicitly marked so, or if the time elapsed
    /// since its last heartbeat exceeds the configured heartbeat interval.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the oracle source to check.
    ///
    /// # Returns
    ///
    /// `true` if the source is inactive; `false` otherwise.
    pub fn is_source_inactive(env: Env, source: Address) -> bool {
        enter_reentrancy_guard(&env);
        let result = sources::is_source_inactive(&env, source);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the number of oracle sources currently classified as inactive.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Count of inactive sources among all registered sources.
    pub fn get_inactive_sources(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = sources::get_inactive_sources(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the Unix timestamp of the last heartbeat submitted by a source.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the oracle source to query.
    ///
    /// # Returns
    ///
    /// Unix timestamp (seconds) of the last heartbeat, or `0` if none has been submitted.
    pub fn get_source_last_heartbeat(env: Env, source: Address) -> u64 {
        enter_reentrancy_guard(&env);
        let result = sources::get_source_last_heartbeat(&env, source);
        exit_reentrancy_guard(&env);
        result
    }

    // --- #1014: Source liveness tracking ---

    /// Return the ledger sequence number of the most recent price submission
    /// from `source` for `asset`, or `None` if the source has never submitted
    /// for that asset.
    ///
    /// This is a cheap persistent-storage read — O(1), no iteration — intended
    /// for operators and consumers that need to detect dead sources without
    /// scanning all submissions.
    pub fn source_last_seen(env: Env, source: Address, asset: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&DataKey::SrcLastSeen(source, asset))
    }

    // --- #65: Source Reputation ---

    pub fn get_source_reputation(env: Env, source: Address) -> i128 {
        sources::get_source_reputation(&env, source)
    }

    pub fn set_reputation_decay_factor(env: Env, factor: u32) {
        sources::set_reputation_decay_factor(&env, factor);
    }

    pub fn get_reputation_decay_factor(env: Env) -> u32 {
        sources::get_reputation_decay_factor(&env)
    }

    // --- #66: Phased Source Removal ---

    pub fn mark_source_for_removal(env: Env, source: Address) {
        sources::mark_source_for_removal(&env, source);
    }

    pub fn cancel_source_removal(env: Env, source: Address) {
        sources::cancel_source_removal(&env, source);
    }

    pub fn finalize_source_removal(env: Env, source: Address) {
        sources::finalize_source_removal(&env, source);
    }

    pub fn set_removal_cooldown(env: Env, ledgers: u32) {
        sources::set_removal_cooldown(&env, ledgers);
    }

    pub fn get_removal_cooldown(env: Env) -> u32 {
        sources::get_removal_cooldown(&env)
    }

    pub fn is_source_pending_removal(env: Env, source: Address) -> bool {
        sources::is_source_pending_removal(&env, source)
    }

    // --- #210: Progressive Disqualification ---

    pub fn set_demerit_config(env: Env, config: DemeritConfig) {
        reentrancy::enter(&env);
        sources::set_demerit_config(&env, config);
        reentrancy::exit(&env);
    }

    pub fn get_demerit_config(env: Env) -> DemeritConfig {
        sources::get_demerit_config(&env)
    }

    pub fn get_source_demerits(env: Env, source: Address) -> SourceDemeritState {
        sources::get_source_demerits(&env, source)
    }

    pub fn reset_source_demerits(env: Env, source: Address) {
        reentrancy::enter(&env);
        sources::reset_source_demerits(&env, source);
        reentrancy::exit(&env);
    }

    // --- #207: Multi-sig Source Governance ---

    pub fn set_source_governance(env: Env, approvers: Vec<Address>, threshold: u32) {
        reentrancy::enter(&env);
        crate::input_validation::validate_list_len(
            &env,
            "set_source_governance",
            "approvers",
            approvers.len(),
        );
        sources::set_source_governance(&env, approvers, threshold);
        reentrancy::exit(&env);
    }

    pub fn get_source_governance(env: Env) -> Option<SourceGovernance> {
        sources::get_source_governance(&env)
    }

    pub fn propose_source(env: Env, proposer: Address, source: Address, name: String) -> u32 {
        reentrancy::enter(&env);
        let id = sources::propose_source(&env, proposer, source, name);
        reentrancy::exit(&env);
        id
    }

    pub fn approve_source(env: Env, approver: Address, proposal_id: u32) {
        reentrancy::enter(&env);
        sources::approve_source(&env, approver, proposal_id);
        reentrancy::exit(&env);
    }

    pub fn get_source_proposal(env: Env, proposal_id: u32) -> SourceProposal {
        sources::get_source_proposal(&env, proposal_id)
    }

    // --- #208: Source Geolocation & Decentralization Metrics ---

    pub fn set_source_geo(env: Env, source: Address, metadata: SourceGeoMetadata) {
        reentrancy::enter(&env);
        sources::set_source_geo(&env, source, metadata);
        reentrancy::exit(&env);
    }

    pub fn get_source_geo(env: Env, source: Address) -> Option<SourceGeoMetadata> {
        sources::get_source_geo(&env, source)
    }

    pub fn get_decentralization_report(env: Env) -> DecentralizationReport {
        sources::get_decentralization_report(&env)
    }

    // --- #399: Source diversity — effective independence ---
    //
    // `get_source_diversity` is the hardened successor to
    // `get_decentralization_report`: it measures failure-domain independence
    // (infra / upstream / owner) instead of counting jurisdiction labels, and
    // reports `effective_independent_count` alongside the raw count so the
    // Sybil / nominal-diversity trap is visible on dashboards and alerts.

    pub fn get_source_diversity(env: Env) -> SourceDiversityReport {
        source_diversity::get_source_diversity(&env)
    }

    pub fn set_source_diversity(
        env: Env,
        source: Address,
        infra: String,
        upstream: String,
        owner: String,
    ) {
        reentrancy::enter(&env);
        source_diversity::set_source_diversity(&env, source, infra, upstream, owner);
        reentrancy::exit(&env);
    }

    pub fn set_diversity_thresholds(env: Env, min_effective_sources: u32, max_hhi_per_axis: u32) {
        reentrancy::enter(&env);
        source_diversity::set_diversity_thresholds(&env, min_effective_sources, max_hhi_per_axis);
        reentrancy::exit(&env);
    }

    pub fn get_diversity_thresholds(env: Env) -> DiversityThresholds {
        source_diversity::get_diversity_thresholds(&env)
    }

    pub fn check_diversity_alert(env: Env) -> bool {
        reentrancy::enter(&env);
        let fired = source_diversity::check_diversity_alert(&env);
        reentrancy::exit(&env);
        fired
    }

    pub fn get_last_diversity_breach_ledger(env: Env) -> Option<u32> {
        source_diversity::get_last_diversity_breach_ledger(&env)
    }

    // --- #495: Degraded-mode serving analytics ---

    /// Sets the degraded-read instrumentation configuration. Admin-only.
    pub fn set_degradation_config(env: Env, config: DegradationConfig) {
        reentrancy::enter(&env);
        degradation::set_config(&env, config);
        reentrancy::exit(&env);
    }

    pub fn get_degradation_config(env: Env) -> DegradationConfig {
        degradation::get_config(&env)
    }

    /// Degradation counts for `asset` over the current rolling window.
    pub fn get_degradation_stats(env: Env, asset: Address) -> DegradationStats {
        degradation::get_stats(&env, &asset)
    }

    /// Degradation counts for `asset` over an explicit (possibly older) window.
    pub fn get_degradation_window_stats(env: Env, asset: Address, window: u32) -> DegradationStats {
        degradation::get_window_stats(&env, &asset, window)
    }

    // --- #496: Anomaly explanation reports ---

    /// Sets the bounded retention (ring size) for explanation logs. Admin-only.
    pub fn set_anomaly_retention(env: Env, retention: u32) {
        reentrancy::enter(&env);
        explanation::set_retention(&env, retention);
        reentrancy::exit(&env);
    }

    pub fn get_anomaly_retention(env: Env) -> u32 {
        explanation::get_retention(&env)
    }

    /// Explanations addressed to `source` for `asset` (oldest first).
    pub fn get_flag_explanations(
        env: Env,
        asset: Address,
        source: Address,
    ) -> Vec<AnomalyExplanation> {
        explanation::get_for_source(&env, &asset, &source)
    }

    /// Explains what would happen to a submission, without changing state.
    ///
    /// A rejecting path reverts, so it cannot leave a durable record behind.
    /// This pure view evaluates the same rules in the same order and returns
    /// the explanation the submission would get, or `None` if it would be
    /// accepted. `rule_id` identifies the rule, `observed` / `reference` /
    /// `threshold` are the values it compared, and `rejected` says whether the
    /// submission would be refused outright.
    pub fn explain_submission(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
    ) -> Option<AnomalyExplanation> {
        explanation::explain_submission(&env, &source, &asset, price, timestamp)
    }

    /// The most recent explanation addressed to `source` for `asset`.
    pub fn get_latest_flag_explanation(
        env: Env,
        asset: Address,
        source: Address,
    ) -> Option<AnomalyExplanation> {
        explanation::latest_for_source(&env, &asset, &source)
    }

    /// Aggregate-level explanations for `asset` — the operator view.
    pub fn get_aggregate_flag_explanations(env: Env, asset: Address) -> Vec<AnomalyExplanation> {
        explanation::get_for_asset(&env, &asset)
    }

    // --- #497: Oracle-vs-benchmark drift detection ---

    /// Sets the drift alert thresholds. Admin-only.
    pub fn set_drift_thresholds(
        env: Env,
        min_samples: u32,
        bias_threshold_bps: i128,
        max_alignment_secs: u64,
    ) {
        reentrancy::enter(&env);
        drift::set_thresholds(
            &env,
            drift::DriftThresholds {
                min_samples,
                bias_threshold_bps,
                max_alignment_secs,
            },
        );
        reentrancy::exit(&env);
    }

    pub fn get_drift_thresholds(env: Env) -> (u32, i128, u64) {
        let t = drift::get_thresholds(&env);
        (t.min_samples, t.bias_threshold_bps, t.max_alignment_secs)
    }

    /// Records one time-aligned oracle-vs-benchmark comparison.
    ///
    /// Permissionless: a benchmark feed is untrusted input, and the recorded
    /// sample has no effect on any on-chain price.
    pub fn record_drift_sample(
        env: Env,
        asset: Address,
        oracle_price: i128,
        oracle_timestamp: u64,
        benchmark_price: i128,
        benchmark_timestamp: u64,
    ) -> Option<i128> {
        reentrancy::enter(&env);
        let bias = drift::record_sample(
            &env,
            &asset,
            oracle_price,
            oracle_timestamp,
            benchmark_price,
            benchmark_timestamp,
        );
        reentrancy::exit(&env);
        bias
    }

    /// Long-horizon drift metrics for `asset`. Pure read; never mutates prices.
    pub fn get_drift_report(env: Env, asset: Address) -> DriftReport {
        drift::get_report(&env, &asset)
    }

    /// Clears the drift window and misaligned counter for `asset`. Admin-only.
    pub fn reset_drift_window(env: Env, asset: Address) {
        reentrancy::enter(&env);
        drift::reset_window(&env, asset);
        reentrancy::exit(&env);
    }

    // --- #398: Pre-aggregation data-quality pipeline ---

    /// Sets the per-asset DQ thresholds. Admin-only.
    pub fn set_dq_config(env: Env, asset: Address, config: dq_pipeline::DqConfig) {
        reentrancy::enter(&env);
        dq_pipeline::set_config(&env, asset, config);
        reentrancy::exit(&env);
    }

    /// Removes the DQ thresholds for `asset`. Admin-only.
    pub fn clear_dq_config(env: Env, asset: Address) {
        reentrancy::enter(&env);
        dq_pipeline::clear_config(&env, asset);
        reentrancy::exit(&env);
    }

    pub fn get_dq_config(env: Env, asset: Address) -> Option<dq_pipeline::DqConfig> {
        dq_pipeline::get_config(&env, &asset)
    }

    pub fn get_dq_anchor(env: Env, asset: Address) -> Option<dq_pipeline::DqAnchor> {
        dq_pipeline::get_anchor(&env, &asset)
    }

    // --- #400: Blackout / quiet-period windows ---

    /// Schedules a blackout window `[start, end)` for `asset`. Admin-only.
    pub fn schedule_blackout(env: Env, asset: Address, start: u64, end: u64) {
        reentrancy::enter(&env);
        blackout::schedule(&env, asset, start, end);
        reentrancy::exit(&env);
    }

    /// Extends the pending or active window for `asset`. Admin-only.
    pub fn extend_blackout(env: Env, asset: Address, new_end: u64) {
        reentrancy::enter(&env);
        blackout::extend(&env, asset, new_end);
        reentrancy::exit(&env);
    }

    /// Cancels the pending or active window for `asset`. Admin-only.
    pub fn cancel_blackout(env: Env, asset: Address) {
        reentrancy::enter(&env);
        blackout::cancel(&env, asset);
        reentrancy::exit(&env);
    }

    /// Records a volatility signal; opens a window at quorum.
    pub fn signal_volatility(env: Env, source: Address, asset: Address) -> bool {
        reentrancy::enter(&env);
        let opened = blackout::signal_volatility(&env, source, asset);
        reentrancy::exit(&env);
        opened
    }

    pub fn set_volatility_quorum(env: Env, quorum: u32) {
        blackout::set_volatility_quorum(&env, quorum);
    }

    pub fn get_blackout(env: Env, asset: Address) -> Option<blackout::BlackoutWindow> {
        blackout::get_window(&env, &asset)
    }

    // --- #401: Cross-source comparison dashboard ---

    /// Enables or disables per-round comparison indexing for `asset`. Admin-only.
    pub fn set_source_comparison(env: Env, asset: Address, enabled: bool) {
        source_comparison::set_enabled(&env, asset, enabled);
    }

    /// Deviation, collusion, influence and exclusion report for `asset`.
    pub fn get_source_comparison(env: Env, asset: Address) -> source_comparison::ComparisonReport {
        source_comparison::report(&env, &asset)
    }

    // --- #402: Source onboarding / offboarding lifecycle ---

    pub fn set_lifecycle_config(env: Env, config: source_lifecycle::LifecycleConfig) {
        source_lifecycle::set_config(&env, config);
    }

    /// Registers `source` bound to `identity` and starts probation. Admin-only.
    pub fn onboard_source(env: Env, source: Address, name: String, identity: BytesN<32>) {
        crate::input_validation::validate_string(&env, "onboard_source", "name", &name);
        reentrancy::enter(&env);
        source_lifecycle::onboard(&env, source, name, identity);
        reentrancy::exit(&env);
    }

    /// Lifts probation once the probation period and bond steps pass.
    pub fn graduate_source(env: Env, source: Address) {
        source_lifecycle::graduate(&env, source);
    }

    pub fn get_onboarding_checklist(
        env: Env,
        source: Address,
    ) -> source_lifecycle::OnboardingChecklist {
        source_lifecycle::checklist(&env, &source)
    }

    /// Atomically offboards `source`, slashing its bond when `evidence_asset`
    /// proves malfeasance. Admin-only.
    pub fn offboard_source(env: Env, source: Address, evidence_asset: Option<Address>) {
        reentrancy::enter(&env);
        source_lifecycle::offboard(&env, source, evidence_asset);
        reentrancy::exit(&env);
    }

    // --- #498: Source coverage gap analysis ---

    /// Sets the coverage thresholds. Admin-only.
    pub fn set_coverage_thresholds(env: Env, min_independent_sources: u32, window_ledgers: u32) {
        reentrancy::enter(&env);
        coverage::set_thresholds(
            &env,
            coverage::CoverageThresholds {
                min_independent_sources,
                window_ledgers,
            },
        );
        reentrancy::exit(&env);
    }

    pub fn get_coverage_thresholds(env: Env) -> (u32, u32) {
        let t = coverage::get_thresholds(&env);
        (t.min_independent_sources, t.window_ledgers)
    }

    /// Independence and temporal coverage report for `asset`. Read-only.
    pub fn get_coverage_report(env: Env, asset: Address) -> CoverageReport {
        coverage::get_report(&env, &asset)
    }

    /// Assets whose independent coverage is below the threshold. Read-only.
    pub fn get_coverage_gap_list(env: Env) -> Vec<Address> {
        coverage::get_gap_list(&env)
    }

    // --- #209: Source Heartbeat Liveness Bond ---

    pub fn set_source_bond(env: Env, amount: i128) {
        reentrancy::enter(&env);
        sources::set_source_bond(&env, amount);
        reentrancy::exit(&env);
    }

    pub fn get_source_bond(env: Env) -> i128 {
        sources::get_source_bond(&env)
    }

    /// Sets an explicit weighted-median aggregation weight for a source.
    /// Pass `0` to clear the override and use stake/reputation.
    pub fn set_source_weight(env: Env, source: Address, weight: u32) {
        reentrancy::enter(&env);
        sources::set_source_weight(&env, source, weight);
        reentrancy::exit(&env);
    }

    /// Returns an explicit source aggregation weight, if configured.
    pub fn get_source_weight(env: Env, source: Address) -> Option<u32> {
        sources::get_source_weight(&env, source)
    }

    pub fn deposit_source_bond(env: Env, source: Address) {
        reentrancy::enter(&env);
        sources::deposit_source_bond(&env, source);
        reentrancy::exit(&env);
    }

    pub fn get_source_deposited_bond(env: Env, source: Address) -> i128 {
        sources::get_source_deposited_bond(&env, source)
    }

    pub fn set_stake_token_contract(env: Env, token: Address) {
        reentrancy::enter(&env);
        crate::reputation::set_stake_token_contract(&env, token);
        reentrancy::exit(&env);
    }

    pub fn get_stake_token_contract(env: Env) -> Option<Address> {
        crate::reputation::get_stake_token_contract(&env)
    }

    /// Sets per-source deviation tolerance in basis points (admin only).
    /// Set to 0 to clear and fall back to global tolerance.
    pub fn set_source_deviation_tolerance(env: Env, source: Address, tolerance_bps: u32) {
        source_deviation::set_source_deviation_tolerance(&env, source, tolerance_bps);
    }

    /// Returns per-source deviation tolerance in bps, or None if global is used.
    pub fn get_source_deviation_tolerance(env: Env, source: Address) -> Option<u32> {
        source_deviation::get_source_deviation_tolerance(&env, &source)
    }

    // --- Assets ---

    /// Sets the maximum number of assets that can be registered.
    ///
    /// Admin must authorize this call.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `count` is `0`.
    pub fn set_max_assets(env: Env, count: u32) {
        admin::set_max_assets(&env, count);
    }

    /// Returns the configured maximum number of assets that can be registered.
    ///
    /// Defaults to `100`.
    pub fn get_max_assets(env: Env) -> u32 {
        admin::get_max_assets(&env)
    }

    /// Registers an asset so it can receive price submissions.
    ///
    /// The admin must authorize this call. An asset cannot receive prices until it is
    /// registered.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the Stellar token to register.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetAlreadyRegistered`] — if the asset is already registered.
    pub fn register_asset(env: Env, asset: Address) {
        reentrancy::enter(&env);
        assets::register_asset(&env, asset);
        reentrancy::exit(&env);
    }

    /// Removes an asset from the registry and deletes its aggregate price entry.
    ///
    /// The admin must authorize this call. Historical entries stored in temporary
    /// storage are not explicitly removed but will expire naturally.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to unregister.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if the asset is not currently registered.
    pub fn unregister_asset(env: Env, asset: Address) {
        reentrancy::enter(&env);
        assets::unregister_asset(&env, asset);
        reentrancy::exit(&env);
    }

    // --- Asset Lifecycle: Disable/Enable ---

    /// Temporarily disables an asset, blocking new submissions and aggregations.
    ///
    /// Disabled assets cannot serve current aggregated prices (queries return `AssetDisabled`).
    /// Historical prices remain queryable for audit and reconciliation.
    ///
    /// The admin must authorize this call.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to disable.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if the asset is not currently registered.
    pub fn disable_asset(env: Env, asset: Address) {
        enter_reentrancy_guard(&env);
        admin::disable_asset(&env, asset);
        exit_reentrancy_guard(&env);
    }

    /// Re-enables a disabled asset, allowing submissions and aggregations to resume.
    ///
    /// The admin must authorize this call.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to enable.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if the asset is not currently registered.
    pub fn enable_asset(env: Env, asset: Address) {
        enter_reentrancy_guard(&env);
        admin::enable_asset(&env, asset);
        exit_reentrancy_guard(&env);
    }

    /// Queries whether an asset is disabled.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to check.
    ///
    /// # Returns
    ///
    /// `true` if the asset is disabled; `false` if active or not registered.
    pub fn is_asset_disabled(env: Env, asset: Address) -> bool {
        enter_reentrancy_guard(&env);
        let result = admin::is_asset_disabled(&env, &asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Queries when an asset was disabled (ledger sequence number).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to check.
    ///
    /// # Returns
    ///
    /// Ledger sequence number when disabled, or 0 if not disabled.
    pub fn get_asset_disabled_at(env: Env, asset: Address) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_asset_disabled_at(&env, &asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns whether the given asset contract address is currently registered.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Asset contract address to query.
    ///
    /// # Returns
    ///
    /// `true` if registered; `false` otherwise.
    pub fn is_asset_registered(env: Env, asset: Address) -> bool {
        enter_reentrancy_guard(&env);
        let result = assets::is_asset_registered(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    // --- Asset Inactivity (#301) ---

    /// Sets the global default inactivity timeout in ledgers (admin only, 0 = disabled).
    pub fn set_inactivity_timeout(env: Env, timeout_ledgers: u32) {
        asset_inactivity::set_inactivity_timeout(&env, timeout_ledgers);
    }

    pub fn get_inactivity_timeout(env: Env) -> u32 {
        asset_inactivity::get_inactivity_timeout(&env)
    }

    /// Sets per-asset inactivity timeout override (admin only, 0 = use global).
    pub fn set_asset_inactivity_timeout(env: Env, asset: Address, timeout_ledgers: u32) {
        asset_inactivity::set_asset_inactivity_timeout(&env, asset, timeout_ledgers);
    }

    pub fn get_asset_inactivity_timeout(env: Env, asset: Address) -> u32 {
        asset_inactivity::get_asset_inactivity_timeout(&env, &asset)
    }

    /// Returns true if the asset is considered inactive (past its timeout).
    pub fn is_asset_inactive(env: Env, asset: Address) -> bool {
        asset_inactivity::is_asset_inactive(&env, &asset)
    }

    /// Admin: check an asset and deregister it if it exceeds inactivity threshold.
    pub fn check_and_deregister_if_inactive(env: Env, asset: Address) {
        asset_inactivity::check_and_deregister_if_inactive(&env, asset);
    }

    pub fn set_price_bounds(
        env: Env,
        asset: Address,
        min_price: i128,
        max_price: i128,
        max_change_bps_per_ledger: u32,
    ) {
        reentrancy::enter(&env);
        assets::set_price_bounds(&env, asset, min_price, max_price, max_change_bps_per_ledger);
        reentrancy::exit(&env);
    }

    pub fn get_price_bounds(env: Env, asset: Address) -> PriceBounds {
        assets::get_price_bounds(&env, asset)
    }

    pub fn pause_asset(env: Env, asset: Address) {
        reentrancy::enter(&env);
        assets::pause_asset(&env, asset);
        reentrancy::exit(&env);
    }

    pub fn unpause_asset(env: Env, asset: Address) {
        reentrancy::enter(&env);
        assets::unpause_asset(&env, asset);
        reentrancy::exit(&env);
    }

    pub fn is_asset_paused(env: Env, asset: Address) -> bool {
        assets::is_asset_paused(&env, &asset)
    }

    pub fn is_circuit_breaker_tripped(env: Env, asset: Address) -> bool {
        assets::is_circuit_breaker_tripped(&env, &asset)
    }

    // --- Optimistic Oracle ---

    pub fn propose_price(
        env: Env,
        proposer: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        bond_amount: i128,
    ) -> u32 {
        reentrancy::enter(&env);
        let result =
            optimistic::propose_price(&env, proposer, asset, price, timestamp, bond_amount);
        reentrancy::exit(&env);
        result
    }

    pub fn dispute_proposal(env: Env, disputer: Address, proposal_id: u32) {
        reentrancy::enter(&env);
        optimistic::dispute_proposal(&env, disputer, proposal_id);
        reentrancy::exit(&env);
    }

    pub fn resolve_dispute(env: Env, proposal_id: u32, resolution: bool) {
        reentrancy::enter(&env);
        optimistic::resolve_dispute(&env, proposal_id, resolution);
        reentrancy::exit(&env);
    }

    pub fn get_proposal(env: Env, proposal_id: u32) -> Option<OptimisticProposal> {
        optimistic::get_proposal(&env, proposal_id)
    }

    /// Resolves a disputed optimistic proposal using off-chain external data (#291).
    ///
    /// Admin-only. Validates the external proof (source registration, timestamp, signature
    /// commitment) and writes the external price into the main oracle aggregate.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `proposal_id` - The disputed proposal to resolve.
    /// * `external_price` - The off-chain verified price to write.
    /// * `proof` - External data proof from a registered source.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::ProposalNotFound`] — proposal does not exist.
    /// * [`ErrorCode::ProposalNotDisputed`] — proposal is not in disputed state.
    /// * [`ErrorCode::ProposalAlreadyResolved`] — proposal is already resolved/finalized.
    /// * [`ErrorCode::InvalidExternalProof`] — proof validation failed.
    pub fn resolve_via_external_data(
        env: Env,
        proposal_id: u32,
        external_price: i128,
        proof: ExternalDataProof,
    ) {
        reentrancy::enter(&env);
        optimistic::resolve_via_external_data(&env, proposal_id, external_price, proof);
        reentrancy::exit(&env);
    }

    /// Returns all active optimistic proposals (Pending or Disputed), finalizing
    /// any expired entries on the fly.
    pub fn get_active_proposals(env: Env) -> Vec<OptimisticProposal> {
        optimistic::get_active_proposals(&env)
    }

    /// Sets the dispute window (in ledgers) applied to new optimistic proposals.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `dispute_window_ledgers` is `0`.
    pub fn set_optimistic_dispute_window(env: Env, dispute_window_ledgers: u32) {
        admin::set_optimistic_dispute_window(&env, dispute_window_ledgers);
    }

    /// Returns the dispute window (in ledgers) applied to new optimistic proposals.
    pub fn get_optimistic_dispute_window(env: Env) -> u32 {
        admin::get_optimistic_dispute_window(&env)
    }

    /// Sets the minimum bond required to propose or dispute an optimistic price.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `min_bond` is `<= 0`.
    pub fn set_optimistic_min_bond(env: Env, min_bond: i128) {
        admin::set_optimistic_min_bond(&env, min_bond);
    }

    /// Returns the minimum bond required to propose or dispute an optimistic price.
    pub fn get_optimistic_min_bond(env: Env) -> i128 {
        admin::get_optimistic_min_bond(&env)
    }

    // --- Prices ---

    /// Submits a price observation for an asset from an authorized oracle source.
    ///
    /// The `source` address must authorize this call. After storing the individual
    /// submission, the contract re-aggregates all available source prices. If the
    /// number of contributing sources meets `min_sources_required`, the aggregate is
    /// updated and a history entry is recorded.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the submitting oracle source. Must authorize this call.
    /// * `asset` - Contract address of the asset being priced.
    /// * `price` - Raw price value scaled by `10^decimals`. Must be greater than `0`.
    /// * `timestamp` - Unix timestamp (seconds) of the observation. Must not exceed
    ///   `ledger_time + timestamp_threshold`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::ContractPaused`] — if the contract is currently paused.
    /// * [`ErrorCode::NotAuthorized`] — if the source is suspended or not authorized.
    /// * [`ErrorCode::SourceNotFound`] — if `source` is not a registered oracle source.
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::InvalidPrice`] — if `price` is ≤ 0.
    /// * [`ErrorCode::PriceBelowMinimum`] — if `price` is below the asset's minimum price.
    /// * [`ErrorCode::InvalidTimestamp`] — if `timestamp` is too far in the future.
    pub fn submit_price(env: Env, source: Address, asset: Address, price: i128, timestamp: u64) {
        submit_price_inner(&env, source, asset, price, timestamp, None);
    }

    /// Identical to [`submit_price`](Self::submit_price), but the caller supplies
    /// the replay nonce explicitly instead of having it assigned automatically.
    ///
    /// Use this when the caller tracks nonces itself (for example to make
    /// retries idempotent); the nonce must be strictly greater than the last
    /// nonce accepted for `source`.
    ///
    /// # Errors
    ///
    /// In addition to the errors documented on
    /// [`submit_price`](Self::submit_price):
    /// * [`ErrorCode::InvalidNonce`] — if `nonce` is not greater than the last
    ///   accepted nonce for `source`.
    pub fn submit_price_with_nonce(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        nonce: u64,
    ) {
        submit_price_inner(&env, source, asset, price, timestamp, Some(nonce));
    }

    pub fn submit_price_with_volume(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        volume: Option<i128>,
    ) {
        reentrancy::enter(&env);
        prices::submit_price_with_volume(&env, source, asset, price, timestamp, volume);
        reentrancy::exit(&env);
    }

    /// Submits prices for multiple assets in a single atomic transaction.
    ///
    /// Authorization is checked once for `source`. All entries are validated before any
    /// are written — if any entry fails validation the entire call panics (all-or-nothing).
    /// Aggregation is triggered for each asset after all submissions are stored.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `source` - Address of the submitting oracle source. Must authorize this call.
    /// * `asset_prices` - List of `(asset, price, timestamp)` tuples to submit.
    ///
    /// # Errors
    ///
    /// Same error conditions as `submit_price`, applied per entry.
    pub fn submit_prices(env: Env, source: Address, asset_prices: Vec<(Address, i128, u64)>) {
        crate::input_validation::validate_list_len(
            &env,
            "submit_prices",
            "asset_prices",
            asset_prices.len(),
        );
        prices::submit_prices(&env, source, asset_prices);
    }

    // --- Off-chain signature-verified price submission (#216) ---

    /// Registers (or rotates) the Ed25519 public key `source` uses to sign
    /// off-chain price proofs for [`submit_price_with_proof`]. Must be
    /// authorized by `source`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::SourceNotFound`] — `source` is not a registered oracle source.
    pub fn register_submission_key(env: Env, source: Address, public_key: BytesN<32>) {
        signed_submission::register_submission_key(&env, source, public_key);
    }

    /// Submits a price on behalf of `source` using a pre-signed Ed25519 proof
    /// instead of `source`'s Soroban transaction authorization. Callable by
    /// anyone (typically a relayer bundling proofs from many sources).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::ContractPaused`] — the contract is currently paused.
    /// * [`ErrorCode::SourceNotFound`] — `source` is not a registered oracle source.
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::SigningKeyNotRegistered`] — `source` has no registered submission key.
    /// * [`ErrorCode::SignatureExpired`] — `expiration_ledger` has already passed.
    /// * [`ErrorCode::InvalidNonce`] — `nonce` does not exceed the source's last accepted nonce.
    /// * [`ErrorCode::NotAuthorized`] — the Ed25519 signature is invalid, or `source` is suspended.
    /// * [`ErrorCode::InvalidPrice`] / [`ErrorCode::PriceBelowMinimum`] / [`ErrorCode::InvalidTimestamp`]
    pub fn submit_price_with_proof(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        nonce: u64,
        expiration_ledger: u32,
        signature: BytesN<64>,
    ) {
        signed_submission::submit_price_with_proof(
            &env,
            source,
            asset,
            price,
            timestamp,
            nonce,
            expiration_ledger,
            signature,
        );
    }

    // --- Configurable aggregation triggers (#218) ---

    /// Sets the minimum number of seconds between time-triggered
    /// aggregations for `asset`. `0` disables the time-based trigger.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    pub fn set_time_trigger(env: Env, asset: Address, interval_seconds: u64) {
        triggers::set_time_trigger(&env, asset, interval_seconds);
    }

    /// Returns the configured time-trigger interval (seconds) for `asset`. `0` = disabled.
    pub fn get_time_trigger(env: Env, asset: Address) -> u64 {
        triggers::get_time_trigger(&env, asset)
    }

    /// Sets the number of new submissions that auto-trigger aggregation for
    /// `asset`. `0` disables the threshold-based trigger.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    pub fn set_submission_threshold_trigger(env: Env, asset: Address, threshold: u32) {
        triggers::set_submission_threshold_trigger(&env, asset, threshold);
    }

    /// Returns the configured submission-count trigger threshold for `asset`. `0` = disabled.
    pub fn get_submission_threshold_trigger(env: Env, asset: Address) -> u32 {
        triggers::get_submission_threshold_trigger(&env, asset)
    }

    /// Sets the price deviation (in basis points) that auto-triggers
    /// aggregation for `asset`. `0` disables the deviation-based trigger.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::InvalidConfiguration`] — `deviation_bps` exceeds `100_000`.
    pub fn set_deviation_trigger(env: Env, asset: Address, deviation_bps: u32) {
        triggers::set_deviation_trigger(&env, asset, deviation_bps);
    }

    /// Returns the configured deviation trigger threshold (bps) for `asset`. `0` = disabled.
    pub fn get_deviation_trigger(env: Env, asset: Address) -> u32 {
        triggers::get_deviation_trigger(&env, asset)
    }

    /// Permissionless keeper endpoint: re-aggregates `asset` if at least the
    /// configured time-trigger interval has elapsed since the last
    /// trigger-driven aggregation. Returns `true` if aggregation ran.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    pub fn poke_time_trigger(env: Env, asset: Address) -> bool {
        triggers::poke_time_trigger(&env, asset)
    }

    /// Returns current budget counters and the last recorded gas usage.
    ///
    /// Returns `(cpu_instructions_used, memory_bytes_used, last_recorded)` where
    /// `last_recorded` is the `GasRecord` for the most-recent submit/aggregate.
    pub fn get_gas_stats(env: Env) -> (u64, u64, Option<GasRecord>) {
        let cpu = crate::gas_metering::cpu_usage(&env);
        let mem = crate::gas_metering::mem_usage(&env);
        let last = crate::gas_metering::read_last_gas(&env);
        (cpu, mem, last)
    }

    /// Returns storage TTL status for well-known keys. Remaining TTL is `0`
    /// when the runtime does not expose a retrievable TTL value.
    pub fn get_storage_ttl_status(env: Env) -> Vec<StorageTtlEntry> {
        crate::storage::get_storage_ttl_status(&env)
    }

    /// Returns the latest aggregate price for an asset, filtered by a maximum age.
    ///
    /// When `max_age > 0`, returns `None` and emits a
    /// [`PriceStaleEvent`](crate::events::PriceStaleEvent) if the price timestamp is older
    /// than `ledger_time - max_age`. The configured `resolution` window is applied
    /// independently; both filters must pass.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to query.
    /// * `max_age` - Maximum acceptable age of the price in seconds. Use `0` to disable
    ///   the age check (resolution filtering still applies).
    ///
    /// # Returns
    ///
    /// `Some(`[`AggregatePrice`]`)` if a fresh aggregate exists; `None` otherwise.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::RateLimitExceeded`] — if the caller has exceeded the query rate limit.
    pub fn get_price(env: Env, asset: Address, max_age: u64) -> Option<AggregatePrice> {
        enter_reentrancy_guard(&env);
        let result = prices::get_price(&env, asset, max_age);
        exit_reentrancy_guard(&env);
        result
    }

    /// Consumer-authorized variant of [`get_price`](Self::get_price).
    ///
    /// `consumer` must authorize this call and must be permitted under the current
    /// [`ConsumerAccessMode`].  All other behaviour is identical to `get_price`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` is not allowed under the
    ///   current access mode.
    pub fn get_price_authorized(
        env: Env,
        consumer: Address,
        asset: Address,
        max_age: u64,
    ) -> Option<AggregatePrice> {
        consumer.require_auth();
        consumer_auth::check_consumer_authorized(&env, &consumer);
        enter_reentrancy_guard(&env);
        let result = prices::get_price(&env, asset, max_age);
        exit_reentrancy_guard(&env);
        result
    }

    pub fn get_price_with_confidence(env: Env, asset: Address) -> Option<(AggregatePrice, u32)> {
        prices::get_price_with_confidence(&env, asset)
    }

    /// Sets an emergency fallback price for `asset` with a mandatory expiry (#1013).
    pub fn set_emergency_fallback_price(
        env: Env,
        asset: Address,
        price: i128,
        expires_at: u64,
        reason: String,
    ) {
        emergency_fallback::set_emergency_fallback_price(&env, asset, price, expires_at, reason);
    }

    /// Clears any configured emergency fallback price for `asset` (#1013).
    pub fn clear_emergency_fallback_price(env: Env, asset: Address) {
        emergency_fallback::clear_emergency_fallback_price(&env, asset);
    }

    /// Returns the active (non-expired) emergency fallback price for `asset`, if any (#1013).
    pub fn get_emergency_fallback_price(
        env: Env,
        asset: Address,
    ) -> Option<types::EmergencyFallbackPrice> {
        emergency_fallback::get_emergency_fallback_price(&env, asset)
    }

    /// Returns extended price data that flags emergency fallback values (#1013).
    pub fn get_price_data_ex(env: Env, asset: Address, max_age: u64) -> Option<types::PriceDataEx> {
        emergency_fallback::get_price_data_ex(&env, asset, max_age)
    }

    /// Returns the most recent price submission from a specific oracle source for an asset.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    /// * `source` - Address of the oracle source.
    ///
    /// # Returns
    ///
    /// The [`PriceEntry`] submitted by `source` for `asset`.
    ///
    /// # Panics
    ///
    /// Panics if no submission exists for the (`asset`, `source`) pair (via `unwrap`).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::SourceNotFound`] — if `source` is not registered.
    pub fn get_source_price(env: Env, asset: Address, source: Address) -> PriceEntry {
        enter_reentrancy_guard(&env);
        let result = prices::get_source_price(&env, asset, source);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns all price submissions currently stored for an asset, one per source.
    ///
    /// Only sources that have at least one stored submission for `asset` are included.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    ///
    /// # Returns
    ///
    /// A [`Vec`] of [`PriceEntry`] values, one per contributing source.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn get_all_prices(env: Env, asset: Address) -> Vec<PriceEntry> {
        enter_reentrancy_guard(&env);
        let result = prices::get_all_prices(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    pub fn override_price(
        env: Env,
        asset: Address,
        price: i128,
        reason: String,
        expiry_ledger: u32,
    ) {
        prices::override_price(&env, asset, price, reason, expiry_ledger);
    }

    pub fn remove_price_override(env: Env, asset: Address) {
        prices::remove_price_override(&env, asset);
    }

    pub fn get_price_override(env: Env, asset: Address) -> Option<PriceOverrideEntry> {
        prices::get_price_override(&env, asset)
    }

    pub fn get_latest_ledger(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = env.ledger().sequence();
        exit_reentrancy_guard(&env);
        result
    }

    // --- History ---

    /// Returns the historical price snapshot recorded at a specific ledger.
    ///
    /// History is stored in temporary storage and expires after the configured TTL.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    /// * `ledger` - Ledger sequence number of the desired snapshot.
    ///
    /// # Returns
    ///
    /// The [`PriceHistoryEntry`] recorded at `ledger`.
    ///
    /// # Panics
    ///
    /// Panics if no history entry exists at the specified ledger (via `unwrap`).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn get_historical_price(env: Env, asset: Address, ledger: u32) -> PriceHistoryEntry {
        enter_reentrancy_guard(&env);
        let result = history::get_historical_price(&env, asset, ledger);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns whether a price history entry exists for an asset at a specific ledger.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    /// * `ledger` - Ledger sequence number to check.
    ///
    /// # Returns
    ///
    /// `true` if a snapshot exists at `ledger`; `false` otherwise (including when
    /// the asset is not registered).
    pub fn has_historical_price(env: Env, asset: Address, ledger: u32) -> bool {
        enter_reentrancy_guard(&env);
        let result = history::has_historical_price(&env, asset, ledger);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns all historical price snapshots for an asset within a ledger range.
    ///
    /// Only ledgers that actually contain a snapshot are included in the result.
    /// The inclusive range may cover at most 50 ledger numbers and must not exceed
    /// `max_history_length`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    /// * `start_ledger` - First ledger in the range (inclusive).
    /// * `end_ledger` - Last ledger in the range (inclusive).
    ///
    /// # Returns
    ///
    /// A [`Vec`] of [`PriceHistoryEntry`] values for every ledger in the range that
    /// has a stored snapshot.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::NoData`] — if `end_ledger - start_ledger` exceeds `max_history_length`.
    /// * [`ErrorCode::RecordsLimitExceeded`] — if the inclusive ledger range exceeds 50.
    pub fn get_historical_prices(
        env: Env,
        asset: Address,
        start_ledger: u32,
        end_ledger: u32,
    ) -> Vec<PriceHistoryEntry> {
        enter_reentrancy_guard(&env);
        let result = history::get_historical_prices(&env, asset, start_ledger, end_ledger);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns a cursor-paginated page of historical price entries for an asset (#229).
    ///
    /// `cursor` is the ledger sequence number to start from (inclusive); pass `0` for the
    /// first page. `limit` is capped at `history::MAX_PAGE_SIZE` (50).
    ///
    /// # Returns
    ///
    /// `(entries, next_cursor)` — `next_cursor` is the first unreturned ledger, inclusive;
    /// pass it unchanged to request the next page. It is `None` after the final page.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::InvalidPageSize`] — if `limit` is `0` or exceeds the maximum page size.
    pub fn get_historical_prices_paginated(
        env: Env,
        asset: Address,
        cursor: u32,
        limit: u32,
    ) -> (Vec<PriceHistoryEntry>, Option<u32>) {
        enter_reentrancy_guard(&env);
        let result = history::get_historical_prices_paginated(&env, asset, cursor, limit);
        exit_reentrancy_guard(&env);
        result
    }

    // --- History export ---

    /// Exports up to `limit` price-history entries for `asset`, starting at `from_ledger`.
    ///
    /// Returns an [`ExportedHistorySnapshot`] containing the entries, a lightweight
    /// `data_hash` for integrity verification, and a `next_cursor` for pagination.
    ///
    /// # Arguments
    ///
    /// * `asset`       — Registered asset address.
    /// * `from_ledger` — Inclusive start ledger (pass `0` to start from the beginning).
    /// * `limit`       — Maximum entries to return (1–200).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`]  — if `asset` is not registered.
    /// * [`ErrorCode::ExportLimitExceeded`] — if `limit` is `0` or `> 200`.
    pub fn export_history(
        env: Env,
        asset: Address,
        from_ledger: u32,
        limit: u32,
    ) -> ExportedHistorySnapshot {
        enter_reentrancy_guard(&env);
        let result = export_history::export_history(&env, asset, from_ledger, limit);
        exit_reentrancy_guard(&env);
        result
    }

    /// Verifies that `expected_data_hash` matches the XOR-fold hash of all history
    /// entries for `asset` stored within `[from_ledger, to_ledger]`.
    ///
    /// Returns `true` when the hash matches (snapshot is consistent with on-chain state),
    /// `false` otherwise.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::ExportNotFound`]     — if no entries exist in the given range.
    pub fn verify_export(
        env: Env,
        asset: Address,
        from_ledger: u32,
        to_ledger: u32,
        expected_data_hash: u64,
    ) -> bool {
        enter_reentrancy_guard(&env);
        let result =
            export_history::verify_export(&env, asset, from_ledger, to_ledger, expected_data_hash);
        exit_reentrancy_guard(&env);
        result
    }

    // --- Price freeze (#223) ---

    /// Freezes the current aggregate price for an asset during a market emergency.
    ///
    /// While frozen, `get_price` returns the frozen snapshot and price submissions for
    /// the asset are rejected until `unfreeze_price` is called.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    /// * [`ErrorCode::ReasonTooLong`] — if `reason` exceeds 256 characters.
    /// * [`ErrorCode::PriceFrozen`] — if the asset is already frozen.
    /// * [`ErrorCode::NoData`] — if the asset has no aggregate price yet.
    pub fn freeze_price(env: Env, asset: Address, reason: String) {
        freeze::freeze_price(&env, asset, reason);
    }

    /// Unfreezes a previously frozen asset, resuming normal price updates.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the admin.
    /// * [`ErrorCode::PriceNotFrozen`] — if the asset is not currently frozen.
    pub fn unfreeze_price(env: Env, asset: Address) {
        freeze::unfreeze_price(&env, asset);
    }

    /// Returns whether an asset's price is currently frozen.
    pub fn is_price_frozen(env: Env, asset: Address) -> bool {
        freeze::is_price_frozen(&env, asset)
    }

    // --- Notification preferences (#243) ---

    /// Registers an admin notification preference for a given event type.
    ///
    /// `event_type` is a caller-defined discriminant (e.g. matching an event-indexing
    /// scheme); `channel` identifies the notification kind (e.g. `"webhook"`, `"email"`)
    /// and `target` is the channel-specific destination. Dispatch is performed by an
    /// off-chain relayer service watching contract events — this only stores the
    /// preference.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the admin.
    /// * [`ErrorCode::NotificationConfigInvalid`] — if `channel` or `target` exceeds 256 chars.
    pub fn set_notification_preference(env: Env, event_type: u32, channel: String, target: String) {
        notifications::set_notification_preference(&env, event_type, channel, target);
    }

    /// Returns all notification preferences registered for a given event type.
    pub fn list_notification_preferences(env: Env, event_type: u32) -> Vec<NotificationPreference> {
        notifications::list_notification_preferences(&env, event_type)
    }

    /// Returns every event-type discriminant that currently has at least one
    /// notification preference registered.
    pub fn list_notification_event_types(env: Env) -> Vec<u32> {
        notifications::list_notification_event_types(&env)
    }

    /// Clears all notification preferences registered for a given event type.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the admin.
    pub fn clear_notification_preferences(env: Env, event_type: u32) {
        notifications::clear_notification_preferences(&env, event_type);
    }

    /// Enables or disables linear interpolation for `get_historical_price` queries.
    ///
    /// When enabled, querying a ledger with no exact snapshot will return a
    /// linearly-interpolated estimate between the nearest surrounding data points.
    /// The result has `is_interpolated = true` so consumers can distinguish it
    /// from a real submission.
    ///
    /// Requires admin authorization.
    pub fn set_interpolation_enabled(env: Env, enabled: bool) {
        admin::set_interpolation_enabled(&env, enabled);
    }

    /// Returns whether linear interpolation is enabled for historical queries.
    pub fn get_interpolation_enabled(env: Env) -> bool {
        admin::get_interpolation_enabled(&env)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #252 — Versioned Aggregate Price
    // ─────────────────────────────────────────────────────────────────────────

    /// Returns the current aggregated price together with its version counter (#252).
    ///
    /// The `version` is a monotonically-incrementing `u32` that starts at `0` after
    /// the first aggregation and increments by `1` each time the aggregate price
    /// changes. Consumers can poll `version` instead of comparing full `i128` values
    /// to detect price changes efficiently.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Asset address to query.
    ///
    /// # Returns
    ///
    /// [`VersionedAggregatePrice`] containing the full aggregate and the version.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    /// * [`ErrorCode::NoData`] — no aggregate price exists yet for the asset.
    pub fn get_aggregate_with_version(env: Env, asset: Address) -> VersionedAggregatePrice {
        enter_reentrancy_guard(&env);
        let result = prices::get_aggregate_with_version(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #247 — History Compaction
    // ─────────────────────────────────────────────────────────────────────────

    /// Sets the history compaction threshold in basis points (admin only) (#247).
    ///
    /// Adjacent history entries whose price difference is within
    /// `threshold_bps / 100 %` of each other are eligible for merging during
    /// `compact_history` or on the on-write path. A value of `0` disables
    /// compaction entirely (default).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    pub fn set_compaction_threshold_bps(env: Env, threshold_bps: u32) {
        enter_reentrancy_guard(&env);
        admin::set_compaction_threshold_bps(&env, threshold_bps);
        exit_reentrancy_guard(&env);
    }

    /// Returns the current history compaction threshold in basis points (0 = disabled).
    pub fn get_compaction_threshold_bps(env: Env) -> u32 {
        admin::get_compaction_threshold_bps(&env)
    }

    /// Runs on-demand history compaction for the given asset (admin only) (#247).
    ///
    /// Iterates the full history index and removes entries whose price deviates
    /// less than the configured compaction threshold from their preceding retained
    /// neighbour. The first and last entries are always retained to preserve range
    /// bounds. Returns [`CompactionMetadata`] with before/after entry counts.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    pub fn compact_history(env: Env, asset: Address) -> CompactionMetadata {
        enter_reentrancy_guard(&env);
        let admin = crate::storage::get_admin(&env);
        admin.require_auth();
        let result = history::compact_history(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the most recent compaction metadata for an asset, if any.
    pub fn get_compaction_metadata(env: Env, asset: Address) -> Option<CompactionMetadata> {
        history::get_compaction_metadata(&env, asset)
    }

    /// Explicitly prunes the oldest history entries for `asset` down to
    /// `target_entries`, separate from the automatic pruning that runs on
    /// aggregation. Lets an operator proactively free storage before hitting
    /// configured limits. Emits a
    /// [`HistoryPrunedEvent`](crate::events::HistoryPrunedEvent) per removed
    /// entry. Admin-only.
    ///
    /// # Returns
    ///
    /// Number of entries pruned.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    pub fn prune_history(env: Env, asset: Address, target_entries: u32) -> u32 {
        enter_reentrancy_guard(&env);
        let result = pruning::prune_history(&env, asset, target_entries);
        exit_reentrancy_guard(&env);
        result
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #251 — History Sharding
    // ─────────────────────────────────────────────────────────────────────────

    /// Migrates existing per-ledger history entries for `asset` into sharded
    /// weekly buckets (admin only) (#251).
    ///
    /// This is a non-destructive, idempotent operation: legacy reads continue
    /// to work after migration. Returns the number of entries migrated.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    pub fn migrate_history_to_shards(env: Env, asset: Address) -> u32 {
        enter_reentrancy_guard(&env);
        let admin = crate::storage::get_admin(&env);
        admin.require_auth();
        let result = history::migrate_history_to_shards(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns all history entries from the weekly shard bucket that contains `ledger`.
    ///
    /// Transparent to consumers — no knowledge of the sharding scheme is needed.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    pub fn get_bucket_entries(env: Env, asset: Address, ledger: u32) -> Vec<PriceHistoryEntry> {
        history::get_bucket_entries(&env, asset, ledger)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #253 — Storage Budget Calculator
    // ─────────────────────────────────────────────────────────────────────────

    /// Estimates current and projected storage costs for a single asset (#253).
    ///
    /// Returns a [`StorageBudget`] with entry counts, estimated TTL costs, and a
    /// monthly cost projection. All figures are advisory estimates based on
    /// approximate Soroban fee constants.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    pub fn get_storage_budget(env: Env, asset: Address) -> StorageBudget {
        enter_reentrancy_guard(&env);
        let result = history::get_storage_budget(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Aggregates storage budgets across all registered assets (#253).
    ///
    /// Returns a [`TotalStorageBudget`] summing entry counts and cost projections
    /// for every registered asset. Potentially expensive for large asset sets.
    pub fn get_total_storage_budget(env: Env) -> TotalStorageBudget {
        enter_reentrancy_guard(&env);
        let result = history::get_total_storage_budget(&env);
        exit_reentrancy_guard(&env);
        result
    }

    // --- SEP-40 Oracle Interface ---

    /// Returns the decimal precision used by this oracle (SEP-40 `decimals`).
    ///
    /// Identical to [`get_decimals`](Self::get_decimals).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Number of decimals. Defaults to `18`.
    pub fn decimals(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_decimals(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the base asset for all prices quoted by this oracle (SEP-40 `base`).
    ///
    /// Always returns `Asset::Other("USD")`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// [`Asset::Other`] with the symbol `"USD"`.
    pub fn base(env: Env) -> Asset {
        enter_reentrancy_guard(&env);
        let result = Asset::Other(Symbol::new(&env, "USD"));
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the list of all registered assets as SEP-40 [`Asset`] values (SEP-40 `assets`).
    /// The complete-list endpoint is capped at 100 assets; use
    /// [`assets_paginated`](Self::assets_paginated) for larger registries.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// A [`Vec`] of [`Asset::Stellar`] wrapping each registered asset address.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::RecordsLimitExceeded`] — if more than 100 assets are registered;
    ///   use [`assets_paginated`](Self::assets_paginated) instead.
    pub fn assets(env: Env) -> Vec<Asset> {
        enter_reentrancy_guard(&env);
        let registered = read_registered_assets(&env);
        if registered.len() > assets::MAX_ASSET_QUERY_SIZE {
            panic_with_error!(&env, ErrorCode::RecordsLimitExceeded);
        }
        let mut result: Vec<Asset> = Vec::new(&env);
        for i in 0..registered.len() {
            result.push_back(Asset::Stellar(registered.get_unchecked(i)));
        }
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns one page of registered assets in registration order.
    ///
    /// `cursor` is the last asset returned by the previous page; pass `None`
    /// to start. A removed cursor is rejected so clients can restart rather
    /// than silently skipping entries. `limit` must be in `1..=50`.
    ///
    /// Returns `(assets, next_cursor)`. Continue with the returned cursor
    /// until it is `None`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::InvalidPageSize`] — `limit` is `0` or exceeds 50.
    /// * [`ErrorCode::InvalidPageCursor`] — the cursor asset is no longer registered.
    pub fn assets_paginated(
        env: Env,
        cursor: Option<Address>,
        limit: u32,
    ) -> (Vec<Asset>, Option<Address>) {
        enter_reentrancy_guard(&env);
        let (registered, next_cursor) =
            assets::get_registered_assets_paginated(&env, cursor, limit);
        let mut result: Vec<Asset> = Vec::new(&env);
        for i in 0..registered.len() {
            result.push_back(Asset::Stellar(registered.get_unchecked(i)));
        }
        exit_reentrancy_guard(&env);
        (result, next_cursor)
    }

    /// Returns the price resolution window in seconds (SEP-40 `resolution`).
    ///
    /// Identical to [`get_resolution`](Self::get_resolution).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Resolution in seconds, or `0` if not configured.
    pub fn resolution(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = admin::get_resolution(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the latest available price for an asset (SEP-40 `lastprice`).
    ///
    /// Returns `None` for non-Stellar asset variants, unregistered assets, or when
    /// the current aggregate is older than the configured resolution window.
    ///
    /// # Staleness (#821)
    ///
    /// `lastprice` never serves stale data: once the newest aggregate is older than
    /// the effective staleness window it returns `None` instead of the last known
    /// price. The window is the per-asset resolution override set with
    /// [`set_asset_resolution`](Self::set_asset_resolution) when non-zero, otherwise
    /// the contract-wide [`resolution`](Self::resolution). A window of `0` disables
    /// the check. The effective window is readable via
    /// [`get_asset_resolution`](Self::get_asset_resolution).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - The asset to price. Non-`Stellar` variants always return `None`.
    ///
    /// # Returns
    ///
    /// `Some(`[`PriceData`]`)` with the latest aggregate price, or `None`.
    pub fn lastprice(env: Env, asset: Asset) -> Option<PriceData> {
        enter_reentrancy_guard(&env);
        let result = prices::lastprice(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Latest price for `asset`, together with source count and confidence score (#1005).
    ///
    /// Returns the aggregated price alongside the number of contributing oracle sources
    /// and their coefficient-of-variation in basis points, so consumers can decide how
    /// much to trust the price. Applies the same staleness guard as
    /// [`lastprice`](Self::lastprice): returns `None` when the aggregate is stale.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - The asset to price. Non-`Stellar` variants always return `None`.
    ///
    /// # Returns
    ///
    /// `Some(`[`PriceDataWithConfidence`]`)` with price, timestamp, source count, and
    /// confidence in basis points, or `None` when no fresh aggregate exists.
    pub fn lastprice_ex(env: Env, asset: Asset) -> Option<PriceDataWithConfidence> {
        enter_reentrancy_guard(&env);
        let result = prices::lastprice_ex(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Latest price for `asset`, failing with a typed error when it is stale (#1004).
    ///
    /// Unlike [`lastprice`](Self::lastprice), which returns `None` for a stale
    /// aggregate, this endpoint panics with [`ErrorCode::StalePrice`] so callers
    /// can distinguish staleness from a missing price.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - The asset to price.
    /// * `max_age` - Maximum accepted age of the stored aggregate, in seconds.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotFound`] — non-`Stellar` asset, unregistered asset,
    ///   or no positive aggregate stored.
    /// * [`ErrorCode::StalePrice`] — the stored aggregate is older than `max_age`.
    pub fn lastprice_checked(env: Env, asset: Asset, max_age: u64) -> PriceData {
        enter_reentrancy_guard(&env);
        let result = prices::lastprice_checked(&env, asset, max_age);
        exit_reentrancy_guard(&env);
        result
    }

    /// Batched variant of [`lastprice`](Self::lastprice) for lending protocols.
    ///
    /// Returns one entry per input asset, in the same order; assets without a
    /// fresh price yield `None`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::InvalidConfiguration`] — if `assets.len()` exceeds
    ///   [`prices::MAX_LASTPRICES_BATCH`] (50).
    pub fn lastprices(env: Env, assets: Vec<Asset>) -> Vec<Option<PriceData>> {
        enter_reentrancy_guard(&env);
        let result = prices::lastprices(&env, assets);
        exit_reentrancy_guard(&env);
        result
    }

    /// Consumer-authorized variant of [`lastprice`](Self::lastprice).
    ///
    /// `consumer` must authorize this call and must be permitted under the current
    /// [`ConsumerAccessMode`].
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` is not allowed.
    pub fn lastprice_authorized(env: Env, consumer: Address, asset: Asset) -> Option<PriceData> {
        consumer.require_auth();
        consumer_auth::check_consumer_authorized(&env, &consumer);
        enter_reentrancy_guard(&env);
        let result = prices::lastprice(&env, asset);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the TWAP for an asset over a window of ledgers.
    ///
    /// Supports arithmetic and geometric TWAP computation.
    pub fn get_twap(
        env: Env,
        asset: Address,
        window_ledgers: u32,
        method: TwapMethod,
    ) -> Option<PriceData> {
        prices::get_twap(&env, Asset::Stellar(asset), window_ledgers, method)
    }

    /// TWAP together with its observation cardinality.
    ///
    /// # Errors
    /// * [`ErrorCode::TwapInsufficientObservations`] — fewer observations than the floor.
    pub fn get_twap_ex(
        env: Env,
        asset: Address,
        window_ledgers: u32,
        method: TwapMethod,
    ) -> Option<TwapResult> {
        prices::get_twap_ex(&env, Asset::Stellar(asset), window_ledgers, method)
    }

    /// Sets the minimum distinct observations a TWAP window needs (1..=64). Admin only.
    pub fn set_twap_min_cardinality(env: Env, min_cardinality: u32) {
        prices::set_twap_min_cardinality(&env, min_cardinality);
    }

    /// Returns the TWAP observation-cardinality floor (default 1).
    pub fn get_twap_min_cardinality(env: Env) -> u32 {
        prices::get_twap_min_cardinality(&env)
    }

    pub fn claim_rewards(env: Env, claimer: Address) -> i128 {
        challenger::claim_rewards(&env, claimer)
    }

    pub fn get_address_roles(env: Env, holder: Address) -> Vec<u32> {
        rbac::get_address_roles(&env, &holder)
    }

    /// Returns the price for an asset at or before the given Unix timestamp (SEP-40 `price`).
    ///
    /// First checks whether the current aggregate matches `timestamp` exactly; then
    /// searches backwards through the recent history (up to the last ~1000 ledgers).
    /// Returns `None` for non-Stellar assets, unregistered assets, or when no matching
    /// record is found.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - The asset to price. Non-`Stellar` variants always return `None`.
    /// * `timestamp` - Target Unix timestamp (seconds). The most recent entry whose
    ///   `timestamp ≤ this value` is returned.
    ///
    /// # Returns
    ///
    /// `Some(`[`PriceData`]`)` if a matching record is found; `None` otherwise.
    pub fn price(env: Env, asset: Asset, timestamp: u64) -> Option<PriceData> {
        enter_reentrancy_guard(&env);
        let result = prices::price(&env, asset, timestamp);
        exit_reentrancy_guard(&env);
        result
    }

    /// Consumer-authorized variant of [`price`](Self::price).
    ///
    /// `consumer` must authorize this call and must be permitted under the current
    /// [`ConsumerAccessMode`].
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` is not allowed.
    pub fn price_authorized(
        env: Env,
        consumer: Address,
        asset: Asset,
        timestamp: u64,
    ) -> Option<PriceData> {
        consumer.require_auth();
        consumer_auth::check_consumer_authorized(&env, &consumer);
        enter_reentrancy_guard(&env);
        let result = prices::price(&env, asset, timestamp);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns the most recent `records` price entries for an asset (SEP-40 `prices`).
    ///
    /// Walks backwards through recent history looking for up to `records` entries. If
    /// history is empty but an aggregate exists, falls back to returning a single entry
    /// derived from the current aggregate.
    ///
    /// Returns `None` for non-Stellar assets or unregistered assets. Returns
    /// `Some(empty Vec)` when `records` is `0`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - The asset to query. Non-`Stellar` variants always return `None`.
    /// * `records` - Maximum number of price records to return (at most 50).
    ///
    /// # Returns
    ///
    /// `Some(`[`Vec<PriceData>`]`)` containing up to `records` entries in reverse
    /// chronological order, or `None`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::RecordsLimitExceeded`] — if `records` exceeds either the configured
    ///   history length or the 50-record response limit.
    pub fn prices(env: Env, asset: Asset, records: u32) -> Option<Vec<PriceData>> {
        enter_reentrancy_guard(&env);
        let result = prices::prices(&env, asset, records);
        exit_reentrancy_guard(&env);
        result
    }

    /// Consumer-authorized variant of [`prices`](Self::prices).
    ///
    /// `consumer` must authorize this call and must be permitted under the current
    /// [`ConsumerAccessMode`].
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if `consumer` is not allowed.
    pub fn prices_authorized(
        env: Env,
        consumer: Address,
        asset: Asset,
        records: u32,
    ) -> Option<Vec<PriceData>> {
        consumer.require_auth();
        consumer_auth::check_consumer_authorized(&env, &consumer);
        enter_reentrancy_guard(&env);
        let result = prices::prices(&env, asset, records);
        exit_reentrancy_guard(&env);
        result
    }

    // --- Pause ---

    /// Pauses the contract, preventing new price submissions.
    ///
    /// While paused, any call to [`submit_price`](Self::submit_price) will fail with
    /// [`ErrorCode::ContractPaused`]. Read operations are unaffected.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn pause(env: Env) {
        reentrancy::enter(&env);
        pause::pause(&env);
        reentrancy::exit(&env);
    }

    /// Resumes the contract after it has been paused, re-enabling price submissions.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn unpause(env: Env) {
        reentrancy::enter(&env);
        pause::unpause(&env);
        reentrancy::exit(&env);
    }

    /// Returns whether the contract is currently paused.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// `true` if paused; `false` otherwise.
    pub fn is_paused(env: Env) -> bool {
        enter_reentrancy_guard(&env);
        let result = pause::is_paused(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Returns a snapshot of the oracle's current health status.
    ///
    /// Aggregates information about registered sources, active sources, registered
    /// assets, assets with live prices, pause state, last aggregation ledger, stale
    /// price count, and suspended source count into a single [`HealthReport`].
    ///
    /// This is a read-only endpoint — no authentication required.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// A [`HealthReport`] reflecting current oracle state.
    pub fn health_check(env: Env) -> HealthReport {
        health::health_check(&env)
    }

    // --- Contract Metadata (#293) ---

    /// Returns whether the contract supports the given 4-byte interface identifier.
    ///
    /// Uses ERC-165-style interface discovery. Supported interface IDs are declared
    /// in [`ContractMetadata`](crate::types::ContractMetadata).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `interface_id` - 4-byte interface identifier to query.
    ///
    /// # Returns
    ///
    /// `true` if the interface is supported; `false` otherwise.
    pub fn supports_interface(env: Env, interface_id: soroban_sdk::BytesN<4>) -> bool {
        metadata::supports_interface(&env, &interface_id)
    }

    /// Returns human-readable contract metadata including name, version, description,
    /// admin address, decimals, and the list of supported 4-byte interface identifiers.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// A [`ContractMetadata`] struct describing this oracle contract.
    pub fn get_contract_metadata(env: Env) -> ContractMetadata {
        metadata::get_contract_metadata(&env)
    }

    // --- Storage Migration (#112) ---

    /// Starts or resumes a storage migration to [`CURRENT_VERSION`].
    ///
    /// Admin must authorize. Each call processes up to `batch_size` items
    /// (use `0` for the default of 50). Call repeatedly until
    /// [`get_migration_state`] returns `None`, which signals completion.
    ///
    /// Emits [`MigrationStartedEvent`] on the first call, [`MigrationResumedEvent`]
    /// on subsequent calls, and [`MigrationCompletedEvent`] when finished.
    pub fn migrate_storage(env: Env, batch_size: u32) {
        migration::migrate_storage(&env, batch_size);
    }

    /// Returns the current on-chain storage schema version.
    ///
    /// Returns `1` for contracts deployed before Issue #112.
    pub fn get_storage_version(env: Env) -> u32 {
        migration::get_storage_version(&env)
    }

    /// Returns the active [`MigrationState`], or `None` when no migration is running.
    pub fn get_migration_state(env: Env) -> Option<MigrationState> {
        migration::get_migration_state(&env)
    }

    /// Proposes a governance operation that will be executable after the timelock delay.
    ///
    /// The admin must authorize this call. The operation is assigned a unique ID and
    /// stored as a [`PendingOperation`](crate::types::PendingOperation). It cannot be
    /// executed until at least `timelock_duration` ledgers have elapsed.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_type` - Numeric discriminant identifying the operation type:
    ///   - `0` → Upgrade
    ///   - `1` → SetAdmin
    ///   - `2` → SetMinSources
    ///   - `3` → SetMaxHistory
    ///   - `4` → SetResolution
    ///   - `5` → SetDecimals
    ///   - `6` → SetDescription
    ///   - `7` → SetTimestampThreshold
    /// * `data` - Encoded payload whose interpretation depends on `op_type`.
    ///
    /// # Returns
    ///
    /// The unique `u32` ID assigned to the new pending operation.
    ///
    /// # Panics
    ///
    /// Panics with `"Invalid operation type"` if `op_type` is not in the range `[0, 7]`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn propose_operation(env: Env, op_type: u32, data: soroban_sdk::Bytes) -> u32 {
        reentrancy::enter(&env);
        let op_enum = match op_type {
            0 => types::OperationType::Upgrade,
            1 => types::OperationType::SetAdmin,
            2 => types::OperationType::SetMinSources,
            3 => types::OperationType::SetMaxHistory,
            4 => types::OperationType::SetResolution,
            5 => types::OperationType::SetDecimals,
            6 => types::OperationType::SetDescription,
            7 => types::OperationType::SetTimestampThreshold,
            _ => panic_with_error!(&env, ErrorCode::InvalidOperationType),
        };
        let result = timelock::propose_operation(&env, op_enum, &data);
        reentrancy::exit(&env);
        result
    }

    /// Executes a previously proposed operation after its timelock delay has elapsed.
    ///
    /// The admin must authorize this call. The pending operation is removed from storage
    /// upon execution regardless of whether the underlying action succeeds.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_id` - ID of the pending operation to execute.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::OperationNotFound`] — if no pending operation with `op_id` exists.
    /// * [`ErrorCode::TimelockNotReady`] — if the required number of ledgers has not
    ///   elapsed since the operation was proposed.
    pub fn execute_operation(env: Env, op_id: u32) {
        reentrancy::enter(&env);
        timelock::execute_operation(&env, op_id);
        reentrancy::exit(&env);
    }

    /// Cancels a pending timelock operation, removing it without executing it.
    ///
    /// The admin must authorize this call.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_id` - ID of the pending operation to cancel.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::OperationNotFound`] — if no pending operation with `op_id` exists.
    pub fn cancel_operation(env: Env, op_id: u32) {
        reentrancy::enter(&env);
        timelock::cancel_operation(&env, op_id);
        reentrancy::exit(&env);
    }

    /// Returns the current timelock delay in ledgers.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Number of ledgers that must pass between proposing and executing an operation.
    /// Defaults to `10`.
    pub fn get_timelock_duration(env: Env) -> u32 {
        enter_reentrancy_guard(&env);
        let result = timelock::get_timelock_duration(&env);
        exit_reentrancy_guard(&env);
        result
    }

    /// Sets the timelock delay — the number of ledgers that must elapse between
    /// proposing and executing a governance operation.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `duration` - New timelock delay in ledgers.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_timelock_duration(env: Env, duration: u32) {
        reentrancy::enter(&env);
        timelock::set_timelock_duration(&env, duration);
        reentrancy::exit(&env);
    }

    // --- Timelock priority queues ---

    /// Proposes a timelock operation with an explicit priority tier.
    ///
    /// * `priority` — `0` = Urgent (fast), `1` = Normal (default), `2` = LongTerm (slow)
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`]      — caller is not the admin.
    /// * [`ErrorCode::InvalidOperationType`] — `op_type` is not in `0..=7`.
    /// * [`ErrorCode::InvalidPriority`]    — `priority` is not in `0..=2`.
    pub fn propose_operation_with_priority(
        env: Env,
        op_type: u32,
        data: soroban_sdk::Bytes,
        priority: u32,
    ) -> u32 {
        reentrancy::enter(&env);
        let op_enum = match op_type {
            0 => types::OperationType::Upgrade,
            1 => types::OperationType::SetAdmin,
            2 => types::OperationType::SetMinSources,
            3 => types::OperationType::SetMaxHistory,
            4 => types::OperationType::SetResolution,
            5 => types::OperationType::SetDecimals,
            6 => types::OperationType::SetDescription,
            7 => types::OperationType::SetTimestampThreshold,
            _ => panic_with_error!(&env, ErrorCode::InvalidOperationType),
        };
        let priority_enum = match priority {
            0 => types::OperationPriority::Urgent,
            1 => types::OperationPriority::Normal,
            2 => types::OperationPriority::LongTerm,
            _ => panic_with_error!(&env, ErrorCode::InvalidPriority),
        };
        let result = timelock::propose_operation_with_priority(&env, op_enum, &data, priority_enum);
        reentrancy::exit(&env);
        result
    }

    /// Returns the required delay (in ledgers) for a given priority tier.
    ///
    /// * `priority` — `0` = Urgent, `1` = Normal, `2` = LongTerm.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::InvalidPriority`] — `priority` is not in `0..=2`.
    pub fn get_priority_delay(env: Env, priority: u32) -> u32 {
        let priority_enum = match priority {
            0 => types::OperationPriority::Urgent,
            1 => types::OperationPriority::Normal,
            2 => types::OperationPriority::LongTerm,
            _ => panic_with_error!(&env, ErrorCode::InvalidPriority),
        };
        timelock::get_priority_delay(&env, &priority_enum)
    }

    /// Sets the required delay (in ledgers) for a given priority tier.  Admin-only.
    ///
    /// * `priority` — `0` = Urgent, `1` = Normal, `2` = LongTerm.
    /// * `delay`    — New delay in ledgers.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`]   — caller is not the admin.
    /// * [`ErrorCode::InvalidPriority`] — `priority` is not in `0..=2`.
    pub fn set_priority_delay(env: Env, priority: u32, delay: u32) {
        reentrancy::enter(&env);
        let priority_enum = match priority {
            0 => types::OperationPriority::Urgent,
            1 => types::OperationPriority::Normal,
            2 => types::OperationPriority::LongTerm,
            _ => panic_with_error!(&env, ErrorCode::InvalidPriority),
        };
        timelock::set_priority_delay(&env, priority_enum, delay);
        reentrancy::exit(&env);
    }

    // --- Relayer ---

    /// Approves a new relayer that can submit prices on behalf of oracle sources.
    ///
    /// Relayers are off-chain agents (inspired by IBC Hermes / Egypt) that bundle
    /// source-signed authorization entries and submit them to the contract. Only the
    /// admin may grant relayer approval.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address to be approved as a relayer.
    /// * `name` - Human-readable display name for the relayer.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::RelayerAlreadyExists`] — if `relayer` is already approved.
    pub fn add_relayer(env: Env, relayer: Address, name: String) {
        relayer::add_relayer(&env, relayer, name);
    }

    /// Revokes a relayer's approval, preventing future relayed submissions.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address of the relayer to revoke.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::RelayerNotAuthorized`] — if `relayer` is not currently approved.
    pub fn remove_relayer(env: Env, relayer: Address) {
        relayer::remove_relayer(&env, relayer);
    }

    /// Returns whether the given address is an approved relayer.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address to query.
    ///
    /// # Returns
    ///
    /// `true` if `relayer` is approved; `false` otherwise.
    pub fn is_relayer(env: Env, relayer: Address) -> bool {
        relayer::is_relayer(&env, relayer)
    }

    /// Returns the [`RelayerInfo`] metadata for a given relayer, or `None` if not approved.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address of the relayer to query.
    ///
    /// # Returns
    ///
    /// `Some(`[`RelayerInfo`]`)` with approval metadata, or `None` if not approved.
    pub fn get_relayer_info(env: Env, relayer: Address) -> Option<RelayerInfo> {
        relayer::get_relayer_info(&env, relayer)
    }

    /// Stores a source-authorized relayer delegation that permits `relayer` to submit
    /// on `source`'s behalf without requiring admin relayer approval.
    ///
    /// The delegation is authenticated by the source's registered Ed25519 signing key,
    /// and it expires once `expiration_ledger` has passed. A higher `nonce` replaces
    /// any earlier delegation for the same `(source, relayer)` pair.
    pub fn delegate_relayer(
        env: Env,
        source: Address,
        relayer: Address,
        nonce: u64,
        expiration_ledger: u32,
        signature: BytesN<64>,
    ) {
        relayer::delegate_relayer(&env, source, relayer, nonce, expiration_ledger, signature);
    }

    /// Returns the currently active source delegation for `(source, relayer)`, if any.
    pub fn get_relayer_delegation(
        env: Env,
        source: Address,
        relayer: Address,
    ) -> Option<SourceRelayerDelegation> {
        relayer::get_relayer_delegation(&env, source, relayer)
    }

    /// Challenges a relayed price as unauthorized when the source never granted a
    /// valid delegation to the relayer, or the delegation has expired.
    ///
    /// On a valid challenge, the relayer's bond is slashed and the challenger is
    /// credited with half of the slashed amount.
    pub fn challenge_relayed_submission(
        env: Env,
        challenger: Address,
        relayer: Address,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        proof_data: Bytes,
    ) {
        relayer::challenge_relayed_submission(
            &env, challenger, relayer, source, asset, price, timestamp, proof_data,
        );
    }

    /// Submits a price for an asset on behalf of an oracle source via an approved relayer.
    ///
    /// Both `relayer` and `source` must authorize this invocation. The source creates a
    /// Soroban [`AuthorizationEntry`] off-chain (pre-signing this exact call with the
    /// specific arguments), and the relayer bundles it into the transaction alongside its
    /// own signature.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Approved relayer submitting the transaction.
    /// * `source` - Registered oracle source whose price data is being relayed.
    /// * `asset` - Contract address of the asset being priced.
    /// * `price` - Raw price value scaled by `10^decimals`. Must be > 0.
    /// * `timestamp` - Unix timestamp (seconds) of the price observation.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::ContractPaused`] — contract is paused.
    /// * [`ErrorCode::RelayerNotAuthorized`] — `relayer` is not admin-approved.
    /// * [`ErrorCode::SourceNotFound`] — `source` is not a registered oracle source.
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::InvalidPrice`] — `price` is ≤ 0.
    /// * [`ErrorCode::PriceBelowMinimum`] — `price` is below asset's minimum.
    /// * [`ErrorCode::InvalidTimestamp`] — `timestamp` is too far in the future.
    pub fn submit_price_relayed(
        env: Env,
        relayer: Address,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
    ) {
        relayer::submit_price_relayed(&env, relayer, source, asset, price, timestamp);
    }

    /// Sets the fee (in stroops) accrued to a relayer per successful relayed submission.
    ///
    /// Setting `fee` to `0` disables fee accrual. The admin must authorize this call.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `fee` - New fee per submission in stroops.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_relayer_fee_per_submission(env: Env, fee: i128) {
        relayer::set_relayer_fee_per_submission(&env, fee);
    }

    /// Returns the current fee per relayed submission in stroops. Defaults to `0`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Fee in stroops. `0` means no fee is currently configured.
    pub fn get_relayer_fee_per_submission(env: Env) -> i128 {
        relayer::get_relayer_fee_per_submission(&env)
    }

    /// Returns the total accumulated fee balance (in stroops) owed to `relayer`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address of the relayer to query.
    ///
    /// # Returns
    ///
    /// Accumulated fee in stroops. `0` if the relayer has never submitted or no fee is set.
    pub fn get_relayer_fee_balance(env: Env, relayer: Address) -> i128 {
        relayer::get_relayer_fee_balance(&env, relayer)
    }

    /// Returns the total number of successful relayed submissions by `relayer`.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Address of the relayer to query.
    ///
    /// # Returns
    ///
    /// Submission count. `0` if no relayed submissions have been made.
    pub fn get_relayer_submission_count(env: Env, relayer: Address) -> u64 {
        relayer::get_relayer_submission_count(&env, relayer)
    }

    /// Submits prices for multiple (source, asset) legs on behalf of one or more oracle
    /// sources in a single, atomic transaction (#264).
    ///
    /// `relayer` authorizes the batch once; each leg's `source` must additionally
    /// authorize its own leg (per-source auth). Legs must be ordered by non-increasing
    /// `priority_fee` — the on-chain enforcement of the relayer priority fee market
    /// (#266): relayers process higher-fee submissions first, and because each
    /// source's authorization entry covers the exact fee it signed, a relayer cannot
    /// alter it after the fact without invalidating that source's signature. Because a
    /// Soroban invocation is atomic, any leg that fails validation rolls back the
    /// entire batch.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `relayer` - Approved relayer submitting the batch.
    /// * `submissions` - Non-empty batch of [`RelayedSubmission`] legs (at most
    ///   [`relayer::MAX_BATCH_SIZE`]), sorted by non-increasing `priority_fee`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::ContractPaused`] — contract is paused.
    /// * [`ErrorCode::RelayerNotAuthorized`] — `relayer` is not admin-approved.
    /// * [`ErrorCode::BatchEmpty`] — `submissions` is empty.
    /// * [`ErrorCode::BatchTooLarge`] — `submissions` exceeds the maximum batch size.
    /// * [`ErrorCode::BatchNotFeePrioritized`] — legs are not fee-ordered.
    /// * Any error `submit_price_relayed` raises for an individual leg.
    pub fn submit_prices_relayed(env: Env, relayer: Address, submissions: Vec<RelayedSubmission>) {
        crate::input_validation::validate_list_len(
            &env,
            "submit_prices_relayed",
            "submissions",
            submissions.len(),
        );
        relayer::submit_prices_relayed(&env, relayer, submissions);
    }

    // --- Relayer performance bonds (#265) ---

    /// Sets the required relayer performance bond amount (in stroops). Admin-only.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    pub fn set_relayer_bond_amount(env: Env, amount: i128) {
        relayer_bonds::set_relayer_bond_amount(&env, amount);
    }

    /// Returns the currently configured required relayer bond amount. Defaults to `0`.
    pub fn get_relayer_bond_amount(env: Env) -> i128 {
        relayer_bonds::get_relayer_bond_amount(&env)
    }

    /// Deposits (tops up to) the required performance bond for `relayer`.
    ///
    /// The relayer must authorize this call. A no-op if no bond is required or the
    /// relayer is already fully bonded.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::RelayerNotAuthorized`] — `relayer` is not admin-approved.
    /// * [`ErrorCode::StakeTokenNotConfigured`] — no staking token has been configured.
    pub fn deposit_relayer_bond(env: Env, relayer: Address) {
        relayer_bonds::deposit_relayer_bond(&env, relayer);
    }

    /// Returns the currently deposited bond balance (in stroops) for `relayer`.
    pub fn get_relayer_bond_balance(env: Env, relayer: Address) -> i128 {
        relayer_bonds::get_relayer_bond_balance(&env, relayer)
    }

    /// Withdraws the entire deposited performance bond back to `relayer`.
    ///
    /// The relayer must authorize this call. A no-op if nothing is deposited.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::RelayerBondLocked`] — failure reports are outstanding.
    pub fn withdraw_relayer_bond(env: Env, relayer: Address) {
        relayer_bonds::withdraw_relayer_bond(&env, relayer);
    }

    /// Records a failure incident against `relayer` (unauthorized price, invalid
    /// submission, or other operator-attested misbehavior), making it eligible for
    /// slashing once the configured failure threshold is reached. Admin-only.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::RelayerNotAuthorized`] — `relayer` is not admin-approved.
    pub fn record_relayer_failure(env: Env, relayer: Address, reason: RelayerFailureReason) {
        relayer_bonds::record_relayer_failure(&env, relayer, reason);
    }

    /// Returns the number of reported failure incidents for `relayer`.
    pub fn get_relayer_failure_count(env: Env, relayer: Address) -> u32 {
        relayer_bonds::get_relayer_failure_count(&env, relayer)
    }

    /// Slashes a configured percentage of `relayer`'s deposited bond into the shared
    /// treasury. Admin-only.
    ///
    /// Unless `force` is `true`, the relayer's reported failure count must be at or
    /// above the configured failure threshold.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the current admin.
    /// * [`ErrorCode::RelayerFailureThresholdMiss`] — not forced, and below the
    ///   slash-eligibility threshold.
    pub fn slash_relayer(env: Env, relayer: Address, force: bool) {
        relayer_bonds::slash_relayer(&env, relayer, force);
    }

    /// Sets the slash percentage (0-100) applied to a relayer's bond. Admin-only.
    pub fn set_relayer_slash_percent(env: Env, percent: u32) {
        relayer_bonds::set_relayer_slash_percent(&env, percent);
    }

    /// Returns the current relayer slash percentage.
    pub fn get_relayer_slash_percent(env: Env) -> u32 {
        relayer_bonds::get_relayer_slash_percent(&env)
    }

    /// Sets the failure-count threshold at/above which a relayer becomes
    /// slash-eligible. Admin-only.
    pub fn set_relayer_failure_threshold(env: Env, threshold: u32) {
        relayer_bonds::set_relayer_failure_threshold(&env, threshold);
    }

    /// Returns the current relayer failure threshold.
    pub fn get_relayer_failure_threshold(env: Env) -> u32 {
        relayer_bonds::get_relayer_failure_threshold(&env)
    }

    /// Sets the reward rate (in stroops) credited per accuracy-weighted relayed
    /// submission. Admin-only. `0` disables reward accrual.
    pub fn set_relayer_reward_rate(env: Env, rate: i128) {
        relayer_bonds::set_relayer_reward_rate(&env, rate);
    }

    /// Returns the current relayer reward rate in stroops.
    pub fn get_relayer_reward_rate(env: Env) -> i128 {
        relayer_bonds::get_relayer_reward_rate(&env)
    }

    /// Returns the total accumulated reward balance (in stroops) owed to `relayer`.
    pub fn get_relayer_reward_balance(env: Env, relayer: Address) -> i128 {
        relayer_bonds::get_relayer_reward_balance(&env, relayer)
    }

    // --- Relayer dashboard (#267) ---

    /// Returns an aggregated operational [`RelayerDashboard`] for `relayer`: submission
    /// volume, success rate, average latency, fee/reward earnings, bond, per-asset
    /// breakdown, and a comparative percentile rank against every approved relayer.
    pub fn get_relayer_dashboard(env: Env, relayer: Address) -> RelayerDashboard {
        relayer_dashboard::get_relayer_dashboard(&env, relayer)
    }

    // --- Cross-Reference Oracle ---

    /// Registers an external oracle contract for cross-reference price verification.
    ///
    /// The `asset_mapping` maps each of our asset `Address` values to the corresponding
    /// asset `Address` used by the external oracle. On each
    /// [`get_cross_reference`](Self::get_cross_reference) call the contract invokes
    /// `lastprice(asset: Address) -> i128` on the registered oracle and compares the result.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `contract_id` - Contract address of the external reference oracle.
    /// * `asset_mapping` - Map from our asset addresses to the reference oracle's addresses.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn add_reference_oracle(
        env: Env,
        contract_id: Address,
        asset_mapping: Map<Address, Address>,
    ) {
        cross_reference::add_reference_oracle(&env, contract_id, asset_mapping);
    }

    /// Removes a previously registered reference oracle.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `contract_id` - Contract address of the reference oracle to remove.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn remove_reference_oracle(env: Env, contract_id: Address) {
        cross_reference::remove_reference_oracle(&env, contract_id);
    }

    /// Returns all registered reference oracle contract addresses.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// A [`Vec`] of `Address` values for all registered reference oracles.
    pub fn get_reference_oracles(env: Env) -> Vec<Address> {
        cross_reference::get_reference_oracles(&env)
    }

    /// Compares our current aggregated price for `asset` against the first registered
    /// reference oracle that has a mapping for this asset.
    ///
    /// If the deviation exceeds the configured threshold a
    /// [`CrossRefDeviationEvent`](crate::events::CrossRefDeviationEvent) is emitted.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to check.
    ///
    /// # Returns
    ///
    /// `Some(`[`CrossReferenceResult`]`)` with both prices and the deviation in basis
    /// points, or `None` if no local aggregate exists or no reference oracle has a
    /// mapping for this asset.
    pub fn get_cross_reference(env: Env, asset: Address) -> Option<CrossReferenceResult> {
        cross_reference::get_cross_reference(&env, asset)
    }

    /// Sets the deviation threshold (in basis points) that triggers a
    /// [`CrossRefDeviationEvent`](crate::events::CrossRefDeviationEvent).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `threshold_bps` - New threshold in basis points (100 bps = 1 %; max `100_000`).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `threshold_bps > 100_000`.
    pub fn set_cross_ref_deviation_bps(env: Env, threshold_bps: u32) {
        cross_reference::set_cross_ref_deviation_bps(&env, threshold_bps);
    }

    /// Returns the current cross-reference deviation threshold in basis points.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Threshold in basis points. Defaults to `500` (5 %).
    pub fn get_cross_ref_deviation_bps(env: Env) -> u32 {
        cross_reference::get_cross_ref_deviation_bps(&env)
    }

    // -------------------------------------------------------------------------
    // #227: Per-asset decimal precision configuration
    // -------------------------------------------------------------------------

    /// Sets the decimal precision for a specific asset.
    ///
    /// Allows overriding the contract-wide decimals for individual assets.
    /// For example: BTC=8, USDC=6, governance tokens=18.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset to configure.
    /// * `decimals` - Decimal precision for this asset (0-18).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if the asset is not registered.
    /// * [`ErrorCode::InvalidConfiguration`] — if `decimals > 18`.
    pub fn set_asset_decimals(env: Env, asset: Address, decimals: u32) {
        per_asset_decimals::set_asset_decimals(&env, asset, decimals);
    }

    /// Gets the effective decimal precision for an asset.
    ///
    /// Returns the asset-specific setting if configured, otherwise returns
    /// the contract-wide decimals setting.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    ///
    /// # Returns
    ///
    /// Decimal precision for the asset.
    pub fn get_asset_decimals(env: Env, asset: Address) -> u32 {
        per_asset_decimals::get_asset_decimals(&env, &asset)
    }

    /// Clears the per-asset decimal override, reverting to contract-wide decimals.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Contract address of the asset.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn clear_asset_decimals(env: Env, asset: Address) {
        per_asset_decimals::clear_asset_decimals(&env, asset);
    }

    // -------------------------------------------------------------------------
    // #226: Cross-chain price verification
    // -------------------------------------------------------------------------

    /// Enables or disables cross-chain price verification globally.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `enabled` - `true` to enable verification, `false` to disable.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn set_cross_verify_enabled(env: Env, enabled: bool) {
        cross_chain_verify::set_cross_chain_verification_enabled(&env, enabled);
    }

    /// Checks if cross-chain price verification is currently enabled.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// `true` if verification is enabled, `false` otherwise.
    pub fn is_cross_verify_enabled(env: Env) -> bool {
        cross_chain_verify::is_cross_chain_verification_enabled(&env)
    }

    /// Sets the maximum allowed deviation between this chain and cross-chain prices.
    ///
    /// Expressed in basis points (100 bps = 1%). Maximum allowed is < 10000 (100%).
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `threshold_bps` - Deviation threshold in basis points.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `threshold_bps >= 10000`.
    pub fn set_cc_deviation_threshold(env: Env, threshold_bps: u32) {
        cross_chain_verify::set_cross_chain_deviation_threshold(&env, threshold_bps);
    }

    /// Gets the current cross-chain deviation threshold in basis points.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// Deviation threshold in basis points.
    pub fn get_cc_deviation_threshold(env: Env) -> u32 {
        cross_chain_verify::get_cross_chain_deviation_threshold(&env)
    }

    /// Submits a cross-chain price observation for verification.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `asset` - Asset address.
    /// * `oracle_chain` - Address of the oracle on the other chain.
    /// * `price` - Price from the external oracle.
    /// * `decimals` - Decimal precision of the external price.
    /// * `chain_id` - Identifier of the source chain (e.g., "ethereum").
    /// * `timestamp` - Unix timestamp of the price observation.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::AssetNotRegistered`] — if the asset is not registered.
    /// * [`ErrorCode::InvalidPrice`] — if the price is <= 0.
    pub fn submit_cross_chain_price(
        env: Env,
        asset: Address,
        oracle_chain: Address,
        price: i128,
        decimals: u32,
        chain_id: String,
        timestamp: u64,
    ) {
        cross_chain_verify::submit_cross_chain_price(
            &env,
            asset,
            oracle_chain,
            price,
            decimals,
            chain_id,
            timestamp,
        );
    }

    // -------------------------------------------------------------------------
    // #238: Admin operation spending limits
    // -------------------------------------------------------------------------

    /// Sets the daily limit for a specific admin operation type.
    ///
    /// Helps defend against compromised admin keys by limiting damage.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_type` - Operation type discriminant (0=AddSource, 1=RemoveSource, etc.).
    /// * `daily_limit` - Maximum operations per day of this type (must be > 0).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `daily_limit == 0`.
    pub fn set_admin_op_daily_limit(env: Env, op_type: u32, daily_limit: u32) {
        admin_op_limits::set_admin_op_daily_limit(&env, op_type, daily_limit);
    }

    /// Gets the daily limit for a specific admin operation type.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_type` - Operation type discriminant.
    ///
    /// # Returns
    ///
    /// Daily limit for the operation type.
    pub fn get_admin_op_daily_limit(env: Env, op_type: u32) -> u32 {
        admin_op_limits::get_admin_op_daily_limit(&env, op_type)
    }

    /// Gets the count of operations performed today for a given operation type.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `op_type` - Operation type discriminant.
    ///
    /// # Returns
    ///
    /// Number of operations of this type performed today.
    pub fn get_admin_op_daily_count(env: Env, op_type: u32) -> u32 {
        admin_op_limits::get_admin_op_daily_count(&env, op_type)
    }

    // -------------------------------------------------------------------------
    // #225: Source submission deadline enforcement
    // -------------------------------------------------------------------------

    /// Starts a new aggregation round with a submission deadline window.
    ///
    /// Submissions outside the [start_ledger, end_ledger] window will be excluded.
    /// This prevents last-millisecond price manipulation.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    /// * `start_ledger` - First ledger of the submission window (inclusive).
    /// * `end_ledger` - Last ledger of the submission window (inclusive).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    /// * [`ErrorCode::InvalidConfiguration`] — if `end_ledger <= start_ledger`.
    pub fn start_aggregation_round(env: Env, start_ledger: u32, end_ledger: u32) {
        submission_deadline::start_aggregation_round(&env, start_ledger, end_ledger);
    }

    /// Gets the current aggregation round configuration, if any.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Returns
    ///
    /// The current [`AggregationRound`] configuration, or `None` if no round is active.
    pub fn get_current_aggregation_round(env: Env) -> Option<crate::types::AggregationRound> {
        submission_deadline::get_current_round(&env)
    }

    /// Clears the current aggregation round, allowing submissions from any ledger.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban execution environment.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — if the caller is not the current admin.
    pub fn clear_aggregation_round(env: Env) {
        submission_deadline::clear_current_round(&env);
    }

    // =========================================================================
    // #186 — Adaptive Heartbeat / Source Liveness Detection
    // =========================================================================

    /// Returns the health status of a source as a [`SourceHealthStatus`] enum variant.
    ///
    /// - `Healthy` — source is submitting heartbeats and prices within the adaptive interval.
    /// - `Degraded` — source has missed ≥1 heartbeat but is still below the miss threshold.
    /// - `Inactive` — source has exceeded the consecutive-miss threshold.
    /// - `AutoRemoved` — source was automatically removed after extended inactivity.
    ///
    /// This is a read-only query; it does not mutate state.
    pub fn get_source_health(env: Env, source: Address) -> SourceHealthStatus {
        sources::get_source_health(&env, source)
    }

    /// Returns the number of consecutive missed heartbeats for a source.
    pub fn get_missed_heartbeats(env: Env, source: Address) -> u32 {
        sources::get_missed_heartbeats(&env, &source)
    }

    /// Returns the ledger sequence number of the most recent price submission from a source.
    pub fn get_last_price_ledger(env: Env, source: Address) -> u32 {
        sources::get_last_price_ledger(&env, source)
    }

    /// Sets the maximum number of ledgers a source may remain inactive before automatic removal.
    ///
    /// Admin-only. Minimum value is 1. Default is 64.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::InvalidConfiguration`] — value is 0.
    pub fn set_max_inactive_ledgers(env: Env, ledgers: u32) {
        sources::set_max_inactive_ledgers(&env, ledgers);
    }

    /// Returns the configured max-inactive-ledgers threshold.
    pub fn get_max_inactive_ledgers(env: Env) -> u32 {
        sources::get_max_inactive_ledgers(&env)
    }

    /// Sets the heartbeat window size used in the adaptive-interval formula.
    ///
    /// Admin-only. The window is the denominator in:
    /// `adaptive_interval = base_interval × (window + missed) / window`
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::InvalidConfiguration`] — value is 0.
    pub fn set_heartbeat_window(env: Env, window: u32) {
        sources::set_heartbeat_window(&env, window);
    }

    /// Returns the configured heartbeat window size (default 10).
    pub fn get_heartbeat_window(env: Env) -> u32 {
        sources::get_heartbeat_window(&env)
    }

    /// Scans all registered sources and automatically removes any that have been inactive
    /// for more than `max_inactive_ledgers` ledgers.
    ///
    /// **Race-condition guard**: never removes the last sources needed to maintain
    /// `min_sources_required` active sources.  Returns the count of sources removed.
    ///
    /// Callable by anyone — no authorization required.
    pub fn check_and_prune_inactive_sources(env: Env) -> u32 {
        sources::check_and_prune_inactive_sources(&env)
    }

    /// Computes the adaptive heartbeat deadline interval for a given miss count.
    ///
    /// Useful for off-chain clients that want to predict when their next heartbeat is due.
    ///
    /// Returns `base_interval × (window + missed) / window`, capped at `3 × base_interval`.
    pub fn compute_adaptive_interval(env: Env, missed: u32) -> u64 {
        let base = admin::get_heartbeat_interval(&env);
        let window = sources::get_heartbeat_window(&env);
        sources::compute_adaptive_interval(base, missed, window)
    }

    // =========================================================================
    // #187 — Commit-Reveal MEV Resistance
    // =========================================================================

    /// Commits a price hash for an asset in the current round.
    ///
    /// The `source` must call this during the open commit window for the round.
    /// The hash must be computed as:
    ///   `sha256(price_le_16bytes || salt_bytes || round_ledger_le_4bytes)`
    ///
    /// The commit is stored in temporary storage for at most
    /// `commit_window + reveal_window + 1` ledgers before automatic expiry.
    ///
    /// # Errors
    /// * [`ErrorCode::SourceNotFound`] — source is not registered.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    /// * [`ErrorCode::AlreadyCommitted`] — source already committed this round.
    /// * [`ErrorCode::RevealWindowClosed`] — called after commit window closed.
    pub fn commit_price(env: Env, source: Address, asset: Address, hash: soroban_sdk::BytesN<32>) {
        reentrancy::enter(&env);
        prices::commit_price(&env, source, asset, hash);
        reentrancy::exit(&env);
    }

    /// Reveals a committed price for a given round.
    ///
    /// Verifies `sha256(price_le || salt || round_ledger_le)` matches the stored hash.
    /// If the hash matches, the price is stored as a regular `PriceEntry` and aggregation
    /// is triggered.
    ///
    /// Must be called in the window `[round + commit_window, round + commit_window + reveal_window)`.
    ///
    /// # Errors
    /// * [`ErrorCode::CommitNotFound`] — no commit exists for this (source, asset, round).
    /// * [`ErrorCode::CommitExpired`] — reveal window has closed.
    /// * [`ErrorCode::RevealWindowClosed`] — called before reveal window opened.
    /// * [`ErrorCode::CommitHashMismatch`] — hash does not match.
    pub fn reveal_price(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        salt: soroban_sdk::Bytes,
        round_ledger: u32,
    ) {
        reentrancy::enter(&env);
        prices::reveal_price(&env, source, asset, price, salt, round_ledger);
        reentrancy::exit(&env);
    }

    /// Reveals up to 100 committed prices in a single atomic transaction.
    ///
    /// Each element is `(asset, price, salt, round_ledger)`. The entire call reverts
    /// if any single reveal fails.
    ///
    /// # Errors
    /// * [`ErrorCode::InvalidConfiguration`] — more than 100 entries provided.
    /// * Same per-entry errors as `reveal_price`.
    pub fn reveal_prices_batch(
        env: Env,
        source: Address,
        reveals: Vec<(Address, i128, soroban_sdk::Bytes, u32)>,
    ) {
        reentrancy::enter(&env);
        prices::reveal_prices_batch(&env, source, reveals);
        reentrancy::exit(&env);
    }

    /// Returns the canonical round-start ledger for the current ledger.
    ///
    /// Computed as `(current_ledger / commit_window) * commit_window`.
    pub fn current_round_ledger(env: Env) -> u32 {
        prices::current_round_ledger(&env)
    }

    /// Sets the commit window length (in ledgers).  Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — value is 0.
    pub fn set_commit_window(env: Env, ledgers: u32) {
        prices::set_commit_window(&env, ledgers);
    }

    /// Returns the current commit window in ledgers (default 20).
    pub fn get_commit_window(env: Env) -> u32 {
        prices::get_commit_window(&env)
    }

    /// Sets the reveal window length (in ledgers).  Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — value is 0.
    pub fn set_reveal_window(env: Env, ledgers: u32) {
        prices::set_reveal_window(&env, ledgers);
    }

    /// Returns the current reveal window in ledgers (default 20).
    pub fn get_reveal_window(env: Env) -> u32 {
        prices::get_reveal_window(&env)
    }

    /// Configures the BFT consensus guardrail for price aggregation.
    ///
    /// When `fault_tolerance > 0`, direct submissions are rejected and sources must
    /// commit and reveal prices before an aggregate is accepted.
    pub fn set_bft_parameters(env: Env, fault_tolerance: u32, method: u32) {
        reentrancy::enter(&env);
        prices::set_bft_parameters(&env, fault_tolerance, method);
        reentrancy::exit(&env);
    }

    /// Returns the configured BFT fault tolerance.
    pub fn get_bft_fault_tolerance(env: Env) -> u32 {
        prices::get_bft_fault_tolerance(&env)
    }

    /// Returns the configured BFT aggregation method.
    pub fn get_bft_aggregation_method(env: Env) -> u32 {
        prices::get_bft_aggregation_method(&env)
    }

    // =========================================================================
    // #292 — Standalone Commit-Reveal Mode & Slashing
    // =========================================================================

    /// Enables or disables standalone commit-reveal mode.
    ///
    /// When enabled, direct `submit_price` calls are rejected and sources must
    /// use `commit_price` / `reveal_price`. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn set_commit_reveal_enabled(env: Env, enabled: bool) {
        reentrancy::enter(&env);
        prices::set_commit_reveal_enabled(&env, enabled);
        reentrancy::exit(&env);
    }

    /// Returns whether standalone commit-reveal mode is enabled.
    pub fn get_commit_reveal_enabled(env: Env) -> bool {
        prices::get_commit_reveal_enabled(&env)
    }

    /// Sets the slash amount applied to sources who commit but do not reveal.
    ///
    /// Admin-only. Set to `0` to disable slashing.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn set_commit_reveal_slash_amount(env: Env, amount: i128) {
        reentrancy::enter(&env);
        prices::set_commit_reveal_slash_amount(&env, amount);
        reentrancy::exit(&env);
    }

    /// Returns the configured slash amount for non-revealing sources.
    pub fn get_commit_reveal_slash_amount(env: Env) -> i128 {
        prices::get_commit_reveal_slash_amount(&env)
    }

    /// Permissionless keeper endpoint: slashes a source that committed but failed
    /// to reveal for the given round.
    ///
    /// Must be called after the reveal window expires.
    ///
    /// # Errors
    /// * [`ErrorCode::CommitNotFound`] — no commit exists for this tuple.
    /// * [`ErrorCode::CommitExpired`] — reveal window has not expired.
    /// * [`ErrorCode::SlashFailed`] — source has no bond to slash.
    pub fn slash_expired_commits(env: Env, asset: Address, source: Address, round_ledger: u32) {
        prices::slash_expired_commits(&env, asset, source, round_ledger);
    }

    // =========================================================================
    // #188 — Economic Finality Gadget
    // =========================================================================

    /// Places the most-recently aggregated price for an asset into the pending-finality queue.
    ///
    /// Records the current ledger hash for reorg detection and emits
    /// `PricePendingFinalityEvent`.  Normally called by an off-chain keeper after each
    /// aggregation, or can be integrated into an on-chain keeper pattern.
    ///
    /// # Errors
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    /// * [`ErrorCode::NoData`] — no aggregate price exists for the asset.
    pub fn mark_price_pending(env: Env, asset: Address) {
        reentrancy::enter(&env);
        use crate::storage::check_registered_asset;
        check_registered_asset(&env, &asset);
        let agg_key = crate::types::DataKey::Aggregate(asset.clone());
        let agg: AggregatePrice = env
            .storage()
            .persistent()
            .get(&agg_key)
            .unwrap_or_else(|| panic_with_error!(&env, ErrorCode::NoData));
        finality::mark_price_pending(&env, &asset, &agg);
        reentrancy::exit(&env);
    }

    /// Attempts to finalize a pending price entry for an asset at `committed_ledger`.
    ///
    /// Returns `true` if finalization occurred; `false` if the finality window has not
    /// yet elapsed.
    ///
    /// # Errors
    /// * [`ErrorCode::NoData`] — no pending entry exists for this (asset, committed_ledger).
    /// * [`ErrorCode::AlreadyFinalized`] — entry is already finalized.
    /// * [`ErrorCode::PriceRetracted`] — entry was retracted.
    pub fn try_finalize_price(env: Env, asset: Address, committed_ledger: u32) -> bool {
        reentrancy::enter(&env);
        let result = finality::try_finalize_price(&env, &asset, committed_ledger);
        reentrancy::exit(&env);
        result
    }

    /// Returns the most-recently finalized price for an asset.
    ///
    /// `min_finality` is the minimum number of ledgers that must have elapsed since
    /// `committed_ledger` for the caller to accept it.  Use `0` for no minimum.
    ///
    /// # Errors
    /// * [`ErrorCode::NoData`] — no finalized price exists.
    /// * [`ErrorCode::InsufficientFinality`] — price is too new for `min_finality`.
    pub fn get_finalized_price(env: Env, asset: Address, min_finality: u32) -> FinalizedPrice {
        finality::get_finalized_price(&env, asset, min_finality)
    }

    /// Returns the current finality status of a pending price entry.
    ///
    /// # Errors
    /// * [`ErrorCode::NoData`] — no pending entry exists for (asset, committed_ledger).
    pub fn get_finality_status(env: Env, asset: Address, committed_ledger: u32) -> FinalityStatus {
        finality::get_finality_status(&env, asset, committed_ledger)
    }

    /// Admin: retracts a pending price before finalization (reorg protection).
    ///
    /// Must be called before `finality_ledger` is reached.  Emits `PriceRetractedEvent`.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::NoData`] — no pending entry exists.
    /// * [`ErrorCode::AlreadyFinalized`] — price already finalized.
    /// * [`ErrorCode::PriceRetracted`] — price already retracted.
    pub fn retract_price(env: Env, asset: Address, committed_ledger: u32) {
        reentrancy::enter(&env);
        finality::retract_price(&env, asset, committed_ledger);
        reentrancy::exit(&env);
    }

    /// Sets the finality window in ledgers.  Admin-only.  Default is 64.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — value is 0.
    pub fn set_finality_ledgers(env: Env, ledgers: u32) {
        finality::set_finality_ledgers(&env, ledgers);
    }

    /// Returns the configured finality window in ledgers (default 64).
    pub fn get_finality_ledgers(env: Env) -> u32 {
        finality::get_finality_ledgers(&env)
    }

    /// Checks whether the stored ledger hash for `suspect_ledger` indicates a reorg.
    ///
    /// Returns `true` if a reorg is detected, `false` otherwise.
    /// Note: in Soroban v26, only the current ledger can be checked automatically;
    /// for past ledgers, use `retract_price` after external reorg detection.
    pub fn check_reorg(env: Env, asset: Address, suspect_ledger: u32) -> bool {
        finality::check_reorg(&env, asset, suspect_ledger)
    }

    // =========================================================================
    // #176 — Prioritized Submission Fee Market
    // =========================================================================

    /// Enqueues a price submission into the priority fee market buffer.
    ///
    /// The `source` must authorize this call. Submissions are ordered by
    /// `priority_fee DESC, timestamp ASC` and processed in batches via
    /// `process_fee_market`.
    ///
    /// # Errors
    /// * [`ErrorCode::SourceNotFound`] — source is not registered.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    /// * [`ErrorCode::InvalidPrice`] — price is zero.
    /// * [`ErrorCode::FeeMarketBelowMinimum`] — priority_fee < min_priority_fee.
    pub fn fm_enqueue_submission(
        env: Env,
        source: Address,
        asset: Asset,
        price: u128,
        timestamp: u64,
        priority_fee: u128,
    ) {
        reentrancy::enter(&env);
        fee_market::enqueue_submission(&env, source, asset, price, timestamp, priority_fee);
        reentrancy::exit(&env);
    }

    /// Processes up to 20 queued submissions from the priority buffer.
    ///
    /// Callable by anyone. Returns the number of submissions processed.
    pub fn fm_process_fee_market(env: Env) -> u32 {
        reentrancy::enter(&env);
        let result = fee_market::process_fee_market(&env);
        reentrancy::exit(&env);
        result
    }

    /// Returns the current depth of the fee market priority queue.
    pub fn fm_get_pending_submissions(env: Env) -> u32 {
        fee_market::get_pending_submissions(&env)
    }

    /// Returns the accumulated fee balance owed to a source.
    pub fn fm_get_source_fee_balance(env: Env, source: Address) -> u128 {
        fee_market::get_source_fee_balance(&env, source)
    }

    /// Returns the accumulated treasury fee balance.
    pub fn fm_get_treasury_fee_balance(env: Env) -> u128 {
        fee_market::get_treasury_fee_balance(&env)
    }

    /// Sets the minimum priority fee. Admin only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn fm_set_min_priority_fee(env: Env, min_fee: u128) {
        fee_market::set_min_priority_fee(&env, min_fee);
    }

    /// Returns the current minimum priority fee. Default: 0.
    pub fn fm_get_min_priority_fee(env: Env) -> u128 {
        fee_market::get_min_priority_fee(&env)
    }

    /// Sets the fee distribution ratio (% to sources, remainder to treasury). Admin only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — ratio > 100.
    pub fn fm_set_fee_distribution_ratio(env: Env, ratio: u32) {
        fee_market::set_fee_distribution_ratio(&env, ratio);
    }

    /// Returns the current fee distribution ratio (% to sources). Default: 80.
    pub fn fm_get_fee_distribution_ratio(env: Env) -> u32 {
        fee_market::get_fee_distribution_ratio(&env)
    }

    /// Sets the treasury address for fee disbursement. Admin only.
    pub fn fm_set_treasury_address(env: Env, treasury: Address) {
        fee_market::set_treasury_address(&env, treasury);
    }

    // =========================================================================
    // #491 outlier filter, #492 latency analytics, #493 provenance,
    // #494 disagreement index — restored by the build repair below.
    // =========================================================================

    /// Configures the robust outlier pre-filter for `asset`. Admin only.
    ///
    /// `detector`: `0` disables filtering, `1` selects the median absolute
    /// deviation, `2` the interquartile range. `sensitivity_bps` is the
    /// exclusion threshold in that detector's units (default `35000` = 3.5
    /// MAD for detector 1, `15000` = 1.5 x IQR for detector 2).
    /// `min_sources` is the source-count floor below which filtering is
    /// skipped, in `4..=64`. Pass `None` to clear the override.
    ///
    /// # Errors
    /// * [`ErrorCode::InvalidConfiguration`] — a bound above is violated.
    pub fn set_outlier_config(env: Env, asset: Address, config: Option<types::OutlierConfig>) {
        outlier_filter::set_config(&env, asset, config);
    }

    /// Returns the prices the pre-filter excluded during the most recent
    /// aggregation of `asset`, with the score of each (#491).
    pub fn get_outlier_exclusions(
        env: Env,
        asset: Address,
    ) -> soroban_sdk::Vec<types::OutlierExclusion> {
        outlier_filter::get_exclusions(&env, &asset)
    }

    /// Returns the robust pre-filter configuration of `asset`.
    pub fn get_outlier_config(env: Env, asset: Address) -> types::OutlierConfig {
        outlier_filter::get_config(&env, &asset)
    }

    /// Returns latency percentiles for a (source, asset) pair over the
    /// rolling window of stored samples (#492).
    ///
    /// Every duration is in **ledgers**; `seconds_per_ledger` in the report
    /// gives the nominal conversion. `never_counted` counts submissions that
    /// were replaced before any aggregate counted them, and `window`
    /// carries the raw samples so the percentiles can be recomputed.
    pub fn get_latency_report(env: Env, source: Address, asset: Address) -> types::LatencyReport {
        latency::get_report(&env, &source, &asset)
    }

    /// Returns the raw rolling latency samples for a (source, asset) pair,
    /// oldest first (#492).
    pub fn get_latency_samples(
        env: Env,
        source: Address,
        asset: Address,
    ) -> soroban_sdk::Vec<types::LatencySample> {
        latency::get_samples(&env, &source, &asset)
    }

    /// Returns the provenance record of the aggregate published for
    /// `asset` at `ledger`, naming every contributing submission, source
    /// and weight (#493).
    ///
    /// # Errors
    /// * [`ErrorCode::NoData`] — no record at that ledger. It was never
    ///   written, or it was pruned along with the price history.
    pub fn get_provenance(env: Env, asset: Address, ledger: u32) -> types::ProvenanceRecord {
        provenance::get_record(&env, &asset, ledger)
            .unwrap_or_else(|| panic_with_error!(&env, ErrorCode::NoData))
    }

    /// Verifies a provenance record: its commitment matches its contents and
    /// it chains to its predecessor of the same asset (#493).
    ///
    /// Returns `false` for a record that was edited, replaced or back-dated.
    pub fn verify_provenance(env: Env, asset: Address, ledger: u32) -> bool {
        provenance::verify_link(&env, &asset, ledger)
    }

    /// Returns the pairwise disagreement index recorded by the most recent
    /// aggregate of `asset` (#494).
    pub fn get_disagreement_index(env: Env, asset: Address) -> Option<types::DisagreementIndex> {
        disagreement::get_index(&env, &asset)
    }

    // =========================================================================
    // #510 — Dead-Man Switch (liveness watchdog)
    // =========================================================================

    /// Arms the dead-man switch. Admin-only.
    ///
    /// `trigger_after = 0` disables the switch. While armed, the contract
    /// enters a degraded state once no operator heartbeat has been seen for
    /// `trigger_after` seconds, rejecting submissions and serving no price.
    /// The degraded state is cleared by a recovery guardian, not by the admin
    /// key, so it survives loss of the admin.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `warn_after >= trigger_after`,
    ///   or no operator was supplied while arming.
    pub fn dead_man_configure(
        env: Env,
        trigger_after: u64,
        warn_after: u64,
        operators: Vec<Address>,
    ) {
        crate::input_validation::validate_list_len(
            &env,
            "dead_man_configure",
            "operators",
            operators.len(),
        );
        dead_man::configure(&env, trigger_after, warn_after, operators);
    }

    /// Returns the dead-man switch configuration.
    pub fn dead_man_get_config(env: Env) -> DeadManConfig {
        dead_man::get_config(&env)
    }

    /// Records a liveness heartbeat from a registered operator.
    ///
    /// `operator` must authorize the call *and* be in the operator set, so a
    /// heartbeat cannot be spoofed. A heartbeat does not clear the degraded
    /// state — only the recovery path does.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::DeadManDisabled`] — the switch is not armed.
    /// * [`ErrorCode::NotAuthorized`] — not a registered operator.
    pub fn dead_man_heartbeat(env: Env, operator: Address) {
        dead_man::heartbeat(&env, operator);
    }

    /// Evaluates the heartbeat deadline, entering the degraded state if it has
    /// passed. Permissionless and idempotent.
    ///
    /// # Returns
    ///
    /// The resulting [`DeadManState`].
    pub fn dead_man_evaluate(env: Env) -> u32 {
        match dead_man::evaluate(&env) {
            DeadManState::Operational => 0,
            DeadManState::Degraded => 1,
        }
    }

    /// Returns whether the contract is in the dead-man degraded state.
    pub fn dead_man_is_degraded(env: Env) -> bool {
        dead_man::is_degraded(&env)
    }

    /// Clears the degraded state and resumes serving.
    ///
    /// Callable by any registered recovery guardian, so recovery does not
    /// depend on the admin key. The admin may also clear it while it holds the
    /// key.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotDegraded`] — the contract is not degraded.
    /// * [`ErrorCode::NotAuthorized`] — caller is neither admin nor guardian.
    pub fn dead_man_recover(env: Env, guardian: Address) {
        dead_man::recover(&env, guardian);
    }

    // =========================================================================
    // #178 — N-of-M Multi-Sig Governance & Ordered Timelock
    // =========================================================================

    /// Sets the governor list and required approval threshold. Admin only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — required is 0 or > governor count.
    pub fn ms_set_governors(env: Env, governors: Vec<Address>, required: u32) {
        crate::input_validation::validate_list_len(
            &env,
            "ms_set_governors",
            "governors",
            governors.len(),
        );
        multisig::set_governors(&env, governors, required);
    }

    /// Returns the current governor list.
    pub fn ms_get_governors(env: Env) -> Vec<Address> {
        multisig::get_governors(&env)
    }

    /// Returns the required approvals threshold.
    pub fn ms_get_required_approvals(env: Env) -> u32 {
        multisig::get_required_approvals(&env)
    }

    /// Proposes a new multi-sig governance operation.
    ///
    /// Any registered governor may propose. The operation enters the queue
    /// in pending state and requires N-of-M approvals before the timelock starts.
    ///
    /// Returns the assigned operation ID.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — proposer is not a registered governor.
    pub fn ms_propose_operation(
        env: Env,
        proposer: Address,
        op_type: u32,
        data: soroban_sdk::Bytes,
    ) -> u32 {
        reentrancy::enter(&env);
        let op_enum = match op_type {
            0 => types::OperationType::Upgrade,
            1 => types::OperationType::SetAdmin,
            2 => types::OperationType::SetMinSources,
            3 => types::OperationType::SetMaxHistory,
            4 => types::OperationType::SetResolution,
            5 => types::OperationType::SetDecimals,
            6 => types::OperationType::SetDescription,
            7 => types::OperationType::SetTimestampThreshold,
            _ => panic_with_error!(&env, ErrorCode::InvalidOperationType),
        };
        let result = multisig::propose_ms_operation(&env, proposer, op_enum, data);
        reentrancy::exit(&env);
        result
    }

    /// Approves a pending multi-sig operation.
    ///
    /// Once the N-th approval is submitted the timelock clock starts.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — governor is not registered.
    /// * [`ErrorCode::OperationNotFound`] — no operation with this ID.
    /// * [`ErrorCode::AlreadyApproved`] — governor already approved this op.
    pub fn ms_approve_operation(env: Env, governor: Address, op_id: u32) {
        reentrancy::enter(&env);
        multisig::approve_operation(&env, governor, op_id);
        reentrancy::exit(&env);
    }

    /// Retracts a governor's previous approval.
    ///
    /// If approval count drops below quorum the timelock is paused.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — governor is not registered.
    /// * [`ErrorCode::OperationNotFound`] — no operation with this ID.
    /// * [`ErrorCode::ApprovalNotFound`] — governor had not approved this op.
    pub fn ms_retract_approval(env: Env, governor: Address, op_id: u32) {
        reentrancy::enter(&env);
        multisig::retract_approval(&env, governor, op_id);
        reentrancy::exit(&env);
    }

    /// Executes the head operation of the multi-sig queue after quorum and timelock.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — executor is not admin or governor.
    /// * [`ErrorCode::MsNotQueueHead`] — op_id is not the current queue head.
    /// * [`ErrorCode::MsQuorumNotReached`] — insufficient approvals.
    /// * [`ErrorCode::TimelockNotReady`] — timelock delay not elapsed.
    pub fn ms_execute_operation(env: Env, executor: Address, op_id: u32) {
        reentrancy::enter(&env);
        multisig::execute_ms_operation(&env, executor, op_id);
        reentrancy::exit(&env);
    }

    /// Cancels a pending multi-sig operation. Admin or any governor may cancel.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — canceller is not admin or governor.
    /// * [`ErrorCode::OperationNotFound`] — no operation with this ID.
    pub fn ms_cancel_operation(env: Env, canceller: Address, op_id: u32) {
        reentrancy::enter(&env);
        multisig::cancel_ms_operation(&env, canceller, op_id);
        reentrancy::exit(&env);
    }

    /// Returns a pending multi-sig operation by ID.
    ///
    /// # Errors
    /// * [`ErrorCode::OperationNotFound`] — no operation with this ID.
    pub fn ms_get_operation(env: Env, op_id: u32) -> MultiSigOperation {
        multisig::get_ms_operation(&env, op_id)
    }

    /// Returns the ID of the current queue head (0 if the queue is empty).
    pub fn ms_get_queue_head(env: Env) -> u32 {
        multisig::get_ms_queue_head(&env)
    }

    // =========================================================================
    // #177 — Exotic Asset Fair-Value Pricing Engine
    // =========================================================================

    /// Registers the pricing configuration for an exotic asset. Admin only.
    ///
    /// Supports Direct, LPToken, Index, and Option asset types.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn exotic_set_config(env: Env, asset: Address, config: AssetPricingConfig) {
        exotic_pricing::set_exotic_asset_config(&env, asset, config);
    }

    /// Returns the pricing configuration for an exotic asset.
    pub fn exotic_get_config(env: Env, asset: Address) -> Option<AssetPricingConfig> {
        exotic_pricing::get_exotic_asset_config(&env, asset)
    }

    /// Computes and returns the fair value of an exotic asset.
    ///
    /// Performs recursive component resolution (max depth 3) with cycle detection.
    /// Returns the price scaled by 10^18.
    ///
    /// # Errors
    /// * [`ErrorCode::ExoticAssetNotConfigured`] — no config set for asset.
    /// * [`ErrorCode::ExoticCycleDetected`] — circular component dependency.
    /// * [`ErrorCode::ExoticCycleLimitExceeded`] — max recursion depth reached.
    /// * [`ErrorCode::NoData`] — a required component price is unavailable.
    pub fn exotic_get_price(env: Env, asset: Address) -> i128 {
        exotic_pricing::get_exotic_price(&env, &asset)
    }

    // =========================================================================
    // #175 — Off-Chain ZK Proof Verification (Groth16/BN254)
    // =========================================================================

    /// Stores the Groth16 verifying key. Admin / governance only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn zk_set_verification_key(env: Env, vk: Groth16VerifyingKey) {
        zk_verify::set_verification_key(&env, vk);
    }

    /// Returns the stored Groth16 verifying key, or `None` if not configured.
    pub fn zk_get_verification_key(env: Env) -> Option<Groth16VerifyingKey> {
        zk_verify::get_verification_key(&env)
    }

    /// Verifies a Groth16/BN254 proof and submits the attested price if valid.
    ///
    /// `public_signals` must contain at least 3 field elements:
    /// `[asset_id_hash, price, timestamp]`.
    ///
    /// # Errors
    /// * [`ErrorCode::ZkVkNotSet`] — no verifying key has been set.
    /// * [`ErrorCode::ZkProofInvalid`] — proof verification failed.
    /// * [`ErrorCode::ZkInvalidPublicSignals`] — wrong number of public signals.
    /// * [`ErrorCode::SourceNotFound`] — source is not registered.
    /// * [`ErrorCode::AssetNotRegistered`] — asset is not registered.
    /// * [`ErrorCode::InvalidPrice`] — attested price is zero or negative.
    pub fn zk_submit_price(
        env: Env,
        source: Address,
        asset: Address,
        proof: Groth16Proof,
        public_signals: Vec<soroban_sdk::BytesN<32>>,
    ) {
        // #506 — elements are fixed width, but the caller controls the count.
        crate::input_validation::validate_list_len(
            &env,
            "zk_submit_price",
            "public_signals",
            public_signals.len(),
        );
        reentrancy::enter(&env);
        zk_verify::submit_zk_price(&env, source, asset, proof, public_signals);
        reentrancy::exit(&env);
    }

    // =========================================================================
    // #179 — State Channel for High-Frequency Price Updates
    // =========================================================================

    /// Opens a state channel for `source` with a locked `deposit`.
    ///
    /// The `source` must authorize this call. The deposit is transferred from
    /// `source` to the contract using the SAC token at `token_contract`.
    ///
    /// # Errors
    /// * [`ErrorCode::ChannelAlreadyOpen`] — channel already exists and is open.
    /// * [`ErrorCode::InvalidPrice`]       — deposit is ≤ 0.
    pub fn sc_open_channel(env: Env, source: Address, deposit: i128, token_contract: Address) {
        reentrancy::enter(&env);
        state_channel::open_channel(&env, source, deposit, token_contract);
        reentrancy::exit(&env);
    }

    /// Submits a batch of signed price updates to an open state channel.
    ///
    /// All items must have strictly increasing nonces. The highest-nonce item
    /// becomes the channel's new state.
    ///
    /// # Errors
    /// * [`ErrorCode::ChannelNotFound`]  — no open channel for `source`.
    /// * [`ErrorCode::NotAuthorized`]    — Ed25519 signature invalid.
    /// * [`ErrorCode::InvalidTimestamp`] — nonces are not strictly increasing.
    pub fn sc_submit_batch(
        env: Env,
        source: Address,
        batch: Vec<BatchItem>,
        signature: BytesN<64>,
        source_pubkey: BytesN<32>,
    ) {
        crate::input_validation::validate_list_len(&env, "sc_submit_batch", "batch", batch.len());
        reentrancy::enter(&env);
        state_channel::submit_batch(&env, source, batch, signature, source_pubkey);
        reentrancy::exit(&env);
    }

    /// Closes an open state channel and refunds the remaining deposit to `source`.
    ///
    /// The `source` must authorize this call.
    ///
    /// # Errors
    /// * [`ErrorCode::ChannelNotFound`] — no open channel for `source`.
    pub fn sc_close_channel(env: Env, source: Address) {
        reentrancy::enter(&env);
        state_channel::close_channel(&env, source);
        reentrancy::exit(&env);
    }

    /// Disputes a state channel when the source has gone offline.
    ///
    /// May be called by anyone after `dispute_timeout` has elapsed. If the
    /// presented batch has a higher nonce and a valid signature, the channel
    /// state is updated.
    ///
    /// # Errors
    /// * [`ErrorCode::ChannelNotFound`]  — no open channel for `source`.
    /// * [`ErrorCode::TimelockNotReady`] — dispute_timeout not yet elapsed.
    /// * [`ErrorCode::NotAuthorized`]    — Ed25519 signature invalid.
    /// * [`ErrorCode::InvalidTimestamp`] — presented nonces do not advance state.
    pub fn sc_dispute_channel(
        env: Env,
        source: Address,
        last_known_batch: Vec<BatchItem>,
        signature: BytesN<64>,
        source_pubkey: BytesN<32>,
    ) {
        crate::input_validation::validate_list_len(
            &env,
            "sc_dispute_channel",
            "last_known_batch",
            last_known_batch.len(),
        );
        reentrancy::enter(&env);
        state_channel::dispute_channel(&env, source, last_known_batch, signature, source_pubkey);
        reentrancy::exit(&env);
    }

    /// Returns the current state of a channel, or `None` if not found.
    pub fn sc_get_channel(env: Env, source: Address) -> Option<StateChannel> {
        state_channel::get_channel(&env, source)
    }

    // =========================================================================
    // #180 — AMM Data Feeds
    // =========================================================================

    /// Initialises a constant-product AMM pool for `asset`. Admin-only.
    ///
    /// Seeds the pool with `initial_x` and `initial_y` reserves.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::PoolAlreadyExists`]    — pool already exists.
    /// * [`ErrorCode::InvalidConfiguration`] — either initial reserve is ≤ 0.
    pub fn amm_init(
        env: Env,
        asset: Symbol,
        asset_x: Address,
        asset_y: Address,
        initial_x: i128,
        initial_y: i128,
    ) {
        reentrancy::enter(&env);
        amm::init_amm(&env, asset, asset_x, asset_y, initial_x, initial_y);
        reentrancy::exit(&env);
    }

    /// Adds liquidity to an existing AMM pool.
    ///
    /// Transfers `amount_x` and `amount_y` from `caller` to the pool and
    /// recomputes `k`.
    ///
    /// # Errors
    /// * [`ErrorCode::PoolNotFound`] — pool does not exist.
    /// * [`ErrorCode::InvalidPrice`] — either amount is ≤ 0.
    pub fn amm_add_liquidity(
        env: Env,
        caller: Address,
        asset: Symbol,
        amount_x: i128,
        amount_y: i128,
    ) {
        reentrancy::enter(&env);
        amm::add_liquidity(&env, caller, asset, amount_x, amount_y);
        reentrancy::exit(&env);
    }

    /// Executes a constant-product swap in the pool for `asset`.
    ///
    /// Returns the actual output amount received after the 0.3 % fee.
    ///
    /// # Errors
    /// * [`ErrorCode::PoolNotFound`]         — pool not found or disabled.
    /// * [`ErrorCode::InvalidPrice`]         — `amount_in` ≤ 0.
    /// * [`ErrorCode::SlippageExceeded`]     — output < `min_return`.
    /// * [`ErrorCode::AmmPriceManipulation`] — post-swap price deviation too high.
    pub fn amm_swap(
        env: Env,
        caller: Address,
        asset: Symbol,
        from_asset: Address,
        to_asset: Address,
        amount_in: i128,
        min_return: i128,
    ) -> i128 {
        reentrancy::enter(&env);
        let result = amm::swap(
            &env, caller, asset, from_asset, to_asset, amount_in, min_return,
        );
        reentrancy::exit(&env);
        result
    }

    /// Enables or disables an AMM pool. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::PoolNotFound`]  — pool does not exist.
    pub fn amm_set_status(env: Env, asset: Symbol, enabled: bool) {
        reentrancy::enter(&env);
        amm::set_amm_status(&env, asset, enabled);
        reentrancy::exit(&env);
    }

    /// Returns the current pool state, or `None` if not found.
    pub fn amm_get_pool(env: Env, asset: Symbol) -> Option<AmmPool> {
        amm::get_amm_pool(&env, asset)
    }

    /// Sets the maximum allowed AMM-to-oracle price deviation (basis points). Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `bps > 100_000`.
    pub fn amm_set_max_deviation_bps(env: Env, bps: u32) {
        amm::set_amm_max_deviation_bps(&env, bps);
    }

    /// Returns the current AMM max-deviation setting (basis points). Default: 500.
    pub fn amm_get_max_deviation_bps(env: Env) -> u32 {
        amm::get_amm_max_deviation_bps(&env)
    }

    /// Sets the AMM weight for an asset used during aggregation. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `weight_bps > 10_000`.
    pub fn amm_set_weight(env: Env, asset: Address, weight_bps: u32, enabled: bool) {
        amm::set_amm_weight(&env, asset, weight_bps, enabled);
    }

    /// Returns the AMM weight configuration for an asset, or `None` if not set.
    pub fn amm_get_weight(env: Env, asset: Address) -> Option<AmmWeightConfig> {
        amm::get_amm_weight(&env, asset)
    }

    /// Registers a Soroswap pool for price derivation. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — either reserve is ≤ 0.
    pub fn soroswap_register_pool(
        env: Env,
        asset_a: Address,
        asset_b: Address,
        reserve_a: i128,
        reserve_b: i128,
        fee_bps: u32,
    ) {
        amm::register_soroswap_pool(&env, asset_a, asset_b, reserve_a, reserve_b, fee_bps);
    }

    /// Returns the Soroswap pool configuration, or `None` if not found.
    pub fn soroswap_get_pool(env: Env, asset_a: Address, asset_b: Address) -> Option<SoroswapPool> {
        amm::get_soroswap_pool(&env, asset_a, asset_b)
    }

    /// Enables or disables a Soroswap pool. Admin-only.
    pub fn soroswap_set_pool_status(env: Env, asset_a: Address, asset_b: Address, enabled: bool) {
        amm::set_soroswap_pool_status(&env, asset_a, asset_b, enabled);
    }

    /// Reads the Soroswap spot price for an asset pair.
    ///
    /// Returns `None` if the pool is disabled or unregistered.
    pub fn get_soroswap_price(env: Env, asset_a: Address, asset_b: Address) -> Option<i128> {
        amm::read_soroswap_price(&env, asset_a, asset_b)
    }

    /// Registers a Soroswap TWAP pair adapter. Admin-only.
    pub fn soroswap_twap_register(
        env: Env,
        asset_a: Address,
        asset_b: Address,
        pool: Address,
        min_liquidity: i128,
    ) {
        soroswap_twap::register(&env, asset_a, asset_b, pool, min_liquidity);
    }

    /// Updates a Soroswap TWAP pair's reserve snapshot.
    pub fn soroswap_twap_update_snapshot(
        env: Env,
        source: Address,
        asset_a: Address,
        asset_b: Address,
    ) {
        soroswap_twap::update_snapshot(&env, source, asset_a, asset_b);
    }

    /// Reads the latest computable Soroswap TWAP, if available.
    pub fn soroswap_twap_get_price(env: Env, asset_a: Address, asset_b: Address) -> Option<i128> {
        soroswap_twap::get_price(&env, asset_a, asset_b)
    }

    /// Computes and submits the Soroswap TWAP for an oracle asset.
    pub fn soroswap_twap_submit(
        env: Env,
        source: Address,
        asset: Address,
        asset_a: Address,
        asset_b: Address,
    ) {
        soroswap_twap::submit(&env, source, asset, asset_a, asset_b);
    }

    /// Registers a Stellar DEX pool pair. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — either reserve is ≤ 0.
    pub fn dex_register_pool(
        env: Env,
        asset_a: Address,
        asset_b: Address,
        reserve_a: i128,
        reserve_b: i128,
    ) {
        dex::register_dex_pool(&env, asset_a, asset_b, reserve_a, reserve_b);
    }

    /// Returns the DEX price for `asset` against its paired asset, or `None`.
    pub fn get_dex_price(env: Env, asset: Address) -> Option<DexPrice> {
        dex::get_dex_price(&env, asset)
    }

    // =========================================================================
    // #1006 — SDEX Order-Book Mid-Price Adapter
    // =========================================================================

    /// Updates the SDEX adapter manipulation-guard configuration (#1006). Admin-only.
    ///
    /// * `max_spread_bps` — reject snapshots whose bid/ask spread exceeds this value
    ///   in basis points. `0` disables the spread guard.
    /// * `min_depth` — reject snapshots whose combined order-book depth (bid + ask)
    ///   is below this value (scaled by `10^decimals`). `0` disables.
    pub fn set_sdex_config(env: Env, max_spread_bps: u32, min_depth: i128) {
        with_reentrancy_guard(&env, || {
            sdex_adapter::set_sdex_config(&env, max_spread_bps, min_depth);
        });
    }

    /// Submits a depth-weighted SDEX order-book mid-price snapshot (#1006).
    ///
    /// Called by the off-chain SDEX adapter node after computing the depth-weighted mid
    /// from Horizon `GET /order_book`. The on-chain manipulation guard rejects snapshots
    /// with excessive spread or insufficient depth.
    ///
    /// # Arguments
    ///
    /// * `source` — registered oracle source (must authorize).
    /// * `base` / `quote` — the trading pair.
    /// * `mid_price` — depth-weighted mid scaled by `10^decimals`.
    /// * `best_bid` / `best_ask` — best quotes at snapshot time.
    /// * `bid_depth` / `ask_depth` — order-book depth in the weighted average.
    /// * `timestamp` — Unix timestamp of the Horizon response.
    pub fn submit_sdex_price(
        env: Env,
        source: Address,
        base: Address,
        quote: Address,
        mid_price: i128,
        best_bid: i128,
        best_ask: i128,
        bid_depth: i128,
        ask_depth: i128,
        timestamp: u64,
    ) {
        with_reentrancy_guard(&env, || {
            sdex_adapter::submit_sdex_price(
                &env, source, base, quote, mid_price, best_bid, best_ask, bid_depth, ask_depth,
                timestamp,
            );
        });
    }

    /// Returns the latest SDEX order-book snapshot for `base`/`quote` (#1006),
    /// or `None` if no snapshot has been submitted yet.
    pub fn get_sdex_snapshot(
        env: Env,
        base: Address,
        quote: Address,
    ) -> Option<sdex_adapter::SdexSnapshot> {
        sdex_adapter::get_sdex_snapshot(&env, base, quote)
    }

    /// Returns a serialized state dump for off-chain inspection.
    pub fn oracle_state_dump(env: Env) -> StateDump {
        state_introspection::build_state_dump(&env)
    }

    /// Returns aggregated state analysis statistics.
    pub fn oracle_state_analyze(env: Env) -> StateAnalysis {
        state_introspection::build_state_analysis(&env)
    }

    // =========================================================================
    // #181 — VDF Randomness for Source Sampling
    // =========================================================================

    /// Sets the number of sources to select per VDF sampling round. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`]        — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `n` is 0.
    pub fn vdf_set_sampling_size(env: Env, n: u32) {
        vdf_sampler::set_sampling_size(&env, n);
    }

    /// Returns the configured VDF sampling size. Default: 3.
    pub fn vdf_get_sampling_size(env: Env) -> u32 {
        vdf_sampler::get_sampling_size(&env)
    }

    /// Returns the current VDF seed derived from ledger sequence and timestamp.
    ///
    /// Off-chain VDF provers call this to obtain the input seed.
    pub fn vdf_get_current_seed(env: Env) -> BytesN<32> {
        vdf_sampler::get_current_seed(&env)
    }

    /// Verifies a VDF proof and returns `true` if it passes the lightweight check.
    ///
    /// This exposes the verifier for off-chain testing purposes. The full
    /// `sample_sources` call internally invokes this check.
    pub fn vdf_verify_proof(
        env: Env,
        seed: BytesN<32>,
        proof: Bytes,
        iterations: u64,
        output: BytesN<32>,
    ) -> bool {
        vdf_sampler::verify_vdf_proof(&env, seed, proof, iterations, output)
    }

    /// Samples `n` source addresses using VDF randomness.
    ///
    /// Verifies the proof against the current ledger seed. Falls back to all
    /// registered sources if the proof is empty or invalid.
    ///
    /// # Returns
    ///
    /// A `Vec<Address>` of selected source addresses.
    pub fn vdf_sample_sources(
        env: Env,
        proof: Bytes,
        output: BytesN<32>,
        iterations: u64,
    ) -> Vec<Address> {
        vdf_sampler::sample_sources(&env, proof, output, iterations)
    }

    // =========================================================================
    // #182 — Cross-Chain Price Relay
    // =========================================================================

    /// Emits a structured cross-chain price update event for `asset_symbol`.
    ///
    /// Should be called after a successful price aggregation. The event is
    /// indexed under `(symbol!("price_upd"), asset_symbol)` for off-chain
    /// relayers to pick up.
    pub fn relay_emit_price_update(env: Env, asset_symbol: Symbol, payload: PriceEventPayload) {
        crate::storage::get_admin(&env).require_auth();
        cross_chain_relay::emit_price_update(&env, asset_symbol, payload);
    }

    /// Configures cross-chain relay settings (quorum threshold, Merkle path bits).
    /// Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    pub fn relay_set_config(env: Env, config: CrossChainRelayConfig) {
        cross_chain_relay::set_relay_config(&env, config);
    }

    /// Returns the current cross-chain relay configuration, or `None` if not set.
    pub fn relay_get_config(env: Env) -> Option<CrossChainRelayConfig> {
        cross_chain_relay::get_relay_config(&env)
    }

    /// Verifies SCP validator quorum signatures over a Stellar ledger header hash.
    ///
    /// Returns `true` when the required fraction of validators (per config) have
    /// produced valid Ed25519 signatures.
    pub fn relay_verify_validator_set(
        env: Env,
        header_hash: BytesN<32>,
        validators: Vec<BytesN<32>>,
        signatures: Vec<BytesN<64>>,
    ) -> bool {
        // #506 — bound both lists: each element is fixed width, the length is not.
        crate::input_validation::validate_list_len(
            &env,
            "relay_verify_validator_set",
            "validators",
            validators.len(),
        );
        crate::input_validation::validate_list_len(
            &env,
            "relay_verify_validator_set",
            "signatures",
            signatures.len(),
        );
        cross_chain_relay::verify_validator_set(&env, header_hash, validators, signatures)
    }

    /// Verifies a SHA-256 Merkle proof authenticating a price event in a Stellar ledger.
    ///
    /// Returns `true` if the proof resolves to `header_hash`.
    pub fn relay_verify_event_proof(
        env: Env,
        header_hash: BytesN<32>,
        proof: Vec<BytesN<32>>,
        event_data: PriceEventPayload,
    ) -> bool {
        // #506 — bound the Merkle proof path supplied by the caller.
        crate::input_validation::validate_list_len(
            &env,
            "relay_verify_event_proof",
            "proof",
            proof.len(),
        );
        cross_chain_relay::verify_event_proof(&env, header_hash, proof, event_data)
    }

    /// Checks internal consistency of a `StellarHeader` by verifying its hash.
    ///
    /// Returns `true` if `sha256(sequence || tx_set_hash || bucket_list_hash)`
    /// matches `header.expected_hash`.
    pub fn relay_verify_header(env: Env, header: StellarHeader) -> bool {
        cross_chain_relay::verify_header_consistency(&env, &header)
    }

    // =========================================================================
    // #245 — Admin Key Social Recovery
    // =========================================================================

    /// Registers the guardian set and required approval threshold. Admin-only.
    /// Replaces any previously configured guardian set.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidGuardianConfig`] — threshold is `0` or exceeds guardian count.
    pub fn recovery_set_guardians(env: Env, guardians: Vec<Address>, threshold: u32) {
        crate::input_validation::validate_list_len(
            &env,
            "recovery_set_guardians",
            "guardians",
            guardians.len(),
        );
        recovery::set_guardians(&env, guardians, threshold);
    }

    /// Returns the currently registered guardian addresses.
    pub fn recovery_get_guardians(env: Env) -> Vec<Address> {
        recovery::get_guardians(&env)
    }

    /// Returns the number of guardian approvals required to reach recovery threshold.
    pub fn recovery_get_threshold(env: Env) -> u32 {
        recovery::get_recovery_threshold(&env)
    }

    /// Sets the cancellation-window delay in ledgers between reaching guardian
    /// threshold and a recovery becoming eligible for auto-execution. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — `delay_ledgers` is `0`.
    pub fn recovery_set_delay(env: Env, delay_ledgers: u32) {
        recovery::set_recovery_delay(&env, delay_ledgers);
    }

    /// Returns the configured cancellation-window delay in ledgers. Default: ~1 day.
    pub fn recovery_get_delay(env: Env) -> u32 {
        recovery::get_recovery_delay(&env)
    }

    /// A guardian approves recovery, naming `new_admin` as the candidate replacement
    /// admin. The first guardian to call this initiates the recovery; once the
    /// configured threshold of distinct guardian approvals is reached, the
    /// cancellation-window delay starts.
    ///
    /// # Errors
    /// * [`ErrorCode::NotGuardian`] — caller is not a registered guardian.
    /// * [`ErrorCode::RecoveryAlreadyPending`] — a recovery is already pending for a
    ///   different candidate; the admin must cancel it first.
    /// * [`ErrorCode::RecoveryAlreadyApproved`] — this guardian already approved.
    pub fn recovery_approve(env: Env, guardian: Address, new_admin: Address) {
        reentrancy::enter(&env);
        recovery::approve_recovery(&env, guardian, new_admin);
        reentrancy::exit(&env);
    }

    /// Cancels the pending recovery. Admin-only — the cancellation window that lets
    /// a still-in-control admin stop a recovery before it executes.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::RecoveryNotPending`] — no recovery is currently pending.
    pub fn recovery_cancel(env: Env) {
        reentrancy::enter(&env);
        recovery::cancel_recovery(&env);
        reentrancy::exit(&env);
    }

    /// Executes a ready recovery, installing its candidate as the new contract admin.
    /// Callable by anyone once guardian threshold has been reached and the
    /// cancellation-window delay has elapsed.
    ///
    /// # Errors
    /// * [`ErrorCode::RecoveryNotPending`] — no recovery is currently pending.
    /// * [`ErrorCode::RecoveryDelayNotElapsed`] — threshold not yet reached, or the
    ///   cancellation-window delay has not yet elapsed.
    pub fn recovery_execute(env: Env) {
        reentrancy::enter(&env);
        recovery::execute_recovery(&env);
        reentrancy::exit(&env);
    }

    /// Returns the currently pending recovery, if any.
    pub fn recovery_get_pending(env: Env) -> Option<GuardianRecovery> {
        recovery::get_pending_recovery(&env)
    }

    // =========================================================================
    // #283 — Stellar DID Integration
    // =========================================================================

    /// Registers a DID document under `did_address`. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — document exceeds length limit.
    pub fn did_register(env: Env, did_address: Address, document: String) {
        did::register_did(&env, did_address, document);
    }

    /// Links an oracle source to a DID address. Admin-only.
    pub fn did_link_source(env: Env, source: Address, did: Address, verified: bool) {
        did::link_source_did(&env, source, did, verified);
    }

    /// Verifies a DID document exists on-chain.
    pub fn did_verify(env: Env, did_address: Address) -> bool {
        did::verify_did(&env, did_address)
    }

    /// Returns the DID document for a given DID address, or `None`.
    pub fn did_get_document(env: Env, did_address: Address) -> Option<String> {
        did::get_did_document(&env, did_address)
    }

    /// Returns the DID link for a source, or `None`.
    pub fn did_get_source_link(env: Env, source: Address) -> Option<SourceDidLink> {
        did::get_source_did(&env, source)
    }

    /// Returns all source-DID links.
    pub fn did_get_all_source_links(env: Env) -> Vec<SourceDidLink> {
        did::get_all_source_dids(&env)
    }

    // =========================================================================
    // #282 — Bridge Oracle for Non-Stellar Assets
    // =========================================================================

    /// Registers a bridge oracle contract for a non-Stellar asset pair. Admin-only.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not admin.
    /// * [`ErrorCode::InvalidConfiguration`] — validation fails.
    pub fn bridge_register_oracle(env: Env, config: BridgeOracleConfig) {
        bridge_oracle::register_bridge_oracle(&env, config);
    }

    /// Returns the bridge oracle configuration for an asset pair, or `None`.
    pub fn bridge_get_oracle(
        env: Env,
        source_asset: Address,
        target_asset: Address,
    ) -> Option<BridgeOracleConfig> {
        bridge_oracle::get_bridge_oracle(&env, source_asset, target_asset)
    }

    /// Submits a bridged price observation. Must be called by the bridge oracle contract.
    ///
    /// # Errors
    /// * [`ErrorCode::NotAuthorized`] — caller is not the bridge oracle.
    /// * [`ErrorCode::InvalidConfiguration`] — price is non-positive.
    pub fn bridge_submit_price(
        env: Env,
        source_asset: Address,
        target_asset: Address,
        price: i128,
        timestamp: u64,
    ) {
        bridge_oracle::submit_bridged_price(&env, source_asset, target_asset, price, timestamp);
    }

    /// Returns the latest bridged price for an asset pair, or `None`.
    pub fn bridge_get_price(
        env: Env,
        source_asset: Address,
        target_asset: Address,
    ) -> Option<BridgedPrice> {
        bridge_oracle::get_bridged_price(&env, source_asset, target_asset)
    }

    /// Normalizes a raw bridge price into the oracle decimal scale.
    pub fn bridge_normalize_price(
        env: Env,
        raw_price: i128,
        target_decimals: u32,
        config: BridgeOracleConfig,
    ) -> i128 {
        bridge_oracle::normalize_bridged_price(&env, raw_price, target_decimals, &config)
    }

    // =========================================================================
    // #285 — Ecosystem Metadata Registration
    // =========================================================================

    /// Registers the oracle contract in the Stellar ecosystem metadata registry. Admin-only.
    pub fn metadata_register(env: Env, metadata: EcosystemMetadata) {
        ecosystem_metadata::register_ecosystem_metadata(&env, metadata);
    }

    /// Updates the ecosystem metadata. Admin-only.
    pub fn metadata_update(env: Env, metadata: EcosystemMetadata) {
        ecosystem_metadata::update_ecosystem_metadata(&env, metadata);
    }

    /// Returns the ecosystem metadata, or `None`.
    pub fn metadata_get(env: Env) -> Option<EcosystemMetadata> {
        ecosystem_metadata::get_ecosystem_metadata(&env)
    }

    /// Registers a price feed in the ecosystem metadata directory. Admin-only.
    pub fn metadata_register_feed(env: Env, feed: FeedMetadata) {
        ecosystem_metadata::register_feed_metadata(&env, feed);
    }

    /// Returns all registered feed metadata.
    pub fn metadata_list_feeds(env: Env) -> Vec<FeedMetadata> {
        ecosystem_metadata::list_feed_metadata(&env)
    }

    /// Returns feed metadata for a specific asset, or `None`.
    pub fn metadata_get_feed(env: Env, asset: Address) -> Option<FeedMetadata> {
        ecosystem_metadata::get_feed_metadata(&env, asset)
    }

    // --- Canonical cross-chain asset registry ---

    /// Registers a canonical mapping from `stellar_asset` to its representation
    /// on a foreign `chain`. Admin-only. See [`crate::asset_registry`].
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::AssetNotRegistered`] — `stellar_asset` is not registered.
    /// * [`ErrorCode::ForeignAssetAlreadyMapped`] — a mapping already exists.
    pub fn register_foreign_asset_mapping(
        env: Env,
        stellar_asset: Address,
        chain: String,
        foreign_address: BytesN<32>,
        decimals: u32,
    ) {
        asset_registry::register_foreign_asset_mapping(
            &env,
            stellar_asset,
            chain,
            foreign_address,
            decimals,
        );
    }

    /// Updates an existing foreign asset mapping's decimals and enabled flag. Admin-only.
    pub fn update_foreign_asset_mapping(
        env: Env,
        chain: String,
        foreign_address: BytesN<32>,
        decimals: u32,
        enabled: bool,
    ) {
        asset_registry::update_foreign_asset_mapping(
            &env,
            chain,
            foreign_address,
            decimals,
            enabled,
        );
    }

    /// Removes a foreign asset mapping. Admin-only.
    pub fn remove_foreign_asset_mapping(env: Env, chain: String, foreign_address: BytesN<32>) {
        asset_registry::remove_foreign_asset_mapping(&env, chain, foreign_address);
    }

    /// Returns the mapping for `(chain, foreign_address)`, if any.
    pub fn get_foreign_asset_mapping(
        env: Env,
        chain: String,
        foreign_address: BytesN<32>,
    ) -> Option<ForeignAssetMapping> {
        asset_registry::get_foreign_asset_mapping(&env, chain, foreign_address)
    }

    /// Returns every foreign-chain mapping registered for `asset`.
    pub fn get_foreign_mappings_for_asset(env: Env, asset: Address) -> Vec<ForeignAssetMapping> {
        asset_registry::get_foreign_mappings_for_asset(&env, asset)
    }

    // --- #226: Cross-chain reference-price verification ---

    /// Returns the most recent recorded cross-chain reference price for `asset`
    /// from `oracle_chain`, if any (includes prices recorded by the Axelar/LayerZero
    /// bridge integrations, not only [`Self::submit_cross_chain_price`]).
    pub fn get_cross_chain_price(
        env: Env,
        asset: Address,
        oracle_chain: Address,
    ) -> Option<CrossChainPriceEntry> {
        cross_chain_verify::get_cross_chain_price(&env, &asset, &oracle_chain)
    }

    // --- Axelar GMP integration ---

    /// Configures the trusted Axelar Gateway contract address. Admin-only.
    pub fn set_axelar_gateway(env: Env, gateway: Address) {
        axelar_gmp::set_axelar_gateway(&env, gateway);
    }

    /// Returns the currently configured Axelar Gateway address, if any.
    pub fn get_axelar_gateway(env: Env) -> Option<Address> {
        axelar_gmp::get_axelar_gateway(&env)
    }

    /// Registers `bridge_source` (an already-registered oracle source) as the
    /// attribution target for GMP messages from `(source_chain, source_address)`.
    /// Admin-only.
    pub fn set_axelar_trusted_source(
        env: Env,
        source_chain: String,
        source_address: String,
        bridge_source: Address,
    ) {
        axelar_gmp::set_axelar_trusted_source(&env, source_chain, source_address, bridge_source);
    }

    /// Revokes a trusted Axelar GMP source. Admin-only.
    pub fn remove_axelar_trusted_source(env: Env, source_chain: String, source_address: String) {
        axelar_gmp::remove_axelar_trusted_source(&env, source_chain, source_address);
    }

    /// Delivers a price update relayed over Axelar GMP. `gateway` must match the
    /// configured trusted Gateway address and authorize this call — satisfied
    /// automatically when the real Axelar Gateway contract invokes this function
    /// directly after its own verifier-set quorum check has approved the message.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AxelarGatewayNotConfigured`] — no Gateway has been configured.
    /// * [`ErrorCode::NotAuthorized`] — `gateway` does not match the configured Gateway.
    /// * [`ErrorCode::AxelarCommandAlreadyExecuted`] — `command_id` was already processed.
    /// * [`ErrorCode::AxelarSourceNotTrusted`] — no bridge source is registered for
    ///   `(source_chain, source_address)`.
    /// * [`ErrorCode::ForeignAssetNotMapped`] — the payload's foreign asset id has no
    ///   registry mapping on `source_chain`.
    pub fn execute_axelar_message(
        env: Env,
        gateway: Address,
        command_id: BytesN<32>,
        source_chain: String,
        source_address: String,
        payload: Bytes,
    ) {
        axelar_gmp::execute_axelar_message(
            &env,
            gateway,
            command_id,
            source_chain,
            source_address,
            payload,
        );
    }

    // --- LayerZero integration ---

    /// Configures the trusted LayerZero Endpoint contract address. Admin-only.
    pub fn set_layerzero_endpoint(env: Env, endpoint: Address) {
        layerzero::set_layerzero_endpoint(&env, endpoint);
    }

    /// Returns the currently configured LayerZero Endpoint address, if any.
    pub fn get_layerzero_endpoint(env: Env) -> Option<Address> {
        layerzero::get_layerzero_endpoint(&env)
    }

    /// Maps a LayerZero source endpoint id onto a canonical registry chain name
    /// (e.g. `30101 -> "ethereum"`). Admin-only.
    pub fn set_lz_chain_name(env: Env, src_eid: u32, chain: String) {
        layerzero::set_lz_chain_name(&env, src_eid, chain);
    }

    /// Registers `bridge_source` (an already-registered oracle source) as the
    /// attribution target for messages from the `(src_eid, sender)` pathway.
    /// Admin-only.
    pub fn set_lz_trusted_remote(
        env: Env,
        src_eid: u32,
        sender: BytesN<32>,
        bridge_source: Address,
    ) {
        layerzero::set_trusted_remote(&env, src_eid, sender, bridge_source);
    }

    /// Revokes a trusted LayerZero remote pathway. Admin-only.
    pub fn remove_lz_trusted_remote(env: Env, src_eid: u32, sender: BytesN<32>) {
        layerzero::remove_trusted_remote(&env, src_eid, sender);
    }

    /// Returns the last accepted inbound nonce for a `(src_eid, sender)` pathway (`0` if none).
    pub fn get_lz_inbound_nonce(env: Env, src_eid: u32, sender: BytesN<32>) -> u64 {
        layerzero::get_inbound_nonce(&env, src_eid, sender)
    }

    /// Delivers a price update via a LayerZero `lzReceive`-style call. `endpoint`
    /// must match the configured trusted Endpoint address and authorize this
    /// call. Nonce ordering is strictly enforced per `(src_eid, sender)` pathway.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::LzEndpointNotConfigured`] — no Endpoint has been configured.
    /// * [`ErrorCode::NotAuthorized`] — `endpoint` does not match the configured Endpoint.
    /// * [`ErrorCode::LzNonceOutOfOrder`] — `nonce` is not exactly one greater than
    ///   the last accepted nonce for this pathway.
    /// * [`ErrorCode::LzRemoteNotTrusted`] — no bridge source is registered for
    ///   `(src_eid, sender)`.
    /// * [`ErrorCode::LzChainNameNotConfigured`] — `src_eid` has no registry chain name.
    /// * [`ErrorCode::ForeignAssetNotMapped`] — the payload's foreign asset id has no
    ///   registry mapping on that chain.
    pub fn lz_receive(
        env: Env,
        endpoint: Address,
        src_eid: u32,
        sender: BytesN<32>,
        nonce: u64,
        guid: BytesN<32>,
        message: Bytes,
    ) {
        layerzero::lz_receive(&env, endpoint, src_eid, sender, nonce, guid, message);
    }

    // =====================================================================
    // Introspection & registry listings
    // =====================================================================

    /// Returns the current administrator address.
    pub fn get_admin(env: Env) -> Address {
        crate::storage::get_admin(&env)
    }

    /// Returns the minimum number of sources required to publish an aggregate.
    pub fn get_min_sources(env: Env) -> u32 {
        admin::get_min_sources_required(&env)
    }

    /// Updates the maximum number of price-history entries retained per asset.
    ///
    /// Admin only.
    pub fn set_max_history(env: Env, new_max: u32) {
        admin::set_max_history_length(&env, new_max);
    }

    /// Returns every registered oracle source, in registration order.
    pub fn list_sources(env: Env) -> Vec<Address> {
        storage::read_oracle_sources(&env).sources
    }

    /// Returns every registered asset, in registration order (up to 100 assets).
    ///
    /// Returns [`ErrorCode::RecordsLimitExceeded`] when the registry is larger;
    /// use [`assets_paginated`](Self::assets_paginated) instead.
    pub fn list_assets(env: Env) -> Vec<Address> {
        let registered = read_registered_assets(&env);
        if registered.len() > assets::MAX_ASSET_QUERY_SIZE {
            panic_with_error!(&env, ErrorCode::RecordsLimitExceeded);
        }
        registered
    }

    /// Returns a page of historical price entries for `asset`, starting at
    /// `cursor` (pass `0` for the beginning) and returning at most `limit`
    /// entries in ascending ledger order.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::InvalidPageSize`] — `limit` is `0` or exceeds the maximum page size.
    pub fn get_price_history(
        env: Env,
        asset: Address,
        cursor: u32,
        limit: u32,
    ) -> Vec<PriceHistoryEntry> {
        let (entries, _next_cursor) =
            history::get_historical_prices_paginated(&env, asset, cursor, limit);
        entries
    }

    /// Returns whether `source` is currently live for `asset` — on schedule and
    /// within the configured heartbeat interval.
    pub fn check_source_liveness(env: Env, source: Address, asset: Address) -> bool {
        sources::check_source_liveness(&env, source, asset)
    }

    /// Returns the most recent subscription payment recorded for `consumer`.
    pub fn get_subscription_payment(env: Env, consumer: Address) -> Option<SubscriptionPayment> {
        subscription::get_subscription_payment(&env, consumer)
    }

    // =====================================================================
    // #295 — Batch storage reads
    // =====================================================================

    /// Reads several storage keys in a single call, which is significantly
    /// cheaper than N individual getters when N > 1.
    pub fn get_storage_batch(
        env: Env,
        requests: Vec<StorageBatchRequest>,
    ) -> Vec<StorageBatchResult> {
        crate::input_validation::validate_list_len(
            &env,
            "get_storage_batch",
            "requests",
            requests.len(),
        );
        batch_storage::get_storage_batch(&env, requests)
    }

    // =====================================================================
    // #296 — Contribution quality scoring
    // =====================================================================

    /// Returns the contribution-quality record for a `(source, asset)` pair.
    ///
    /// Returns `None` when no rounds have been scored for the pair yet.
    pub fn get_contribution_quality(
        env: Env,
        source: Address,
        asset: Address,
    ) -> Option<ContribQualityRecord> {
        contribution_quality::get_contribution_quality(&env, source, asset)
    }

    /// Sets the scoring window (number of historical rounds in the moving
    /// average).
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::InvalidConfiguration`] — window is outside the allowed range.
    pub fn set_scoring_window(env: Env, window: u32) {
        contribution_quality::set_scoring_window(&env, window);
    }

    /// Returns the configured contribution-quality scoring window.
    pub fn get_scoring_window(env: Env) -> u32 {
        contribution_quality::get_scoring_window(&env)
    }

    // =====================================================================
    // #297 — Price update callbacks
    // =====================================================================

    /// Registers `consumer`'s callback contract for price updates on `asset`.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::TooManyCallbacks`] — the per-asset callback limit has been
    ///   reached and the consumer is not already registered.
    pub fn register_price_callback(
        env: Env,
        consumer: Address,
        asset: Address,
        callback_contract: Address,
        method: Symbol,
    ) {
        price_callback::register_price_callback(&env, consumer, asset, callback_contract, method);
    }

    /// Removes `consumer`'s callback registration for `asset`.
    pub fn unregister_price_callback(env: Env, consumer: Address, asset: Address) {
        price_callback::unregister_price_callback(&env, consumer, asset);
    }

    /// Lists all active callback registrations for `asset`.
    pub fn get_price_callbacks(env: Env, asset: Address) -> Vec<CallbackRegistration> {
        price_callback::get_price_callbacks(&env, asset)
    }

    // =====================================================================
    // #298 — External price proofs
    // =====================================================================

    /// Submits a price backed by an external (CEX/DEX) proof.
    ///
    /// The `source` must authorize this call; the proof must satisfy the asset's
    /// configured [`AssetProofRequirement`].
    pub fn submit_price_with_external_proof(
        env: Env,
        source: Address,
        asset: Address,
        price: i128,
        timestamp: u64,
        proof: PriceProof,
    ) {
        price_proof::submit_price_with_external_proof(&env, source, asset, price, timestamp, proof);
    }

    /// Sets the external-proof requirement for `asset`.
    ///
    /// Admin only.
    pub fn set_asset_proof_requirement(
        env: Env,
        asset: Address,
        requirement: AssetProofRequirement,
    ) {
        price_proof::set_asset_proof_requirement(&env, asset, requirement);
    }

    /// Returns the external-proof requirement configured for `asset`.
    pub fn get_asset_proof_requirement(env: Env, asset: Address) -> AssetProofRequirement {
        price_proof::get_asset_proof_requirement(&env, asset)
    }

    /// Returns the most recent proof stored for a `(asset, source)` pair.
    pub fn get_submission_proof(env: Env, asset: Address, source: Address) -> Option<PriceProof> {
        price_proof::get_submission_proof(&env, asset, source)
    }

    // =====================================================================
    // Dependency-aware operation scheduling
    // =====================================================================

    /// Registers an operation that may only run once every id in `depends_on`
    /// has completed.
    pub fn create_operation(env: Env, op_id: String, depends_on: Vec<String>) {
        crate::storage::get_admin(&env).require_auth();
        operations::create_operation(&env, op_id, depends_on);
    }

    /// Executes a dependency-scheduled operation once all of its dependencies
    /// have executed.
    ///
    /// Named distinctly from the timelock's `execute_operation`, which is keyed
    /// by a numeric operation id.
    ///
    /// # Errors
    ///
    /// * [`ErrorCode::OperationNotFound`] — no operation named `op_id` exists.
    /// * [`ErrorCode::DependencyNotMet`] — a dependency has not executed yet.
    /// * [`ErrorCode::InvalidOperationState`] — the operation is not pending.
    pub fn execute_dependent_operation(env: Env, op_id: String) {
        crate::storage::get_admin(&env).require_auth();
        operations::execute_operation(&env, op_id);
    }

    /// Cancels a dependency-scheduled operation, cascading to its dependents.
    pub fn cancel_dependent_operation(env: Env, op_id: String) {
        crate::storage::get_admin(&env).require_auth();
        operations::cancel_operation(&env, op_id);
    }

    /// Returns the ids of the operations that `op_id` depends on.
    pub fn get_operation_dependencies(env: Env, op_id: String) -> Vec<String> {
        operations::get_operation_dependencies(&env, op_id)
    }

    /// Returns the current status of the operation registered as `op_id`.
    pub fn get_operation_status(env: Env, op_id: String) -> OperationStatus {
        operations::get_operation_status(&env, op_id)
    }

    // =====================================================================
    // TTL batching
    // =====================================================================

    /// Extends the TTL of up to `num_entries` history entries for `asset`.
    ///
    /// Returns the number of entries whose TTL was extended.
    pub fn extend_asset_ttl(env: Env, asset: Address, num_entries: u32) -> u32 {
        ttl_batching::extend_asset_ttl(&env, asset, num_entries)
    }

    // =====================================================================
    // Cross-contract governance delegation
    // =====================================================================

    /// Delegates governance to `governor`.
    ///
    /// Admin only. Registering a governor grants it no power on its own: each
    /// operation must additionally be allow-listed with
    /// [`allow_governor_op`](Self::allow_governor_op).
    pub fn set_external_governor(env: Env, governor: Address) {
        external_governance::set_external_governor(&env, governor);
    }

    /// Returns the currently delegated governor, or the admin when no delegation
    /// is active.
    pub fn get_external_governor(env: Env) -> Address {
        external_governance::get_external_governor(&env)
    }

    /// Revokes the current governance delegation.
    ///
    /// Admin only.
    pub fn clear_external_governor(env: Env) {
        external_governance::clear_external_governor(&env);
    }

    /// Allow-lists a governance operation for the external governor.
    ///
    /// Admin only.
    pub fn allow_governor_op(env: Env, operation: String) {
        external_governance::allow_governor_op(&env, operation);
    }

    /// Removes a governance operation from the governor's allow-list.
    ///
    /// Admin only.
    pub fn disallow_governor_op(env: Env, operation: String) {
        external_governance::disallow_governor_op(&env, operation);
    }

    /// Returns whether the external governor may perform `operation`.
    pub fn is_governor_op_allowed(env: Env, operation: String) -> bool {
        external_governance::is_governor_op_allowed(&env, operation)
    }

    /// Revokes every governor operation grant (new authorization epoch).
    ///
    /// Admin only. Call after the external governor contract is upgraded.
    pub fn reauthorize_governor(env: Env) {
        external_governance::reauthorize_governor(&env);
    }

    /// Returns the current governor authorization epoch.
    pub fn get_governor_epoch(env: Env) -> u32 {
        external_governance::get_governor_epoch(&env)
    }

    // ── Per-asset aggregation policy ─────────────────────────────────────────

    /// Sets (or clears with `None`) an asset's aggregation policy override. Admin only.
    ///
    /// # Errors
    /// * [`ErrorCode::InvalidConfiguration`] — a field is out of bounds.
    pub fn set_asset_policy(env: Env, asset: Address, policy: Option<PolicyOverride>) {
        policy::set_asset_policy(&env, asset, policy);
    }

    /// Sets (or clears with `None`) an asset class's policy override. Admin only.
    pub fn set_class_policy(env: Env, class: u32, policy: Option<PolicyOverride>) {
        policy::set_class_policy(&env, class, policy);
    }

    /// Assigns an asset to a class (or unassigns with `None`). Admin only.
    pub fn set_asset_class(env: Env, asset: Address, class: Option<u32>) {
        policy::set_asset_class(&env, asset, class);
    }

    /// Returns the effective policy of an asset and the layer supplying each field
    /// (0 = global, 1 = class, 2 = asset).
    pub fn get_effective_policy(env: Env, asset: Address) -> EffectivePolicy {
        policy::effective_policy(&env, &asset)
    }

    /// Returns the raw per-asset override, if one is set.
    pub fn get_asset_policy(env: Env, asset: Address) -> Option<PolicyOverride> {
        policy::get_asset_policy(&env, &asset)
    }

    // ── Freshness-weighted median ────────────────────────────────────────────

    /// Configures an asset's freshness weighting curve. Admin only.
    pub fn set_freshness_curve(env: Env, asset: Address, window_secs: u64, min_weight: u32) {
        freshness_weight::set_curve(&env, asset, window_secs, min_weight);
    }

    /// Returns an asset's freshness weighting curve (default when unset).
    pub fn get_freshness_curve(env: Env, asset: Address) -> FreshnessCurve {
        freshness_weight::get_curve(&env, &asset)
    }

    /// Returns raw and freshness-weighted medians with the per-source weights.
    pub fn get_weighted_aggregate(env: Env, asset: Address) -> Option<WeightedAggregate> {
        freshness_weight::get_weighted_aggregate(&env, &asset)
    }

    /// Sets the maximum aggregate influence share of any single source, in
    /// basis points (`1_000..=10_000`, default `5_000`). Admin only (#475).
    pub fn set_influence_cap(env: Env, cap_bps: u32) {
        influence_cap::set_cap_bps(&env, cap_bps);
    }

    /// Returns the per-source influence cap in basis points.
    pub fn get_influence_cap(env: Env) -> u32 {
        influence_cap::get_cap_bps(&env)
    }

    /// Returns the interquartile confidence band of the current submissions
    /// for `asset`, or `None` when there are none (#476).
    pub fn get_confidence_band(env: Env, asset: Address) -> Option<types::ConfidenceBand> {
        confidence_band::get_confidence_band(&env, &asset)
    }

    // ── Robust outlier pre-filtering (#491) ──────────────────────────────────

    // ── Submission-to-aggregate latency analytics (#492) ─────────────────────

    // ── Aggregate provenance (#493) ─────────────────────────────────────────

    // ── Pairwise disagreement index (#494) ──────────────────────────────────

    // ── #483 Aggregate recomputation on source-set change ───────────────────

    /// Removes several oracle sources in one transaction, recomputing the
    /// affected aggregates at the end (#483).
    ///
    /// The result is identical to removing them one at a time: recomputation
    /// is a pure function of the surviving source set.
    pub fn remove_sources(env: Env, sources: soroban_sdk::Vec<Address>) {
        reentrancy::enter(&env);
        crate::input_validation::validate_list_len(
            &env,
            "remove_sources",
            "sources",
            sources.len(),
        );
        sources::remove_sources(&env, sources);
        reentrancy::exit(&env);
    }

    /// Re-derives the aggregate of `asset` from the current source set (#483).
    ///
    /// Permissionless: anyone may trigger a recomputation, but it can only
    /// ever reproduce what the next submission would publish, so it grants no
    /// authority over the value.
    pub fn recompute_asset_price(env: Env, asset: Address) {
        reentrancy::enter(&env);
        prices::recompute_asset(&env, &asset);
        reentrancy::exit(&env);
    }

    /// Returns whether `source` is currently excluded from aggregation
    /// because it is marked inactive or disqualified (#483).
    pub fn is_source_excluded(env: Env, source: Address) -> bool {
        recompute::is_excluded(&env, &source)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #712 — Historical query completeness watermark
    // ─────────────────────────────────────────────────────────────────────────

    /// Returns the completeness watermark for an asset's historical price data.
    ///
    /// The watermark is the highest ledger sequence number through which
    /// historical data is **complete and contiguous**. No gaps exist in the
    /// range `[first_ledger, watermark_ledger]`.
    ///
    /// A gap in the recorded history index (from TTL expiry, pruning, or missed
    /// submissions) prevents the watermark from advancing past the start of
    /// that gap. Consumers SHOULD NOT query ledgers above `watermark_ledger`
    /// without explicitly checking whether a snapshot exists.
    ///
    /// Returns `None` if no history has ever been recorded for the asset.
    ///
    /// See `docs/history-completeness-watermark.md` for full semantics.
    pub fn get_history_watermark(env: Env, asset: Address) -> Option<types::CompletenessWatermark> {
        crate::storage::check_registered_asset(&env, &asset);
        watermark::get_watermark(&env, &asset)
    }

    /// Recomputes and stores the completeness watermark for an asset.
    ///
    /// This function is called automatically after every successful price
    /// aggregation (via `prices.rs`). Operators may call it manually to
    /// refresh the watermark after a storage migration or TTL extension sweep.
    ///
    /// Returns the updated watermark.
    ///
    /// # Errors
    ///
    /// [`ErrorCode::AssetNotRegistered`] — if `asset` is not registered.
    pub fn refresh_history_watermark(env: Env, asset: Address) -> types::CompletenessWatermark {
        crate::storage::check_registered_asset(&env, &asset);
        watermark::advance_watermark(&env, &asset)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #713 — Consumer-visible uncertainty and confidence semantics
    // ─────────────────────────────────────────────────────────────────────────

    /// Returns the spread indicator for an asset's current aggregate price.
    ///
    /// The spread indicator quantifies the **statistical dispersion** of the
    /// contributing oracle source prices. A tight spread means sources agree;
    /// a wide spread means notable divergence.
    ///
    /// ## Important: this is NOT a probability
    ///
    /// `relative_spread_bps` measures how much sources disagree with each other
    /// (the IQR relative to the median), not the probability that the published
    /// price is within any particular tolerance of a true value. Sources can
    /// agree on an incorrect price; a tight spread is evidence of consensus,
    /// not correctness.
    ///
    /// ## Interpretation
    ///
    /// | `spread_interpretation` | Suggested action |
    /// |---|---|
    /// | `Tight` (< 50 bps) | Use aggregate directly. |
    /// | `Normal` (50–200 bps) | Use with standard risk margins. |
    /// | `Wide` (200–500 bps) | Widen safety margins; consider secondary validation. |
    /// | `VeryWide` (> 500 bps or `low_confidence`) | Treat as indicative; avoid risk-sensitive ops. |
    ///
    /// Returns `None` if no aggregation has been performed for this asset yet.
    ///
    /// See `docs/spread-indicator.md` for full semantics and limits.
    pub fn get_spread_indicator(env: Env, asset: Address) -> Option<types::SpreadIndicator> {
        crate::storage::check_registered_asset(&env, &asset);
        spread_indicator::get_spread_indicator(&env, &asset)
    }

    // ─────────────────────────────────────────────────────────────────────────
    // #714 — Data retention and correction trace policy
    // ─────────────────────────────────────────────────────────────────────────

    /// Returns the current data retention policy.
    ///
    /// The policy defines minimum retention windows (in ledgers) for each
    /// category of oracle data:
    ///
    /// - **`history_ledgers`** — price-history snapshots
    /// - **`audit_ledgers`** — audit log entries (including rejected submissions)
    /// - **`correction_ledgers`** — price-correction revision chains
    ///
    /// If no explicit policy has been set, returns the default policy.
    ///
    /// ## Guarantees
    ///
    /// - `audit_ledgers >= history_ledgers` — audit records outlive history.
    /// - `correction_ledgers >= history_ledgers` — correction traces outlive
    ///   the history entries they replaced.
    ///
    /// See `docs/data-retention-policy.md` for the full policy rationale.
    pub fn get_retention_policy(env: Env) -> types::DataRetentionPolicy {
        retention_policy::get_retention_policy(&env)
    }

    /// Sets the data retention policy. Admin-only.
    ///
    /// # Validation
    ///
    /// - All windows must be >= 1 ledger.
    /// - `audit_ledgers >= history_ledgers`
    /// - `correction_ledgers >= history_ledgers`
    ///
    /// Violating any of these causes [`ErrorCode::InvalidConfiguration`].
    ///
    /// After setting a new policy, call `apply_retention_policy` to extend
    /// TTLs of existing records to meet the new minimum windows.
    ///
    /// # Errors
    ///
    /// - [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// - [`ErrorCode::InvalidConfiguration`] — policy parameters are invalid.
    pub fn set_retention_policy(env: Env, policy: types::DataRetentionPolicy) {
        let admin = crate::storage::get_admin(&env);
        admin.require_auth();
        retention_policy::set_retention_policy(&env, policy);
        crate::events::emit_admin_action(
            &env,
            soroban_sdk::symbol_short!("ret_pol"),
            admin,
            soroban_sdk::Bytes::new(&env),
        );
    }

    /// Extends TTLs of existing audit log entries to satisfy the current
    /// retention policy. Admin-only.
    ///
    /// `max_entries` caps the number of entries swept in a single call to
    /// avoid exceeding the invocation budget. Call repeatedly to sweep large
    /// logs.
    ///
    /// Returns the count of entries whose TTLs were extended.
    ///
    /// # Errors
    ///
    /// [`ErrorCode::NotAuthorized`] — caller is not the admin.
    pub fn apply_retention_policy(env: Env, max_entries: u32) -> u32 {
        let admin = crate::storage::get_admin(&env);
        admin.require_auth();
        retention_policy::apply_retention_to_audit_log(&env, max_entries)
    }

    // ── Endpoints restored from git history (dropped by bad merges) ──

    /// Audits the admin audit log for missing, malformed and unlinked
    /// governance events (#659).
    pub fn audit_governance_events(env: Env) -> types::GovernanceAuditReport {
        audit_log::audit_governance_events(&env)
    }

    /// Abandons a stalled round so a fresh one can start, returning the new round.
    pub fn abandon_stalled_round(env: Env, asset: Address) -> u32 {
        consensus_rounds::abandon_stalled_round(&env, asset)
    }

    /// Declares a consistency relation for `asset` (#488).
    ///
    /// Admin only. Validated on write: the tolerance must be in
    /// `1..=10000` bps, a peg ratio must have a positive numerator and
    /// non-zero denominator, and a triangular cross must name three distinct
    /// registered assets.
    pub fn add_sanity_relation(env: Env, asset: Address, relation: types::SanityRelation) {
        sanity_lattice::add_relation(&env, asset, relation);
    }

    /// Records a second party's approval of a pending downgrade. `approver` must
    /// authorize the call and must not be the proposing admin.
    pub fn approve_storage_tier_downgrade(env: Env, asset: Address, approver: Address) {
        storage_tier::approve_storage_tier_downgrade(&env, asset, approver);
    }

    /// Issues a single-use authorization to renew one specific period.
    /// `consumer` must authorize the call.
    pub fn authorize_renewal(env: Env, consumer: Address, period_id: u64, nonce: u64) {
        auto_renewal::authorize_renewal(&env, consumer, period_id, nonce);
    }

    /// Manually clears the breaker. Admin only, and never blocked by the
    /// automatic re-arm logic.
    pub fn clear_breaker(env: Env, asset: Address) {
        breaker::clear_breaker(&env, &asset);
    }

    /// Removes the deferral policy for `asset`, restoring the default
    /// publication trigger (#485).
    pub fn clear_deferral_policy(env: Env, asset: Address) {
        deferral::clear_policy(&env, asset);
    }

    /// Lifts a de-peg suspension immediately (#488).
    pub fn clear_depeg(env: Env, asset: Address) {
        sanity_lattice::clear_depeg(&env, asset);
    }

    /// Computes a derived feed of any kind, with full provenance.
    pub fn compute_derived_feed(
        env: Env,
        kind: DerivedFeedKind,
        base: Address,
        quote: Address,
        pivot: Option<Address>,
    ) -> DerivedFeed {
        derived_feeds::compute_derived_feed(&env, kind, base, quote, pivot)
    }

    /// Corrects the published aggregate for `asset` to `new_price` and returns
    /// the index of the new revision (#486).
    ///
    /// Admin-only, and bounded on asset scope, age and count. A non-empty
    /// `reason` is mandatory. The original publication is preserved and the
    /// full chain stays queryable via `get_price_revisions`.
    pub fn correct_price(env: Env, asset: Address, new_price: i128, reason: String) -> u32 {
        reentrancy::enter(&env);
        let index = corrections::correct_price(&env, asset, new_price, reason);
        reentrancy::exit(&env);
        index
    }

    /// Suspends every relation touching `asset` until `until_ledger` (#488).
    ///
    /// For a declared de-peg. The asset itself keeps aggregating, publishing
    /// and serving — only the family checks stop applying.
    pub fn declare_depeg(env: Env, asset: Address, until_ledger: u32, reason: String) {
        crate::input_validation::validate_string(&env, "declare_depeg", "reason", &reason);
        sanity_lattice::declare_depeg(&env, asset, until_ledger, reason);
    }

    /// Revokes a standing auto-renewal authorization. `consumer` must authorize.
    pub fn disable_auto_renewal(env: Env, consumer: Address) {
        auto_renewal::disable_auto_renewal(&env, consumer);
    }

    /// Disables scorecard collection (#490). Retained scorecards stay queryable.
    pub fn disable_scorecards(env: Env) {
        scorecards::disable(&env);
    }

    /// Grants a bounded standing authorization for the contract to renew a
    /// subscription by pulling tokens. `consumer` must authorize the call.
    pub fn enable_auto_renewal(
        env: Env,
        consumer: Address,
        token: Address,
        plan_duration: u32,
        max_amount_per_period: i128,
        periods_authorized: u32,
    ) {
        auto_renewal::enable_auto_renewal(
            &env,
            consumer,
            token,
            plan_duration,
            max_amount_per_period,
            periods_authorized,
        );
    }

    /// Enables collection of per-source accuracy scorecards (#490). Off by
    /// default, so the publication path pays nothing until asked.
    pub fn enable_scorecards(env: Env) {
        scorecards::enable(&env);
    }

    /// Evaluates the automatic re-arm condition for an open breaker. Returns
    /// `true` when it re-armed. Emits a re-arm *attempt* event on every
    /// evaluation, so held and re-armed are distinguishable from the stream.
    ///
    /// Re-arm needs a settled price streak *and* recorded source recovery
    /// (see [`Self::record_breaker_source_recovery`]). Once the breaker has been
    /// open past its escalation bound, automatic re-arm stops: the call returns
    /// `false`, records the escalation and emits `BreakerEscalatedEvent`, and
    /// only an operator `clear_breaker` can close it.
    pub fn evaluate_breaker_rearm(env: Env, asset: Address, deviation_bps: u32) -> bool {
        breaker::evaluate_rearm(&env, &asset, deviation_bps)
    }

    /// Records that the feed for `asset` has recovered since the breaker
    /// tripped. Admin only.
    ///
    /// This is the source-recovery half of the re-arm evidence (#623); it does
    /// not re-arm the breaker by itself. Submissions are refused while the
    /// breaker is open, so the evidence has to come from an operator who has
    /// verified the feed off-chain.
    pub fn record_breaker_source_recovery(env: Env, asset: Address) {
        crate::storage::get_admin(&env).require_auth();
        crate::storage::check_registered_asset(&env, &asset);
        breaker::record_source_recovery(&env, &asset);
    }

    /// Executes a fully approved, matured downgrade request. Admin only.
    pub fn execute_storage_tier_downgrade(env: Env, asset: Address) {
        storage_tier::execute_storage_tier_downgrade(&env, asset);
    }

    /// Finalizes a price once `required_rounds` consecutive, independent rounds
    /// have agreed. Panics with [`ErrorCode::NoData`] when they have not.
    pub fn finalize_confirmation(env: Env, asset: Address) -> ConfirmedPrice {
        consensus_rounds::finalize_confirmation(&env, asset)
    }

    /// Returns the adaptive-quorum configuration.
    pub fn get_adaptive_quorum_config(env: Env) -> VolatilityBuckets {
        adaptive_quorum::get_adaptive_quorum_config(&env)
    }

    /// Returns the tier assigned to `asset`, if any (#487).
    pub fn get_asset_risk_tier(env: Env, asset: Address) -> Option<RiskTier> {
        risk_tier::get_tier(&env, &asset)
    }

    /// Returns the storage tier an asset's price history is written to.
    pub fn get_asset_storage_tier(env: Env, asset: Address) -> HistoryStorageTier {
        storage_tier::get_asset_storage_tier(&env, &asset)
    }

    /// Returns a consumer's standing auto-renewal authorization, if any.
    pub fn get_auto_renewal_record(env: Env, consumer: Address) -> Option<AutoRenewRecord> {
        auto_renewal::get_auto_renewal_record(&env, &consumer)
    }

    /// Returns a basket's stored configuration.
    pub fn get_basket(env: Env, basket: Address) -> BasketConfig {
        basket::get_basket(&env, &basket)
    }

    /// Returns a basket's ordered constituent list with each leg's weight.
    pub fn get_basket_composition(env: Env, basket: Address) -> Vec<BasketConstituent> {
        basket::get_basket_composition(&env, &basket)
    }

    /// Returns one constituent's weight and additive share of the index.
    pub fn get_basket_contribution(env: Env, basket: Address, index: u32) -> BasketContribution {
        basket::get_basket_contribution(&env, &basket, index)
    }

    /// Computes a basket's index value, with per-constituent contributions and
    /// an explicit degraded flag.
    pub fn get_basket_value(env: Env, basket: Address) -> BasketValue {
        basket::get_basket_value(&env, &basket)
    }

    /// Returns an asset's breaker policy.
    pub fn get_breaker_policy(env: Env, asset: Address) -> BreakerPolicy {
        breaker::get_breaker_policy(&env, &asset)
    }

    /// Returns an asset's breaker state, including the settle streak, the
    /// open duration and whether it has escalated.
    pub fn get_breaker_status(env: Env, asset: Address) -> BreakerStatus {
        breaker::get_breaker_status(&env, &asset)
    }

    /// Returns the most recently confirmed price for an asset, if any.
    pub fn get_confirmed_price(env: Env, asset: Address) -> Option<ConfirmedPrice> {
        consensus_rounds::get_confirmed_price(&env, &asset)
    }

    /// Returns the number of corrections applied to `asset` (#486).
    pub fn get_correction_count(env: Env, asset: Address) -> u32 {
        corrections::correction_count(&env, &asset)
    }

    /// Returns the global default freshness window, in seconds (#489).
    pub fn get_default_freshness_window(env: Env) -> u64 {
        freshness_quorum::default_window(&env)
    }

    /// Returns the deferral policy for `asset`, if any (#485).
    pub fn get_deferral_policy(env: Env, asset: Address) -> Option<types::DeferralPolicy> {
        deferral::get_policy(&env, &asset)
    }

    /// Returns the quorum the asset's current regime implies.
    pub fn get_effective_quorum(env: Env, asset: Address) -> u32 {
        adaptive_quorum::effective_quorum(&env, &asset)
    }

    /// Returns a source's lifetime equivocation count for an asset.
    pub fn get_equivocation_count(env: Env, source: Address, asset: Address) -> u32 {
        consensus_rounds::get_equivocation_count(&env, &source, &asset)
    }

    /// Returns the freshness-filter outcome of the most recent aggregation of
    /// `asset` (#489): how many submissions were fresh, how many were excluded
    /// as stale, the quorum they were measured against and which window
    /// applied. `None` until the asset has been through a gated pass.
    pub fn get_freshness_status(env: Env, asset: Address) -> Option<types::FreshnessStatus> {
        freshness_quorum::get_status(&env, &asset)
    }

    /// Returns the inverse feed `1 / asset`.
    pub fn get_inverse_feed(env: Env, asset: Address) -> DerivedFeed {
        derived_feeds::get_inverse_feed(&env, asset)
    }

    /// Returns the first-ever published value for `asset`, which corrections
    /// never overwrite (#486).
    pub fn get_original_price(env: Env, asset: Address) -> Option<i128> {
        corrections::get_original_price(&env, &asset)
    }

    /// Returns the last bound decision for `asset` — raw value, published
    /// value, `clamped` / `rejected` flags and the reason code (#484).
    ///
    /// Consumers must read this whenever they publish or use an aggregate for
    /// an asset with bounds configured; see `docs/price-bounds-tiers.md`.
    pub fn get_price_bound_status(env: Env, asset: Address) -> Option<types::BoundStatus> {
        price_bounds::get_status(&env, &asset)
    }

    /// Returns the soft/hard bounds configured for `asset`, if any (#484).
    pub fn get_price_bounds_tier(env: Env, asset: Address) -> Option<types::BoundsTier> {
        price_bounds::get_bounds(&env, &asset)
    }

    /// Clears the soft/hard bounds for `asset` (#484).
    pub fn clear_price_bounds_tier(env: Env, asset: Address) {
        price_bounds::clear_bounds(&env, asset);
    }

    /// Returns revision `index` of `asset`'s chain, or `None` when the chain
    /// is shorter (#486).
    pub fn get_price_revision(
        env: Env,
        asset: Address,
        index: u32,
    ) -> Option<types::PriceRevision> {
        corrections::get_revision(&env, &asset, index)
    }

    /// Returns the full revision chain for `asset`, oldest first (#486).
    pub fn get_price_revisions(env: Env, asset: Address) -> soroban_sdk::Vec<types::PriceRevision> {
        corrections::get_revisions(&env, &asset)
    }

    /// Returns the publication state of `asset` — `Absent`, `Deferred`,
    /// `Published` or `Stale` — together with the missing-source count
    /// (#485). `None` when the asset never opted into deferral.
    pub fn get_publication_status(env: Env, asset: Address) -> Option<types::PublicationStatus> {
        deferral::get_status(&env, &asset)
    }

    /// Returns an asset's current volatility bucket and the quorum it selects.
    pub fn get_quorum_regime(env: Env, asset: Address) -> QuorumRegime {
        adaptive_quorum::get_regime(&env, &asset)
    }

    /// Returns the pairwise ratio feed `base / quote`.
    pub fn get_ratio_feed(env: Env, base: Address, quote: Address) -> DerivedFeed {
        derived_feeds::get_ratio_feed(&env, base, quote)
    }

    /// Returns the assets whose aggregates a change to `source` would
    /// re-derive (#483).
    pub fn get_recompute_affected_assets(env: Env, source: Address) -> soroban_sdk::Vec<Address> {
        recompute::affected_assets(&env, &source)
    }

    /// Returns the single-use renewal authorization for a period, if any.
    pub fn get_renewal_authorization(
        env: Env,
        consumer: Address,
        period_id: u64,
    ) -> Option<RenewalAuthorization> {
        auto_renewal::get_renewal_authorization(&env, &consumer, period_id)
    }

    /// Returns `asset`'s tier together with the parameters it resolves to after
    /// the documented per-asset overrides (#487). `None` when unassigned.
    pub fn get_resolved_asset_tier(env: Env, asset: Address) -> Option<ResolvedTier> {
        let key = DataKey::AssetPolicy(asset.clone());
        let over: PolicyOverride = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(PolicyOverride {
                method: None,
                min_sources: None,
                freshness_secs: None,
                max_deviation_bps: None,
            });
        risk_tier::resolve(&env, &asset, &over)
    }

    /// Returns the fixed parameters of every tier, indexed by discriminant
    /// (#487). The set is closed, so this is a complete view of the presets.
    pub fn get_risk_tier_params(env: Env) -> soroban_sdk::Vec<TierParams> {
        let mut out = soroban_sdk::Vec::new(&env);
        for p in risk_tier::TIER_PARAMS.iter() {
            out.push_back(*p);
        }
        out
    }

    /// Returns an asset's round configuration (default: single-round, disabled).
    pub fn get_round_config(env: Env, asset: Address) -> RoundConfig {
        consensus_rounds::get_round_config(&env, &asset)
    }

    /// Returns the quorum frozen for a round, if one was pinned.
    pub fn get_round_quorum(env: Env, asset: Address, round: u32) -> Option<RoundQuorum> {
        adaptive_quorum::get_round_quorum(&env, &asset, round)
    }

    /// Returns the current round's status, including its liveness deadline.
    pub fn get_round_status(env: Env, asset: Address) -> RoundStatus {
        consensus_rounds::get_round_status(&env, &asset)
    }

    /// Returns the tally recorded for a round that reached quorum, if any.
    pub fn get_round_tally(env: Env, asset: Address, round: u32) -> Option<RoundTally> {
        consensus_rounds::get_round_tally(&env, &asset, round)
    }

    /// Returns the assets reachable from `asset` through declared relations
    /// (#488). Terminates on cycles: a visited asset is never expanded twice
    /// and the total is capped.
    pub fn get_sanity_peers(env: Env, asset: Address) -> soroban_sdk::Vec<Address> {
        sanity_lattice::reachable(&env, &asset)
    }

    /// Returns the relations declared on `asset` (#488).
    pub fn get_sanity_relations(
        env: Env,
        asset: Address,
    ) -> soroban_sdk::Vec<types::SanityRelation> {
        sanity_lattice::get_relations(&env, &asset)
    }

    /// Returns the last sanity-check outcome for `asset` (#488).
    pub fn get_sanity_status(env: Env, asset: Address) -> Option<types::SanityStatus> {
        sanity_lattice::get_status(&env, &asset)
    }

    /// Returns the active scorecard configuration (#490).
    pub fn get_scorecard_config(env: Env) -> types::ScorecardConfig {
        scorecards::config(&env)
    }

    /// Returns the 0–10000 (bps) accuracy score for `source`, with the
    /// documented floor applied (#490). `0` while the source is cold-start.
    pub fn get_source_accuracy_score(env: Env, source: Address) -> u32 {
        scorecards::accuracy_score(&env, &source)
    }

    /// Returns `source`'s rolling accuracy scorecard (#490). A source with too
    /// little history is reported `cold_start` rather than scored as poor.
    pub fn get_source_scorecard(env: Env, source: Address) -> types::SourceScorecard {
        scorecards::get_scorecard(&env, &source)
    }

    /// Returns the retained winsorized samples backing `source`'s windows,
    /// oldest first (#490). These are exactly the values carried by
    /// `SourceScorecardUpdatedEvent`, so the windows are reconstructible
    /// off-chain from the event stream.
    pub fn get_source_scorecard_samples(env: Env, source: Address) -> soroban_sdk::Vec<u32> {
        scorecards::samples(&env, &source)
    }

    /// Returns the discoverable retention guarantee for an asset's history tier.
    pub fn get_storage_tier_info(env: Env, asset: Address) -> StorageTierInfo {
        storage_tier::get_storage_tier_info(&env, &asset)
    }

    /// Reads one history entry strictly from the asset's configured tier.
    ///
    /// Returns `None` when the entry is absent — including when a temporary-tier
    /// entry has expired — and never falls back to the other tier, so a missing
    /// entry can never be mistaken for a differently-stored one.
    pub fn get_tiered_historical_price(
        env: Env,
        asset: Address,
        ledger: u32,
    ) -> Option<PriceHistoryEntry> {
        storage_tier::read_history_entry(&env, &asset, ledger)
    }

    /// Returns the triangulated cross-rate `(base / pivot) * (pivot / quote)`.
    pub fn get_triangulated_feed(
        env: Env,
        base: Address,
        pivot: Address,
        quote: Address,
    ) -> DerivedFeed {
        derived_feeds::get_triangulated_feed(&env, base, pivot, quote)
    }

    /// Returns `true` when `asset` has a valid tier (#487).
    ///
    /// This is the fail-closed predicate: `false` means the asset is
    /// unconfigured and publishes nothing, not that it falls back to defaults.
    pub fn has_asset_risk_tier(env: Env, asset: Address) -> bool {
        risk_tier::require_tier(&env, &asset)
    }

    /// Reports whether a history entry exists in the asset's configured tier.
    pub fn has_tiered_historical_price(env: Env, asset: Address, ledger: u32) -> bool {
        storage_tier::read_history_entry(&env, &asset, ledger).is_some()
    }

    /// Returns whether a source is barred from a round for equivocation.
    pub fn is_barred_from_round(env: Env, source: Address, asset: Address, round: u32) -> bool {
        consensus_rounds::is_barred_from_round(&env, &source, &asset, round)
    }

    /// Returns `true` while a de-peg suspension is in force for `asset` (#488).
    pub fn is_depeg_suspended(env: Env, asset: Address) -> bool {
        sanity_lattice::is_suspended(&env, &asset)
    }

    /// Copies an asset's retained history entries into `to_tier`, returning the
    /// number of entries migrated. Admin only.
    pub fn migrate_history_to_tier(env: Env, asset: Address, to_tier: HistoryStorageTier) -> u32 {
        storage_tier::migrate_history_to_tier(&env, asset, to_tier)
    }

    /// Backfills up to `batch` entries of the legacy `AssetRegistered` index
    /// into `AssetRegistryIndex` (#1040). Admin only.
    ///
    /// Read paths no longer write storage, so this explicit migration is the
    /// only place the index is populated from legacy keys. Returns the number
    /// of entries migrated in this call; call repeatedly until it returns `0`.
    pub fn migrate_asset_index(env: Env, batch: u32) -> u32 {
        reentrancy::enter(&env);
        let migrated = asset_registry::migrate_asset_index(&env, batch);
        reentrancy::exit(&env);
        migrated
    }

    /// Records a price observation, updates the volatility estimate and returns
    /// the asset's new regime.
    pub fn observe_volatility(env: Env, asset: Address, price: i128) -> QuorumRegime {
        adaptive_quorum::observe_price(&env, &asset, price)
    }

    /// Freezes the effective quorum for a round. The pinned value is what the
    /// round enforces, regardless of later regime changes.
    pub fn pin_round_quorum(env: Env, asset: Address, round: u32) -> RoundQuorum {
        adaptive_quorum::pin_round_quorum(&env, &asset, round)
    }

    /// Proposes a persistent → temporary downgrade and returns the ledger at
    /// which the approval window closes. Admin only.
    pub fn propose_storage_tier_downgrade(env: Env, asset: Address) -> u32 {
        storage_tier::propose_storage_tier_downgrade(&env, asset)
    }

    /// Re-prices a basket's weights atomically and emits the new vector.
    /// Admin only.
    pub fn rebalance_basket(env: Env, basket: Address, weights: Vec<u32>) {
        crate::input_validation::validate_list_len(
            &env,
            "rebalance_basket",
            "weights",
            weights.len(),
        );
        basket::rebalance_basket(&env, basket, weights);
    }

    /// Removes the relation between `asset` and `peer` of the given kind (#488).
    pub fn remove_sanity_relation(
        env: Env,
        asset: Address,
        peer: Address,
        kind: types::SanityRelationKind,
    ) {
        sanity_lattice::remove_relation(&env, asset, peer, kind);
    }

    /// Durably records an equivocation penalty against a source for one round.
    ///
    /// Permissionless — the evidence is on-chain, so anyone may report. This is
    /// a separate call from `submit_round_vote` because the conflicting
    /// submission panics, and a panicking call rolls back its own writes.
    pub fn report_equivocation(env: Env, source: Address, asset: Address, round: u32) {
        consensus_rounds::report_equivocation(&env, source, asset, round);
    }

    /// Configures the volatility buckets, per-bucket quorums and hysteresis.
    /// Admin only.
    pub fn set_adaptive_quorum_config(env: Env, config: VolatilityBuckets) {
        adaptive_quorum::set_adaptive_quorum_config(&env, config);
    }

    /// Sets an asset's own freshness window, in seconds (#489). `0` clears the
    /// override, returning the asset to the tier/global default.
    pub fn set_asset_freshness_window(env: Env, asset: Address, secs: u64) {
        freshness_quorum::set_asset_window(&env, asset, secs);
    }

    /// Assigns a risk tier to `asset`, or clears it with `None` (#487).
    ///
    /// Admin only. A non-empty `reason` is mandatory and travels with the
    /// `AssetTierChangedEvent`, so every tier move is attributable. The change
    /// is atomic and affects only *future* aggregations: values already
    /// published under the previous tier keep the meaning they had.
    pub fn set_asset_risk_tier(env: Env, asset: Address, tier: Option<RiskTier>, reason: String) {
        crate::input_validation::validate_string(&env, "set_asset_risk_tier", "reason", &reason);
        risk_tier::set_tier(&env, asset, tier, reason);
    }

    /// Admin endpoint selecting the storage tier an asset's price history uses.
    ///
    /// Upgrades (temporary → persistent) apply immediately. Downgrades
    /// (persistent → temporary) are destructive — they let an asset's evidence
    /// trail expire — so they require multi-party approval plus a timelock; see
    /// `propose_storage_tier_downgrade`, `approve_storage_tier_downgrade` and
    /// `execute_storage_tier_downgrade`.
    ///
    /// # Errors
    /// * [`ErrorCode::AssetNotRegistered`] — `asset` is not registered.
    /// * [`ErrorCode::NotAuthorized`] — caller is not the admin.
    /// * [`ErrorCode::StorageTierDowngradeNotReady`] — a downgrade was attempted
    ///   without a matured, fully approved request.
    pub fn set_asset_storage_tier(env: Env, asset: Address, tier: HistoryStorageTier) {
        storage_tier::set_asset_storage_tier(&env, asset, tier);
    }

    /// Creates or replaces a basket's constituent list, weights and policies.
    /// Admin only. Weights are parts per million and must sum to exactly
    /// 1_000_000.
    pub fn set_basket(env: Env, basket: Address, config: BasketConfig) {
        basket::set_basket(&env, basket, config);
    }

    /// Sets the constituent staleness bound. Admin only.
    pub fn set_basket_max_staleness(env: Env, max_staleness_secs: u64) {
        basket::set_basket_max_staleness(&env, max_staleness_secs);
    }

    /// Configures an asset's breaker thresholds, settle window and escalation
    /// bound. Admin only. `clear_bps` must be strictly below `trip_bps`.
    pub fn set_breaker_policy(env: Env, asset: Address, policy: BreakerPolicy) {
        breaker::set_breaker_policy(&env, asset, policy);
    }

    /// Sets the correction limits: which assets may be corrected, how long a
    /// published aggregate stays correctable, and how many corrections an
    /// asset may accumulate (#486). Admin only; clamped to the hard maxima.
    pub fn set_correction_scope(env: Env, scope: corrections::CorrectionScope) {
        corrections::set_correction_scope(&env, scope);
    }

    /// Returns the correction limits currently in force (#486).
    pub fn get_correction_scope(env: Env) -> corrections::CorrectionScope {
        corrections::get_correction_scope(&env)
    }

    /// Sets the global default freshness window, in seconds (#489). `0` clears
    /// it. Windows above `604800` are rejected.
    pub fn set_default_freshness_window(env: Env, secs: u64) {
        freshness_quorum::set_default_window(&env, secs);
    }

    /// Sets the deferral policy for `asset` (#485).
    ///
    /// Bounds: `1 <= quorum <= 64`, `1 <= window_secs <= 86_400` and
    /// `window_secs <= max_defer_secs <= 604_800`. Until `quorum` sources
    /// submit inside the window the asset is explicitly `Deferred`, and past
    /// `max_defer_secs` it becomes `Stale`.
    pub fn set_deferral_policy(env: Env, asset: Address, policy: types::DeferralPolicy) {
        deferral::set_policy(&env, asset, policy);
    }

    /// Pins a canonical base price for an asset, used by the derivation engine
    /// in preference to the live aggregate. Admin only.
    pub fn set_derived_feed_base(env: Env, asset: Address, price: i128, timestamp: u64) {
        derived_feeds::set_derived_feed_base(&env, asset, price, timestamp);
    }

    /// Sets the soft/hard price bounds for `asset` (#484).
    ///
    /// Ordering is validated on write: `0 < hard_min <= soft_min <=
    /// soft_max <= hard_max`. A value outside the soft band is clamped and
    /// flagged; a value outside the hard band is rejected and not published.
    pub fn set_price_bounds_tier(env: Env, asset: Address, tier: types::BoundsTier) {
        price_bounds::set_bounds(&env, asset, tier);
    }

    /// Makes a valid tier mandatory for every registered asset (#487).
    ///
    /// Admin only. Turning this on asserts that every registered asset already
    /// carries a valid tier; if any does not, the call is refused. Once on, an
    /// asset with no valid tier publishes nothing instead of falling back to
    /// the global defaults.
    pub fn set_risk_tier_enforcement(env: Env, enabled: bool) {
        risk_tier::set_enforcement(&env, enabled);
    }

    /// Configures multi-round price confirmation for an asset. Admin only.
    ///
    /// `required_rounds == 1` restores the default single-round behaviour.
    pub fn set_round_config(env: Env, asset: Address, config: RoundConfig) {
        consensus_rounds::set_round_config(&env, asset, config);
    }

    /// Sets the scorecard windows, cold-start threshold, hit tolerance and
    /// per-sample outlier cap (#490). Bounds-checked on write.
    pub fn set_scorecard_config(env: Env, config: types::ScorecardConfig) {
        scorecards::set_config(&env, config);
    }

    /// Opens a new confirmation round and returns its identity. Any keeper may
    /// call this; the round identity is derived from contract state, not input.
    pub fn start_round(env: Env, asset: Address) -> u32 {
        consensus_rounds::start_round(&env, asset)
    }

    /// Submits a source's observation into the asset's current round.
    /// `source` must authorize the call.
    pub fn submit_round_vote(
        env: Env,
        source: Address,
        asset: Address,
        round: u32,
        price: i128,
        timestamp: u64,
    ) {
        consensus_rounds::submit_round_vote(&env, source, asset, round, price, timestamp);
    }

    /// Attempts one renewal on a consumer's behalf. Callable by any keeper and
    /// never panics, so a failed renewal cannot lock a consumer out.
    pub fn try_auto_renew(env: Env, consumer: Address) -> RenewalAttempt {
        auto_renewal::try_auto_renew(&env, consumer)
    }
}

// Test-only hooks used by the governance audit tests (#659). Compiled out of
// the deployed contract.
#[cfg(test)]
#[contractimpl]
impl PriceOracleContract {
    pub fn test_drop_governance_event(env: Env, back: u32) {
        audit_log::tamper::drop_event(&env, back);
    }

    pub fn test_restore_governance_event(env: Env, back: u32) {
        audit_log::tamper::restore_event(&env, back);
    }

    pub fn test_corrupt_governance_event(env: Env, back: u32) {
        audit_log::tamper::corrupt_event(&env, back);
    }

    pub fn test_unlink_governance_event(env: Env, back: u32) {
        audit_log::tamper::unlink_event(&env, back);
    }
}

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod storage_tier_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod auto_renewal_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod consensus_rounds_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod derived_feeds_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod median_determinism_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod basket_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod breaker_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod adaptive_quorum_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod test_helpers;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod test;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod relayer_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod asset_registry_gas_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod heartbeat_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod commit_reveal_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod bft_tests;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod gas_budget_tests;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod load_v2_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod finality_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod chaos_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod gas_amplification_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod correlation_feature_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod did_bridge_metadata_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod alert_rules_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod health_monitoring_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod rate_limiting_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod fee_market_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod lazy_loading_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod batch_writes_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod memory_allocation_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod adaptive_ttl_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod source_diversity_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod reputation_gaming_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod event_integrity_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod invariant_harness_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod aggregation_hardening_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod source_count_benchmark_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod endpoint_budget_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod history_retention_benchmark_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod ledger_burst_capacity_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod asset_lifecycle_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod event_schema_snapshot;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod interleaving_determinism_tests;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod sep40_conformance_tests;
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod version_matrix_tests;
// #515-#518 verification suites (their `mod` lines were lost in a merge).

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod key_rotation_rehearsal_tests;

#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod lastprice_footprint_tests;

// #1038 — two-step admin transfer (propose_admin / accept_admin).
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod two_step_admin_tests;

// #1040 — explicit batched asset-index migration.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod asset_index_migration_tests;

// #1041 — auth manifest: every storage-writing endpoint must require auth.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod auth_manifest_tests;

// #1014 — source liveness tracking: last submission per source per asset.
#[cfg(test)]
#[allow(dead_code, unused_imports)]
mod source_liveness_tests;
