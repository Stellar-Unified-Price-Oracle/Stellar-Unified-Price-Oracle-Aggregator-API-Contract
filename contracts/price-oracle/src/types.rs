use soroban_sdk::{contracttype, Address, Bytes, BytesN, Map, String, Symbol, Vec};

pub use crate::errors::ErrorCode;

pub type SubscriptionPlans = Map<u32, i128>;

/// Storage keys used to address contract state in persistent, temporary, and instance storage.
///
/// ## Key Schema (namespace → variants)
///
/// | Namespace | Prefix | Variants |
/// |-----------|--------|----------|
/// | Admin identity | (none) | `Admin` |
/// | Global config | `Cfg` | `CfgMinSources`, `CfgMaxHistory`, `CfgResolution`, `CfgDecimals`, `CfgDescription`, `CfgTimestampThreshold`, `CfgMaxDeviation`, `CfgHeartbeatInterval`, `CfgMaxInvalidSubs`, `CfgAggregationMethod`, `CfgPauseFlag`, `CfgTimelockDuration` |
/// | Source registry | `Src` | `SrcActive(addr)`, `SrcRegistry`, `SrcHeartbeat(addr)`, `SrcInactive(addr)` |
/// | Asset registry | `Asset` | `AssetRegistered(addr)`, `AssetRegistry`, `AssetMetadata(addr)`, `AssetMinPrice(addr)` |
/// | Price data | `Price` | `Submission(asset, src)`, `PriceSubmissionLedger(asset, src)`, `Aggregate(asset)`, `PriceOverride(asset)`, `PriceDeviant(asset, src)` |
/// | History | `Hist` | `PriceHistory(asset, ledger)`, `PriceHistoryLedgers(asset)` |
/// | Timelock ops | `Tl` | `TlPendingOpCount`, `TlPendingOp(id)` |
///
/// Soroban encodes each variant name as an XDR `Symbol` discriminant, so variants are
/// inherently collision-free. The namespace prefixes make the category explicit at the
/// call site and prevent accidental re-use of a name across categories in future additions.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DataKey {
    // --- Admin ---
    /// The contract administrator's address.
    Admin,
    ReentrancyGuard,
    /// Existence flag for a registered oracle source (`true` when present).
    Source(Address),
    /// Latest [`PriceEntry`] submitted by a specific source for a specific asset.
    Submission(Address, Address),
    /// Ledger sequence number of the last submission by a source for an asset.
    SubmissionLedger(Address, Address),
    /// Latest [`AggregatePrice`] computed across all contributing sources for an asset.
    Aggregate(Address),
    /// [`PriceHistoryEntry`] recorded at a specific ledger for an asset (temporary storage).
    PriceHistory(Address, u32),
    /// Ring-buffer price history slot keyed by (asset, slot % capacity) (#877).
    PriceHistorySlot(Address, u32),
    /// Ring-buffer history metadata (head, count, capacity) (#877).
    RingBufferMeta(Address),
    /// Ordered list of ledger numbers for which history exists for an asset.
    PriceHistoryLedgers(Address),
    /// The [`OracleSources`] registry (list of sources and their metadata).
    OracleSources,
    /// Ordered list of all registered asset addresses.
    RegisteredAssets,
    /// Minimum number of contributing sources required to publish an aggregate price.
    CfgMinSources,
    /// Maximum number of history entries retained per asset before pruning.
    CfgMaxHistory,
    /// Price resolution window in seconds (SEP-40 `resolution` field).
    CfgResolution,
    /// Decimal precision applied to all prices stored by this contract.
    CfgDecimals,
    /// Human-readable description of this oracle instance.
    CfgDescription,
    /// Maximum allowed difference (in seconds) between a submitted timestamp and ledger time.
    CfgTimestampThreshold,
    /// Maximum allowed price deviation in basis points before flagging a submission.
    CfgMaxDeviation,
    /// Interval in seconds after which a source with no heartbeat is considered inactive.
    CfgHeartbeatInterval,
    /// Maximum number of invalid submissions allowed before a source is suspended.
    CfgMaxInvalidSubs,
    /// Currently active [`AggregationMethod`] stored as a `u32` discriminant.
    CfgAggregationMethod,
    /// Boolean flag indicating whether the contract is paused.
    CfgPauseFlag,
    /// Number of ledgers that must pass between proposing and executing a timelock operation.
    CfgTimelockDuration,

    // --- Source registry (prefix: Src) ---
    /// Existence flag for a registered oracle source (`true` when present).
    SrcActive(Address),
    /// The [`OracleSources`] registry (list of sources and their metadata).
    SrcRegistry,
    /// Unix timestamp of the last heartbeat submitted by a source.
    SrcHeartbeat(Address),
    /// Inactive flag for a source.
    SrcInactive(Address),
    /// Per-source deviation tolerance in basis points. Overrides global when set.
    SrcDeviationTolerance(Address),

    // --- Asset registry (prefix: Asset) ---
    /// Existence flag for a registered asset (`true` when present).
    AssetRegistered(Address),
    /// Ordered list of all registered asset addresses (used for enumeration).
    AssetRegistry,

    /// O(1) membership index: `true` when an asset address is registered.
    ///
    /// Kept separate from `AssetRegistry` so we can provide efficient
    /// `is_asset_registered` / `check_registered_asset` lookups while
    /// preserving the historical ordering exposed by `assets()`.
    AssetRegistryIndex(Address),

    /// Optional [`AssetMetadata`] attached to a registered asset.
    AssetMetadata(Address),
    /// Optional minimum accepted price (`i128`) for a registered asset.
    AssetMinPrice(Address),
    /// Per-asset price bounds applied to new submissions.
    AssetPriceBounds(Address),
    /// Whether an asset has been explicitly paused by the admin.
    AssetPauseFlag(Address),
    /// Whether the circuit breaker has tripped for an asset.
    AssetCircuitBreakerTripped(Address),
    /// Sequence counter for circuit-breaker event log entries.
    AssetCircuitBreakerLogCount(Address),
    /// Append-only circuit-breaker event log entry.
    AssetCircuitBreakerLog(Address, u32),
    /// Configurable maximum number of assets that can be registered.
    MaxAssets,

    // -------------------------------------------------------------------------
    // Asset lifecycle management: Disabled/Delisted states
    // -------------------------------------------------------------------------
    /// Whether an asset has been disabled (temporarily offline).
    /// `true` = disabled, `false` or absent = active.
    AssetDisabled(Address),
    /// Ledger sequence number when an asset was disabled (audit trail).
    AssetDisabledAt(Address),

    // -------------------------------------------------------------------------
    // #301: Automatic asset deregistration on inactivity
    // -------------------------------------------------------------------------
    /// Last ledger sequence number when a price was submitted for this asset.
    AssetLastActivity(Address),
    /// Inactivity timeout in ledgers for a specific asset (0 = use global default).
    AssetInactivityTimeout(Address),
    /// Global default inactivity timeout in ledgers (0 = disabled).
    CfgInactivityTimeout,

    /// Boolean flag indicating whether the contract is paused.
    PauseFlag,
    /// Monotonically incrementing counter used to assign IDs to pending operations.
    TlPendingOpCount,
    /// A [`PendingOperation`] awaiting timelock expiry before execution.
    TlPendingOp(u32),
    /// Delay (ledgers) snapshotted when a timelock operation was proposed (u32).
    /// Execution requires the larger of this and the current tier delay (#455).
    TlOpRequiredDelay(u32),
    /// Number of ledgers that must pass between proposing and executing a timelock operation.
    TimelockDuration,
    /// Tracks the number of queries made by a consumer for a specific ledger.
    QueryCount(Address, u32),
    /// Maximum number of queries allowed per ledger for rate limiting.
    QueryRateLimit,
    /// Expiry timestamp for a consumer's subscription.
    SubscriptionExpiry(Address),
    /// Available subscription plans mapped by duration (seconds) to amount (stroops).
    SubscriptionPlans,
    SubscriptionPayment(Address),
    PriceOverride(Address),
    /// Per-asset resolution override in seconds. When set, overrides the contract-wide resolution.
    AssetResolution(Address),
    /// Per-asset consumer metadata: heartbeat (`max_age`, seconds) and
    /// deviation threshold (`deviation_bps`) (#1003).
    AssetFeedMetadata(Address),
    /// Explicit aggregation method override for an asset (u32).
    AssetAggregationMethod(Address),
    /// Number of optimistic price proposals created so far.
    OptimisticProposalCount,
    /// An optimistic price proposal keyed by proposal id.
    OptimisticProposal(u32),
    /// Configurable dispute window in ledgers for optimistic proposals.
    CfgOptimisticDisputeWindow,
    /// Minimum bond amount required to submit an optimistic proposal.
    CfgOptimisticMinBond,
    /// Bond balance tracked for an address after proposal/dispute settlement.
    OptimisticBondBalance(Address),
    /// Cooldown (in ledgers) between trigger_aggregation calls per asset.
    AggregationCooldown,
    /// Ledger of the last trigger_aggregation call per asset.
    LastAggregationTrigger(Address),
    /// Minimum submission interval enforcement (in ledgers) for sources.
    MinSubmissionInterval,
    /// Last submission ledger per (source, asset) pair — for compliance tracking.
    LastSubmissionLedger(Address, Address),
    /// Flag marking a source as non-compliant for a given asset.
    SourceNonCompliant(Address, Address),
    /// Counter and storage for pending batch operations.
    PendingBatchCount,
    /// A pending batch operation.
    PendingBatch(u32),
    /// Delay (ledgers) snapshotted when a batch was proposed: the maximum of
    /// every element's own delay (#455).
    PendingBatchRequiredDelay(u32),
    /// Current storage schema version (u32). Absent means version 1.
    StorageVersion,
    /// Active migration state, if a migration is in progress.
    MigrationState,

    // --- #66: Phased removal (used in sources.rs but missing from original enum) ---
    /// Ledger at which a source becomes eligible for finalization after mark_source_for_removal.
    SourcePendingRemoval(Address),
    /// Decay factor for source reputation scores (u32, out of 100).
    ReputationDecayFactor,
    /// Reputation score for a source (i128, 0–100).
    SourceReputation(Address),
    /// Explicit aggregation weight for a source (u32). When absent, reputation
    /// and deposited stake are used as the fallback weight.
    SourceWeight(Address),
    /// Cooldown in ledgers between mark_source_for_removal and finalize_source_removal.
    RemovalCooldown,
    /// Maximum price deviation key used in admin.rs (mirrors CfgMaxDeviation for set path).
    MaxPriceDeviation,
    /// Timestamp threshold key used in admin.rs set path (mirrors CfgTimestampThreshold).
    TimestampThreshold,
    /// Minimum sources key used in timelock.rs batch execution (mirrors CfgMinSources).
    MinSourcesRequired,
    /// Max history length key used in timelock.rs batch execution (mirrors CfgMaxHistory).
    MaxHistoryLength,
    /// Resolution key used in timelock.rs batch execution (mirrors CfgResolution).
    Resolution,
    /// Decimals key used in timelock.rs batch execution (mirrors CfgDecimals).
    Decimals,

    // -------------------------------------------------------------------------
    // #92/#93/#94: event spam protection, max aggregation sources, per-asset history cap
    // -------------------------------------------------------------------------
    /// Per-asset maximum number of price entries before the oldest is pruned (issue #94).
    MaxHistoryPerAsset,
    /// Maximum number of events that may be emitted in a single call (issue #92).
    MaxEventsPerCall,
    /// Maximum number of sources used for aggregation; excess sources are randomly
    /// sub-sampled using the ledger hash (issue #93).
    MaxAggregationSources,
    /// Maximum number of oracle sources that may be registered. `0` = unlimited.
    MaxSources,
    /// Whether linear interpolation is used for historical price lookups that miss
    /// an exact ledger match.
    InterpolationEnabled,

    // -------------------------------------------------------------------------
    // #186: Adaptive heartbeat / liveness detection
    // -------------------------------------------------------------------------
    /// Number of consecutive missed heartbeats for a source (u32).
    SrcMissedHeartbeats(Address),
    /// Ledger sequence of the last price submission from a source (u32).
    SrcLastPriceLedger(Address),
    /// Flag: source has submitted a price since its last heartbeat reactivation (bool).
    SrcPriceSubmitAfterReactivation(Address),
    /// Ledger sequence at which a source first became inactive — for auto-removal timer (u32).
    SrcInactiveSinceLedger(Address),
    /// Maximum ledgers a source may remain inactive before automatic removal (u32).
    CfgMaxInactiveLedgers,
    /// Window size (number of heartbeat periods) used when computing the adaptive interval (u32).
    CfgHeartbeatWindow,

    // -------------------------------------------------------------------------
    // #187: Commit-reveal MEV resistance
    // -------------------------------------------------------------------------
    /// A pending price commit: stores PriceCommit under (asset, source, round_ledger).
    PriceCommit(Address, Address, u32),
    /// Number of ledgers that the commit phase lasts (sources must commit within this window).
    CfgCommitWindow,
    /// Number of ledgers after the commit deadline during which sources may reveal.
    CfgRevealWindow,
    /// Number of faulty sources the BFT aggregator is configured to tolerate.
    CfgBftFaultTolerance,
    /// Aggregation method used by the BFT path.
    CfgBftAggregationMethod,
    /// Global flag to enable standalone commit-reveal mode independent of BFT.
    CommitRevealEnabled,
    /// Amount to slash from sources who commit but do not reveal in a round.
    CommitRevealSlashAmount,

    // -------------------------------------------------------------------------
    // #188: Economic finality gadget
    // -------------------------------------------------------------------------
    /// A pending finality entry for an asset at a given ledger (PendingFinalityEntry).
    PendingFinality(Address, u32),
    /// Number of ledgers to wait before an aggregated price is considered finalized (u32).
    CfgFinalityLedgers,
    /// Recorded ledger hash for reorg detection, keyed by ledger sequence number (BytesN<32>).
    LedgerHashChain(u32),
    /// The finalized aggregate price for an asset (FinalizedPrice).
    FinalizedPrice(Address),

    // -------------------------------------------------------------------------
    // #171: Source Reputation & Slashing
    // -------------------------------------------------------------------------
    /// Staking record for an oracle source (SourceStakeRecord).
    SourceStake(Address),
    /// Address of the XLM/oracle token contract used for staking and fees.
    StakeTokenContract,
    /// Percentage of stake to slash (u32, 0–100) per slash event.
    SlashPercent,
    /// Threshold below which a source's reputation triggers slash eligibility (u32, 0–100).
    SlashReputationThreshold,
    /// Total slashed funds held in contract treasury (i128 stroops).
    TreasuryBalance,

    // -------------------------------------------------------------------------
    // #172: Cross-Asset Correlation
    // -------------------------------------------------------------------------
    /// Min/max ratio band for a (base_asset, quote_asset) pair.
    CorrelationBand(Address, Address),
    /// Ordered list of (base, quote) correlation pairs registered.
    CorrelationPairList,
    /// Flag marking a (source, asset) price submission as correlation-violating.
    /// Flagged submissions are excluded from aggregation.
    CorrelationFlagged(Address, Address),

    // -------------------------------------------------------------------------
    // #173: Tiered Consumer Whitelisting
    // -------------------------------------------------------------------------
    /// Consumer tier and quota info for an address.
    ConsumerInfo(Address),
    /// Pricing for each tier (ConsumerTier discriminant → price in stroops per ledger cycle).
    TierPricing(u32),
    /// Per-ledger query counter for a tiered consumer.
    TierQueryCount(Address, u32),
    /// Treasury address for XLM fee sweeps.
    WhitelistTreasury,
    /// Address of the XLM token contract used for subscription fee collection.
    XlmTokenContract,

    // -------------------------------------------------------------------------
    // Gas metering
    // -------------------------------------------------------------------------
    /// Storage key for the last recorded gas usage (submit/aggregate)
    LastGasRecord,

    // -------------------------------------------------------------------------
    // #174: Price Deviation Alerts
    // -------------------------------------------------------------------------
    /// Alert subscription record for a (consumer, asset) pair.
    AlertSubscription(Address, Address),
    /// Ordered list of (consumer, asset) pairs that have active alert subscriptions.
    AlertSubscriptionList,
    /// Maximum number of alert subscriptions allowed globally.
    MaxAlertSubscriptions,
    /// TTL in ledgers for alert subscriptions before auto-expiry.
    AlertSubscriptionTtl,
    /// Last aggregate price recorded per asset for deviation comparison.
    AlertLastPrice(Address),

    // -------------------------------------------------------------------------
    // Off-chain relayer network integration
    // -------------------------------------------------------------------------
    /// Metadata for an approved relayer address.
    ApprovedRelayer(Address),
    /// Registry of currently approved relayers used for cross-relayer comparisons.
    RelayerRegistry,
    /// Fee (in stroops) credited to a relayer per successful relayed price submission.
    RelayerFeePerSubmission,
    /// Accumulated fee balance (in stroops) owed to a relayer.
    RelayerFeeBalance(Address),
    /// Running count of successful price submissions made by a relayer.
    RelayerSubmissionCount(Address),
    /// Ledger timestamps for a relayer's recent successful submissions.
    RelayerSubmissionHistory(Address),
    /// Total latency accumulated for a relayer's successful submissions (seconds).
    RelayerLatencySum(Address),
    /// Individual latency samples for relayer percentile calculations.
    RelayerLatencyHistory(Address),
    /// Ordered list of assets a relayer has ever successfully submitted for.
    RelayerAssetList(Address),
    /// Successful submission count for a relayer/asset pair.
    RelayerAssetCount(Address, Address),
    /// Latency total for a relayer/asset pair.
    RelayerAssetLatencySum(Address, Address),
    /// Latency sample count for a relayer/asset pair.
    RelayerAssetLatencyCount(Address, Address),
    /// Total reported failure incidents for a relayer.
    RelayerFailureCount(Address),
    /// Required performance bond amount for relayers.
    RelayerBondAmount,
    /// Deposited bond balance for a relayer.
    RelayerBond(Address),
    /// Percentage of bond slashed per incident.
    RelayerSlashPercent,
    /// Failure threshold at which a relayer becomes slash-eligible.
    RelayerFailureThreshold,
    /// Reward rate credited per submission for accurate relayers.
    RelayerRewardRate,
    /// Accumulated reward balance owed to a relayer.
    RelayerRewardBalance(Address),

    // -------------------------------------------------------------------------
    // Cross-reference oracle checks
    // -------------------------------------------------------------------------
    /// Stored [`ReferenceOracleEntry`] for a registered external reference oracle.
    ReferenceOracle(Address),
    /// Ordered list of registered reference oracle contract addresses.
    ReferenceOracleList,
    /// Allowed deviation in basis points before a cross-reference alert is emitted.
    CrossRefDeviationThreshold,
    /// Demerit and disqualification state for an oracle source.
    SourceDemerits(Address),
    /// Configured thresholds for progressive disqualification.
    DemeritConfig,
    /// Configured multi-sig source governance settings.
    SourceGovConfig,
    /// Total number of source proposals created.
    SourceProposalCount,
    /// A pending source proposal details.
    SourceProposal(u32),
    /// Geolocation metadata for a registered oracle source.
    SourceGeo(Address),
    /// Configured liveness bond amount required for sources.
    SourceBondAmount,
    /// Deposited bond amount for a registered oracle source.
    SourceBond(Address),

    // -------------------------------------------------------------------------
    // Additional keys for feature modules
    // -------------------------------------------------------------------------
    /// Per-asset minimum submission interval override.
    AssetMinSubmissionInterval(Address),

    /// Active source set for an asset rotation schedule (#206).
    AssetActiveSourceSet(Address),
    /// Standby source set for an asset rotation schedule (#206).
    AssetStandbySourceSet(Address),
    /// Rotation schedule for an asset (#206).
    AssetRotationSchedule(Address),
    /// Next rotation ledger for an asset (#206).
    AssetNextRotationLedger(Address),

    /// Ledger when an asset's TTL was last extended (#203).
    AssetLastTtlExtended(Address),

    /// Per-day operation count for an admin op type (daily limit).
    AdminOpDailyCount(u32, u32),
    /// Per-day operation limit configuration for an admin op type.
    AdminOpDailyLimit(u32),

    /// AMM pool data for an asset (#180).
    AmmPool(Symbol),
    /// AMM maximum deviation basis points (global setting).
    AmmMaxDeviationBps,
    /// AMM weight configuration for aggregation inclusion.
    AmmWeight(Address),
    /// Stellar DEX pool reserves for an asset pair.
    DexPool(Address, Address),
    /// Soroswap pool configuration for an asset pair.
    SoroswapPool(Address, Address),
    /// Soroswap TWAP adapter configuration for an asset pair.
    SoroswapTwapConfig(Address, Address),
    /// Latest Soroswap TWAP reserve snapshot for an asset pair.
    SoroswapTwapSnapshot(Address, Address),
    /// Aquarius AMM adapter pool for an asset (#859).
    AquariusPool(Address),
    /// Phoenix AMM adapter pool for an asset (#859).
    PhoenixPool(Address),

    /// Challenge entries keyed by ID (#235).
    Challenge(u32),
    /// Total challenge count (#235).
    ChallengeCount,
    /// Challenger rewards balance (#235).
    ChallengerRewards(Address),
    /// Unresolved challenges filed by a challenger (#461).
    ChallengerOpenCount(Address),
    /// Challenges resolved as invalid for a challenger (#461).
    ChallengerStrikes(Address),
    /// Unresolved challenges against an asset (#461).
    AssetOpenChallenges(Address),

    /// Cross-chain relay configuration (#182).
    CrossChainRelayConfig,

    /// Submission deadline for an asset (#202).
    SubmissionDeadline(Address, Address),
    /// Rebate amount available for a source/asset pair (#202).
    SubmissionRebate(Address, Address),
    /// Total rebate balance available for distribution (#202).
    RebateBalance(Address),

    /// Event type registry for structured event indexing (#201).
    EventTypeRegistry,

    /// Exotic asset pricing configuration (#177).
    ExoticAssetConfig(Address),

    /// Fee market pending queue (#176).
    FmPendingQueue,
    /// Fee market fee pool balance (#176).
    FmFeePool,
    /// Per-source fee balance in the fee market (#176).
    FmSourceFeeBalance(Address),
    /// Fee market treasury address (#176).
    FmTreasury,
    /// Total treasury balance in fee market (#176).
    FmTreasuryBalance,
    /// Minimum priority fee setting (#176).
    FmMinPriorityFee,
    /// Fee distribution ratio (bps to sources vs treasury) (#176).
    FmFeeDistributionRatio,

    /// Multi-sig governors list (#178).
    MsGovernors,
    /// Multi-sig required approval count (#178).
    MsRequiredApprovals,
    /// The threshold in force immediately before the most recent signer-set
    /// rotation (#508). Retained so the rotation event can report both the old
    /// and the new threshold.
    MsPreviousRequiredApprovals,
    /// A multi-sig operation by ID (#178).
    MsOp(u32),
    /// Multi-sig queue head pointer (#178).
    MsQueueHead,
    /// Multi-sig queue tail pointer (#178).
    MsQueueTail,
    /// Total multi-sig operation count (#178).
    MsOpCount,

    /// State channel per source (#179).
    StateChannel(Address),
    /// Ed25519 key bound to a source's state channel on first batch (#466).
    StateChannelSigner(Address),

    /// Current aggregation round metadata.
    CurrentAggregationRound,

    /// VDF sampling size configuration.
    VdfSamplingSize,

    /// ZK verifying key storage (#175).
    ZkVerifyingKey,

    /// Per-asset decimal configuration (#227).
    AssetDecimals(Address),

    /// Delegated role: (holder, role_discriminant) → bool.
    DelegatedRole(Address, u32),
    /// Role holders list keyed by role discriminant.
    RoleHolders(u32),

    /// Emergency pause entry (#240).
    EmergencyPauseEntry,
    /// Whether emergency pause is currently active (#240).
    EmergencyPauseActive,
    /// Reason for emergency pause (#240).
    EmergencyPauseReason,

    /// Per-source fee credit balance (for source reward schemes).
    SourceFeeBalance(Address),
    /// Total submission count across all sources.
    TotalSubmissionCount,
    /// Per-source submission count.
    SourceSubmissionCount(Address),

    /// Circuit breaker threshold in basis points.
    CircuitBreakerThreshold,

    /// Audit log entry by ID (#239).
    AuditEntry(u32),
    /// Total audit log entry count (#239).
    AuditEntryCount,
    /// Current audit log chain head hash (#239).
    AuditLogHead,

    // -------------------------------------------------------------------------
    // Pre-existing keys referenced by storage.rs/sources.rs/cross_chain_verify.rs
    // but missing from this enum (build-blocking gap, restored here).
    // -------------------------------------------------------------------------
    /// Assets a source is authorized to submit prices for (#226 support).
    SourceAssets(Address),
    /// Ledger sequence of a source's last key rotation (#226 support).
    SourceRotationLedger(Address),
    /// Verification metadata for a source (#226 support).
    SourceVerification(Address),
    /// SEP-1 `home_domain` declared by a source (#862).
    SourceHomeDomain(Address),
    /// Whether cross-chain price verification is globally enabled (#226).
    CrossChainVerificationEnabled,
    /// Maximum allowed deviation (bps) between this chain and a reference chain (#226).
    CrossChainDeviationThreshold,
    /// Stored cross-chain price observation for (asset, oracle_chain) (#226).
    CrossChainPrice(Address, Address),

    // -------------------------------------------------------------------------
    // #216: Off-chain signature-verified price submission
    // -------------------------------------------------------------------------
    /// Ed25519 public key registered by a source for pre-signed submissions.
    SignedSubmitPubKey(Address),
    /// Last accepted (strictly increasing) nonce for a source's signed submissions.
    SignedSubmitNonce(Address),
    /// Source-authorized relayer delegation for `(source, relayer)`.
    SourceRelayerDelegation(Address, Address),
    /// Last accepted nonce for a source's relayer delegation messages.
    SourceRelayerDelegationNonce(Address),

    // -------------------------------------------------------------------------
    // #218: Configurable aggregation triggers
    // -------------------------------------------------------------------------
    /// Minimum seconds between time-triggered aggregations for an asset (0 = disabled).
    TriggerTimeInterval(Address),
    /// Number of new submissions required to auto-trigger aggregation (0 = disabled).
    TriggerSubmissionThreshold(Address),
    /// Submissions accumulated since the last trigger-driven aggregation for an asset.
    TriggerSubmissionCount(Address),
    /// Deviation in basis points that auto-triggers aggregation (0 = disabled).
    TriggerDeviationBps(Address),
    /// Unix timestamp of the last trigger-driven aggregation for an asset.
    TriggerLastAggTime(Address),
    // #223: Price freeze mechanism for market emergencies
    // -------------------------------------------------------------------------
    /// Frozen price snapshot for an asset, present only while frozen (#223).
    FrozenPrice(Address),

    // -------------------------------------------------------------------------
    // #229: Cursor-paginated historical price queries
    // -------------------------------------------------------------------------
    // (no additional storage keys — pagination reuses `PriceHistoryLedgers`)

    // -------------------------------------------------------------------------
    // #243: Admin notification preference system
    // -------------------------------------------------------------------------
    /// Notification preferences registered for a given event-type discriminant (#243).
    NotificationPrefs(u32),
    /// Every event-type discriminant that currently has at least one preference (#243).
    NotificationEventTypes,

    // -------------------------------------------------------------------------
    // History export / timelock priority
    // -------------------------------------------------------------------------
    /// Delay (ledgers) for Urgent priority operations.
    TlUrgentDelay,
    /// Delay (ledgers) for Normal priority operations (mirrors CfgTimelockDuration).
    TlNormalDelay,
    /// Delay (ledgers) for LongTerm priority operations.
    TlLongTermDelay,

    // -------------------------------------------------------------------------
    // #283: Stellar DID Integration
    // -------------------------------------------------------------------------
    /// Stored DID document for a decentralized identity address.
    DidDocument(Address),
    /// Source address mapped to a DID address for identity verification.
    SourceDid(Address),

    // -------------------------------------------------------------------------
    // #282: Bridge Oracle for Non-Stellar Assets
    // -------------------------------------------------------------------------
    /// Bridge oracle configuration for a (source_asset, target_asset) pair.
    BridgeOracle(Address, Address),
    /// Latest bridged price observation for an asset pair.
    BridgedPrice(Address, Address),

    // -------------------------------------------------------------------------
    // #285: Ecosystem Metadata Registration
    // -------------------------------------------------------------------------
    /// Stellar ecosystem metadata registry entry.
    EcosystemMetadata,

    // -------------------------------------------------------------------------
    // Canonical cross-chain asset registry
    // -------------------------------------------------------------------------
    /// Canonical [`ForeignAssetMapping`] keyed by (chain identifier, foreign asset id).
    ForeignAssetMapping(String, BytesN<32>),
    /// Ordered list of (chain, foreign_address) keys registered for a Stellar asset.
    AssetForeignMappings(Address),
    /// Global ordered list of all (chain, foreign_address) keys, for enumeration.
    ForeignAssetRegistryList,

    // -------------------------------------------------------------------------
    // Axelar GMP integration
    // -------------------------------------------------------------------------
    /// Trusted Axelar Gateway contract address permitted to invoke `execute_axelar_message`.
    AxelarGateway,
    /// Replay-protection flag for a processed Axelar `command_id`.
    AxelarExecutedCommand(BytesN<32>),
    /// Maps a trusted (source_chain, source_address) GMP sender to a registered bridge source.
    AxelarTrustedSource(String, String),

    // -------------------------------------------------------------------------
    // LayerZero integration
    // -------------------------------------------------------------------------
    /// Trusted LayerZero Endpoint contract address permitted to invoke `lz_receive`.
    LzEndpoint,
    /// Last accepted inbound nonce for a (source endpoint id, sender) pathway.
    LzInboundNonce(u32, BytesN<32>),
    /// Maps a trusted (src_eid, sender) LayerZero pathway to a registered bridge source.
    LzTrustedRemote(u32, BytesN<32>),
    /// Canonical registry chain name for a LayerZero source endpoint id.
    LzEidChainName(u32),

    // -------------------------------------------------------------------------
    // #251: History sharding (256-ledger buckets)
    // -------------------------------------------------------------------------
    /// A sharded history bucket for an asset (256 ledgers per bucket).
    HistoryBucket(Address, u32),
    /// Current bucket index for an asset (u32).
    HistoryBucketIndex(Address),
    /// Per-asset compaction metadata (CompactionMetadata).
    CompactionMeta(Address),

    // -------------------------------------------------------------------------
    // Config snapshot history (#205)
    // -------------------------------------------------------------------------
    /// A configuration snapshot by version (u32 -> ConfigSnapshot).
    ConfigSnapshot(u32),
    /// Latest configuration snapshot version (u32).
    ConfigVersionCount,
    /// Ordered list of retained configuration snapshot versions (Vec<u32>).
    ConfigVersionIndex,

    // -------------------------------------------------------------------------
    // #262: Operation dependency graph
    // -------------------------------------------------------------------------
    /// An operation by id (String -> Operation).
    Operation(String),
    /// Dependent operation ids for an operation (String -> Vec<String>).
    OperationDependents(String),

    // -------------------------------------------------------------------------
    // #245: Admin key social recovery
    // -------------------------------------------------------------------------
    /// A pending GuardianRecovery (unit key).
    PendingRecovery,
    /// Cancellation-window delay in ledgers (u32).
    RecoveryDelay,
    /// Registered guardian addresses (Vec<Address>).
    RecoveryGuardians,
    /// Guardian approval threshold (u32).
    RecoveryThreshold,
    /// `(vetoed_candidate, cooldown_until_ledger)` recorded when the admin
    /// cancels a quorum-approved recovery (#454).
    RecoveryVeto,

    // -------------------------------------------------------------------------
    // #297: Price callbacks
    // -------------------------------------------------------------------------
    /// Per-asset callback registration list (Vec<Address>).
    PriceCallbackList(Address),

    // -------------------------------------------------------------------------
    // #294: Native token subscription payments
    // -------------------------------------------------------------------------
    /// Address of the token contract used for subscription payments.
    SubscriptionToken,
    /// Token deposit balance for a consumer (i128).
    SubscriptionTokenDeposit(Address),

    // -------------------------------------------------------------------------
    // #296: External submission proofs
    // -------------------------------------------------------------------------
    /// Stored submission proof for (asset, source).
    SubmissionProof(Address, Address),
    /// Last accepted proof nonce for a source (u64).
    SubmissionProofNonce(Address, Address),

    // -------------------------------------------------------------------------
    // #265: Contribution quality scoring
    // -------------------------------------------------------------------------
    /// Contribution quality score for (source, asset) (u32).
    ContribScore(Address, Address),
    /// Contribution scoring window size (u32).
    ContribScoringWindow,

    // -------------------------------------------------------------------------
    // #296: Per-asset proof requirements / retention
    // -------------------------------------------------------------------------
    /// Per-asset external proof requirement (u32 discriminant).
    AssetProofRequirement(Address),
    /// Per-asset history retention window in ledgers (u32).
    AssetRetentionWindow(Address),

    // -------------------------------------------------------------------------
    // Severity-based alerting
    // -------------------------------------------------------------------------
    /// Per-asset severity thresholds (AlertSeverityThresholds).
    AssetSeverityThresholds(Address),
    /// Global severity thresholds (AlertSeverityThresholds).
    CfgSeverityThresholds,
    /// Last emitted severity for an asset (u32).
    LastAlertSeverity(Address),

    // -------------------------------------------------------------------------
    // #218: Scheduled submissions
    // -------------------------------------------------------------------------
    /// Last scheduled submission record for a (source, asset) pair.
    LastScheduledSubmission(Address, Address),
    /// Submission schedule for a (source, asset) pair.
    SubmissionSchedule(Address, Address),

    // -------------------------------------------------------------------------
    // Per-source submission nonce (#216)
    // -------------------------------------------------------------------------
    /// Last accepted price-submission nonce for a source (u64).
    SourceNonce(Address),

    // -------------------------------------------------------------------------
    // Wormhole relay integration
    // -------------------------------------------------------------------------
    /// Maps a Wormhole chain id (u32) to an oracle-chain Address.
    WormholeChainMapping(u32),
    /// Guardian quorum (minimum valid signatures, u32).
    WormholeGuardianQuorum,
    /// Current Wormhole guardian set (WormholeGuardianSet).
    WormholeGuardianSet,
    /// Last processed VAA sequence for (chain, emitter_address) (u64).
    WormholeLastSequence(u32, BytesN<32>),

    // -------------------------------------------------------------------------
    // #304: Consumer contract authorization
    // -------------------------------------------------------------------------
    /// Global consumer access mode (ConsumerAccessMode).
    ConsumerAccessMode,
    /// Explicit allowlist flag for a consumer (bool).
    ConsumerAuthorized(Address),
    /// Explicit blocklist flag for a consumer (bool).
    ConsumerBlocked(Address),

    // -------------------------------------------------------------------------
    // #305: Price update subscription registry
    // -------------------------------------------------------------------------
    /// Per-asset ordered list of subscribed consumers (Vec<Address>).
    AssetSubscriberList(Address),
    /// Subscription flag for a (consumer, asset) pair (bool).
    PriceUpdateSubscription(Address, Address),

    // -------------------------------------------------------------------------
    // #251: History compaction threshold
    // -------------------------------------------------------------------------
    /// Compaction threshold in basis points (u32).
    CfgCompactionThresholdBps,

    // -------------------------------------------------------------------------
    // Cross-contract governance delegation
    // -------------------------------------------------------------------------
    /// Address of the external governor the admin has delegated to.
    ExternalGovernor,
    /// Allow-list flag for a governance operation name (bool).
    GovernorAllowedOp(String),

    // -------------------------------------------------------------------------
    // #495: Degraded-mode serving analytics
    // -------------------------------------------------------------------------
    /// Instrumentation switch + sampling/window configuration.
    DegradationConfig,
    /// Per-(asset, window) serving counters, one slot per [`DegradationState`].
    DegradationCounters(Address, u32),

    // -------------------------------------------------------------------------
    // #496: Anomaly explanation reports
    // -------------------------------------------------------------------------
    /// Bounded ring of per-source flag explanations for an asset.
    AnomalyLog(Address, Address),
    /// Bounded ring of aggregate-level flag explanations for an asset.
    AggregateAnomalyLog(Address),
    /// Maximum retained explanations per log (ring size).
    AnomalyRetention,

    // -------------------------------------------------------------------------
    // #497: Oracle-vs-benchmark drift detection
    // -------------------------------------------------------------------------
    /// Rolling, bounded window of time-aligned signed bias samples (bps).
    DriftWindow(Address),
    /// Count of samples discarded for exceeding the snapshot alignment tolerance.
    DriftMisaligned(Address),
    /// Drift alert thresholds.
    DriftThresholds,
    /// Ledger of the last emitted drift alert, per asset (alert de-duplication).
    DriftLastAlertLedger(Address),

    // -------------------------------------------------------------------------
    // #498: Source coverage gap analysis
    // -------------------------------------------------------------------------
    /// Coverage thresholds (minimum independent sources per asset).
    CoverageThresholds,

    // -------------------------------------------------------------------------
    // #399: Source diversity — effective independence thresholds
    // -------------------------------------------------------------------------
    /// Alert thresholds for source-diversity monitoring (DiversityThresholds).
    DiversityThresholds,
    /// Ledger of the last diversity-threshold breach (u32, for alert damping).
    DiversityLastBreachLedger,

    // -------------------------------------------------------------------------
    // #483: Aggregate recomputation on source-set change
    // -------------------------------------------------------------------------
    /// Ledger at which a forced aggregate recomputation last ran (u32).
    LastForcedRecompute,

    // -------------------------------------------------------------------------
    // #484: Two-tier price bounds (soft clamp / hard reject)
    // -------------------------------------------------------------------------
    /// Soft/hard bound pair for an asset (BoundsTier).
    AssetBoundsTier(Address),
    /// Last bound decision published for an asset (BoundStatus).
    AssetBoundStatus(Address),

    // -------------------------------------------------------------------------
    // #485: Deferred (quorum-within-window) aggregation
    // -------------------------------------------------------------------------
    /// Deferral policy for an asset (DeferralPolicy).
    AssetDeferral(Address),
    /// Publication state for a deferrable asset (PublicationStatus).
    AssetPublicationState(Address),

    // -------------------------------------------------------------------------
    // #486: Auditable price corrections
    // -------------------------------------------------------------------------
    /// Immutable revision chain for an asset's published aggregate (Vec<PriceRevision>).
    PriceRevisions(Address),
    /// The first-ever published aggregate value, preserved across corrections.
    PriceOriginal(Address),
    /// Count of corrections applied, used to enforce the per-asset correction cap.
    PriceCorrectionCount(Address),
    /// Global correction limits (CorrectionScope).
    CfgCorrectionScope,
    /// Global publication-path guard flags (PublicationGuards). Read exactly
    /// once per aggregation pass; when every bit is clear the whole optional
    /// post-publication path is skipped, so an oracle that uses none of
    /// #483/#484/#485 pays a single storage read for all of them.
    PublicationGuards,

    // -------------------------------------------------------------------------
    // #487: Asset risk tiers
    // -------------------------------------------------------------------------
    /// Per-asset aggregation policy override (Option<PolicyOverride>).
    AssetPolicy(Address),
    /// Aggregation policy override for an asset class (Option<PolicyOverride>).
    ClassPolicy(u32),
    /// Asset class an asset belongs to (u32).
    AssetClassId(Address),
    /// Freshness-weighting curve for an asset (FreshnessCurve).
    FreshnessCurve(Address),
    /// Current external-governor authorization epoch (u32).
    GovernorEpoch,
    /// Per-operation grant to the external governor (bool).
    GovernorOpGrant(String),
    /// Minimum distinct TWAP observations required (u32).
    TwapMinCardinality,
    // Configuration keys referenced by policy.rs / prices.rs /
    // external_governance.rs
    /// Minimum distinct observations a TWAP window needs (u32).
    /// External-governor authorization epoch (u32); bumping it revokes every grant.
    /// Epoch at which an operation name was allow-listed for the external governor.
    /// Per-asset freshness decay curve (FreshnessCurve).
    /// Asset-class id an asset is assigned to (u32).
    /// Per-asset policy override (`Option<PolicyOverride>`).
    /// Per-asset-class policy override (`Option<PolicyOverride>`).
    // #246: Per-asset price-history storage tier
    /// The [`StorageTier`] (temporary/persistent) an asset's history is written to.
    AssetStorageTier(Address),
    /// A pending, multi-party-approved downgrade request for an asset's history tier.
    AssetStorageTierDowngrade(Address),
    /// Ledger of the last completed history-tier migration for an asset.
    AssetStorageTierMigrated(Address),
    // #289: Subscription auto-renewal
    /// The standing [`AutoRenewRecord`] a consumer granted for auto-renewal.
    SubscriptionAutoRenew(Address),
    /// A single-use, per-period renewal authorization for a consumer.
    SubscriptionRenewalAuthorization(Address, u64),
    /// Marker recording that a consumer's renewal for a period was already spent.
    SubscriptionRenewalSpent(Address, u64),
    // #397: Multi-round price confirmation (consensus rounds)
    /// Per-asset consensus-round configuration.
    ConsensusRoundConfig(Address),
    /// Monotonic round counter for an asset (the current round identity).
    ConsensusRoundCounter(Address),
    /// Ledger at which a given round for an asset became live.
    ConsensusRoundStart(Address, u32),
    /// A source's signed observation inside one round.
    ConsensusRoundVote(Address, u32, Address),
    /// The distinct sources that have voted in a round, in submission order.
    ///
    /// Enumerating a round's voters through this index keeps the per-round cost
    /// `O(votes)` rather than `O(registered sources)`, and makes "quorum
    /// distinct sources" a check over actual votes rather than a count of
    /// everyone who could have voted (#397).
    ConsensusRoundVoteIndex(Address, u32),
    /// The tally (median + vote count) recorded for a round that reached quorum.
    ConsensusRoundTally(Address, u32),
    /// The observation id (BytesN<32>) a round consumed, used to reject replay.
    ConsensusRoundEvidence(Address, u32, BytesN<32>),
    /// Maps an observation id to the first round that consumed it.
    ConsensusRoundEvidenceOwner(Address, BytesN<32>),
    /// Set when a source is barred from a round for equivocation.
    ConsensusRoundEquivocation(Address, u32, Address),
    /// Lifetime equivocation counter for a source on a given asset.
    ConsensusEquivocationCount(Address, Address),
    /// The confirmed price produced by a finalized confirmation run.
    ConsensusConfirmedPrice(Address),
    /// The consecutive confirmed rounds backing `ConsensusConfirmedPrice`.
    ConsensusConfirmedRounds(Address),
    /// Number of times a stalled round was abandoned (bounded-abandonment counter).
    ConsensusRoundAbandoned(Address),
    // #478: On-chain derived price feeds
    /// Admin-set canonical base price for an asset, used by the derivation engine
    /// in preference to the live aggregate when present.
    DerivedFeedBase(Address),

    // -------------------------------------------------------------------------
    // #712 — Historical query completeness watermark
    // -------------------------------------------------------------------------
    /// The [`CompletenessWatermark`] for an asset — the highest ledger through
    /// which historical data is complete and contiguous.
    HistoryWatermark(Address),

    // -------------------------------------------------------------------------
    // #713 — Consumer-visible uncertainty and confidence semantics
    // -------------------------------------------------------------------------
    /// The latest [`SpreadIndicator`] for an asset, updated on every aggregation.
    SpreadIndicator(Address),

    // -------------------------------------------------------------------------
    // #714 — Data retention and correction trace policy
    // -------------------------------------------------------------------------
    /// The global [`DataRetentionPolicy`] specifying retention windows for
    /// history, audit entries, and correction traces.
    RetentionPolicy,
    Description,
    SourceEnrollment(Address),

    // Restored: variants dropped by broken merges (recovered from git history).
    /// A basket's constituent list, weights and policies (`BasketConfig`).
    Basket(Address),
    /// Maximum age, in seconds, a constituent aggregate may have and still
    /// count as fresh.
    BasketMaxStaleness,
    /// Per-asset breaker thresholds and re-arm policy (`BreakerPolicy`).
    BreakerPolicy(Address),
    /// Ledger at which the current settle streak began, and its length.
    BreakerSettleStreak(Address),
    /// Ledger at which the asset's breaker last tripped.
    BreakerArmedLedger(Address),
    /// Number of times the asset's breaker has been escalated.
    BreakerEscalations(Address),
    /// Volatility bucket boundaries, quorums and hysteresis settings.
    AdaptiveQuorumConfig,
    /// Per-asset current volatility bucket and the quorum it selects.
    AdaptiveQuorumState(Address),
    /// Quorum frozen at the start of a round, so a mid-round regime change
    /// cannot alter it.
    AdaptiveQuorumRound(Address, u32),
    /// Rolling window of observed absolute returns (bps) per asset, used to
    /// estimate volatility.
    VolatilityWindow(Address),
    /// The last price fed to the volatility estimator, used to compute the
    /// next return.
    VolatilityLastPrice(Address),
    /// Most recently computed [`DisagreementIndex`] for an asset, together
    /// with the rolling window of prior values that forms its baseline (#494).
    /// Held in one entry so a round writes one key instead of two.
    DisagreementIndex(Address),
    /// Rolling latency samples for a (source, asset) pair (#492).
    LatencySamples(Address, Address),
    /// Per-asset [`OutlierConfig`] for the MAD/IQR pre-filter (#491).
    OutlierConfig(Address),
    /// Exclusions produced by the most recent aggregation of an asset (#491).
    OutlierExclusions(Address),
    /// [`ProvenanceRecord`] published for an asset at a ledger (#493).
    Provenance(Address, u32),
    /// Chain head of an asset's provenance (#493): the hash and ledger of its
    /// most recent record, in one entry so a round does not pay for two.
    ProvenanceHead(Address),
    /// Risk tier assigned to an asset (u32, validated against `RiskTier`).
    AssetRiskTier(Address),
    /// Effective default freshness window, in seconds, applied to every asset
    /// that has neither a tier-derived nor a per-asset window (#489).
    DefaultFreshnessWindow,
    /// Per-asset freshness window override, in seconds (#489).
    AssetFreshnessWindow(Address),
    /// Last freshness-filter outcome for an asset (FreshnessStatus, #489).
    AssetFreshnessStatus(Address),
    /// Whether an asset is currently suspended from cross-asset sanity checks
    /// by a declared de-peg (#488).
    AssetSanitySuspended(Address),
    /// Configured cross-asset sanity relations for an asset (#488).
    AssetSanityRelations(Address),
    /// Last sanity-check violation recorded for an asset (#488).
    AssetSanityStatus(Address),
    /// Rolling accuracy scorecard for a source (#490).
    SourceScorecard(Address),
    /// Global scorecard configuration: window sizes and the outlier floor (#490).
    CfgScorecard,
    /// `true` once the admin requires every asset to carry a risk tier (#487).
    RiskTierEnforcement,
    /// Dead-man switch configuration (DeadManConfig). Absent means disabled.
    DeadManConfig,
    /// Timestamp of the last heartbeat accepted from a registered operator (u64).
    DeadManLastHeartbeat,
    /// Set when the heartbeat deadline has passed and the switch has tripped.
    DeadManDegraded,
    /// Ledger timestamp at which the switch tripped (u64).
    DeadManTriggeredAt,
    /// Latch recording that the pre-trigger warning has already been emitted,
    /// so the warning is emitted once per lapse rather than every ledger.
    DeadManWarned,

    // ── Emergency council (#549) ──
    /// Address of the active emergency council.
    EmergencyCouncil,
    /// Timestamp (u64) at which the emergency council mandate expires.
    EmergencyExpiry,
    /// The emergency action awaiting governance ratification.
    EmergencyPending,

    // ── Alerting, freshness SLOs and breaker recovery (#614, #616, #623, #624) ──
    /// Per-asset history of reference-deviation alert records.
    AlertHistory(Address),
    /// Deduplicated alert incident for an (incident, asset, source) group.
    AlertIncident(Symbol, Address, Symbol),
    /// Individual occurrence `index` within an alert incident.
    AlertOccurrence(Symbol, Address, Symbol, u32),
    /// Number of active alert incidents for an asset (u32).
    ActiveIncidentCount(Address),
    /// Global freshness target, in ledgers (u32).
    CfgFreshnessTarget,
    /// Global freshness error budget, in ledgers (u32).
    CfgErrorBudget,
    /// Per-asset freshness SLO override.
    AssetFreshnessSlo(Address),
    /// Consecutive healthy source submissions observed since a breaker trip (u32).
    BreakerSourceRecovery(Address),
    /// Admin-configured emergency fallback price with mandatory expiry (#1013).
    EmergencyFallback(Address),

    // -------------------------------------------------------------------------
    // #1006: SDEX order-book mid-price adapter
    // -------------------------------------------------------------------------
    /// Latest SDEX order-book snapshot for a (base, quote) asset pair.
    SdexSnapshot(Address, Address),
    /// Maximum allowed spread in basis points for the SDEX manipulation guard (u32).
    SdexMaxSpreadBps,
    /// Minimum combined order-book depth for the SDEX manipulation guard (i128).
    SdexMinDepth,

    // -------------------------------------------------------------------------
    // #1014: Source liveness tracking — last submission per source per asset
    // -------------------------------------------------------------------------
    /// Ledger sequence of the most recent price submission from `source` for
    /// `asset`.  Written on every successful submission so operators and
    /// consumers can detect dead sources without scanning all submissions.
    /// Exposed read-only via [`PriceOracleContract::source_last_seen`].
    SrcLastSeen(Address, Address),
}

/// A price submission from a single oracle source for a specific asset.
///
/// Stored under [`DataKey::Submission`] keyed by `(asset, source)`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceEntry {
    /// Raw price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp (seconds) provided by the source at submission time.
    pub timestamp: u64,
    /// Address of the oracle source that submitted this entry.
    pub source: Address,
    /// Decimal precision in effect when this entry was stored.
    pub decimals: u32,
    /// Ledger sequence number when this entry was last written.
    pub last_updated: u32,
    pub ledger_timestamp: u64,
    /// Optional liquidity/volume weight used by VWAP aggregation.
    pub volume: Option<i128>,
}

/// Aggregated price bounds applied to an asset before a submission is accepted.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceBounds {
    /// Minimum accepted price for the asset.
    pub min_price: i128,
    /// Maximum accepted price for the asset.
    pub max_price: i128,
    /// Maximum allowed percentage change (in basis points) between the previous aggregate
    /// and the candidate aggregate in a single ledger.
    pub max_change_bps_per_ledger: u32,
}

/// An aggregated price computed from multiple oracle sources for a specific asset.
///
/// Stored under [`DataKey::Aggregate`] and updated on every [`PriceEntry`] submission
/// that results in enough contributing sources to meet the minimum threshold.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AggregatePrice {
    /// Aggregated price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp of the most-recent contributing submission.
    pub timestamp: u64,
    /// Number of sources that contributed to this aggregate.
    pub num_sources: u32,
    /// Decimal precision applied to `price`.
    pub decimals: u32,
    pub is_override: bool,
    /// Monotonically-incrementing version counter. Starts at 0 and increments by 1
    /// each time the aggregate price changes. Allows consumers to detect price
    /// changes without comparing i128 values. Persists across contract upgrades.
    pub version: u32,
}

/// Result type for `get_aggregate_with_version`: the aggregate price plus its version number.
///
/// Returned by [`get_aggregate_with_version`] so callers can poll for changes using only
/// the lightweight `version` field rather than comparing full `i128` prices.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VersionedAggregatePrice {
    /// The full aggregate price record.
    pub aggregate: AggregatePrice,
    /// The current version counter — mirrors `aggregate.version` for ergonomic access.
    pub version: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CircuitBreakerEventEntry {
    /// Address of the asset affected by the breaker trip.
    pub asset: Address,
    /// Previous aggregate price before the candidate update.
    pub previous_price: i128,
    /// Candidate aggregate price that would have been published.
    pub candidate_price: i128,
    /// Percentage change in basis points that triggered the breaker.
    pub change_bps: u32,
    /// Maximum allowed change in basis points per ledger.
    pub max_change_bps: u32,
    /// Ledger where the breaker tripped.
    pub ledger: u32,
    /// Unix timestamp of the breaker trip.
    pub timestamp: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceOverrideEntry {
    pub price: i128,
    pub reason: String,
    pub expiry_ledger: u32,
    pub set_ledger: u32,
}

/// Subscription plan configuration.
///
/// Stored under [`DataKey::SubscriptionPlan`] or similar key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SubscriptionPlan {
    /// Duration of the subscription plan in seconds.
    pub duration: u32,
    /// Cost amount in stroops (i128 for precision).
    pub amount: i128,
}

/// Subscription expiry record for a consumer address.
///
/// Stored under [`DataKey::SubscriptionExpiry`] keyed by consumer address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SubscriptionExpiry {
    /// Unix timestamp (seconds) at which the subscription expires.
    pub expiry_timestamp: u64,
}

/// Native token payment record for a subscription (#294).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SubscriptionPayment {
    /// Consumer address.
    pub consumer: Address,
    /// Payment amount in stroops.
    pub amount: i128,
    /// Unix timestamp when the payment was recorded.
    pub timestamp: u64,
    /// Payment status: 0 = pending, 1 = completed, 2 = refunded.
    pub status: u32,
}

/// A snapshot of the aggregate price recorded at a particular ledger.
///
/// Stored in temporary storage under [`DataKey::PriceHistory`] keyed by `(asset, ledger)`.
/// Entries are pruned to the configured `max_history_length` on each new aggregation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceHistoryEntry {
    /// Aggregated price value scaled by the contract's decimal precision.
    pub price: i128,
    /// Unix timestamp of the most-recent contributing submission at snapshot time.
    pub timestamp: u64,
    /// Ledger sequence number when this snapshot was recorded.
    pub ledger: u32,
    /// Number of sources that contributed to this price.
    pub num_sources: u32,
    /// `true` when this entry was produced by linear interpolation rather than a
    /// real submission. Consumers should treat interpolated values as estimates.
    pub is_interpolated: bool,
}

/// A frozen aggregate price snapshot, recorded when an admin freezes an asset
/// during a market emergency (#223). While present, it takes priority over the
/// live aggregate for `get_price` and blocks new submissions.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FrozenPrice {
    /// The aggregate price at the moment of freezing, scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp of the aggregate at the moment of freezing.
    pub timestamp: u64,
    /// Decimal precision in effect when the price was frozen.
    pub decimals: u32,
    /// Admin-supplied human-readable reason for the freeze.
    pub reason: String,
    /// Ledger sequence number at which the freeze was triggered.
    pub frozen_at_ledger: u32,
}

/// An admin-configured off-chain notification target for a given event type (#243).
///
/// Dispatch happens off-chain: an external relayer service watches contract events
/// and forwards them to the configured `channel`/`target` pairs registered here.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct NotificationPreference {
    /// Event-type discriminant this preference applies to.
    pub event_type: u32,
    /// Notification channel kind (e.g. "webhook", "email").
    pub channel: String,
    /// Channel-specific target (URL, email address, etc).
    pub target: String,
}

/// Gas usage record for the most-recent submit/aggregate operation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct GasRecord {
    /// Human-readable method name (e.g. "submit_price", "aggregate").
    pub method: String,
    /// CPU instructions consumed during the recorded call.
    pub cpu_instructions: u64,
    /// Memory bytes consumed during the recorded call.
    pub memory_bytes: u64,
    /// Ledger sequence when the recorded call occurred.
    pub ledger: u32,
    /// Unix timestamp when the recorded call occurred.
    pub timestamp: u64,
}

/// Report entry describing a storage key and (where available) remaining TTL.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageTtlEntry {
    /// Descriptive key name.
    pub key: String,
    /// Whether the key currently exists.
    pub exists: bool,
    /// Remaining TTL in ledgers (0 if unavailable/unknown).
    pub remaining_ttl: u32,
}

/// Registry of all authorized oracle sources and their display names.
///
/// Stored under [`DataKey::OracleSources`] and updated by [`add_source`] /
/// [`remove_source`] operations.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OracleSources {
    /// Ordered list of authorized source addresses.
    pub sources: Vec<Address>,
    /// Human-readable display name for each source, keyed by address.
    pub metadata: Map<Address, String>,
    /// Optional proof-of-identity verification metadata for each source.
    pub verification: Map<Address, SourceVerification>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceVerification {
    pub verified: bool,
    pub verification_method: String,
    pub verifier: Address,
}

/// SEP-1 (stellar.toml) domain attestation state for a source (#862).
///
/// The `home_domain` is declared by the source itself; the `verified` flag is
/// set by the admin after an off-chain verifier confirmed that
/// `https://<home_domain>/.well-known/stellar.toml` lists the source account
/// under `ACCOUNTS` (or `[[VALIDATORS]]`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceDomainAttestation {
    /// Declared SEP-1 home domain (e.g. `example.com`), no scheme or path.
    pub home_domain: String,
    /// Whether the off-chain verifier confirmed the domain lists the source.
    pub verified: bool,
    /// Ledger sequence at which the attestation was last updated.
    pub updated_ledger: u32,
}

/// Represents a priced asset, following the SEP-40 oracle interface convention.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceEnrollment {
    pub name: String,
    pub identity_evidence: String,
    pub endpoint_ownership_evidence: String,
    pub operational_contact: String,
    pub reliability_evidence: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum Asset {
    /// A Stellar token identified by its contract address.
    Stellar(Address),
    /// A non-Stellar asset identified by a short symbol (e.g. `"USD"`, `"BTC"`).
    Other(Symbol),
}

/// Strategy used when combining multiple source prices into a single aggregate.
///
/// Stored as a `u32` discriminant under [`DataKey::AggregationMethod`].
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AggregationMethod {
    /// Select the middle value after sorting; resistant to outliers. (default)
    Median = 0,
    /// Arithmetic mean of all submitted prices.
    Mean = 1,
    /// Arithmetic mean after removing the top and bottom 10 % of values.
    TrimmedMean = 2,
    /// Median weighted by per-source stake/reputation and capped by influence.
    WeightedMedian = 4,
    /// Volume-weighted average price using submitted positive volumes.
    VWAP = 3,
}

/// Aggregation modes available inside the BFT path.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum BftAggregationMethod {
    /// Use the median of the consensus set after removing outliers.
    Median = 0,
    /// Use the mean of the consensus set after removing outliers.
    Mean = 1,
    /// Use a trimmed mean of the consensus set after removing outliers.
    TrimmedMean = 2,
}

/// TWAP aggregation variant.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum TwapMethod {
    /// Standard arithmetic TWAP using time-weighted average.
    Arithmetic = 0,
    /// Geometric TWAP using a time-weighted geometric mean.
    Geometric = 1,
}

/// Lifecycle state for an optimistic proposal.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum OptimisticProposalStatus {
    Pending = 0,
    Finalized = 1,
    Disputed = 2,
    Resolved = 3,
}

/// An optimistic price proposal that can be disputed before finalization.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OptimisticProposal {
    pub id: u32,
    pub asset: Address,
    pub proposer: Address,
    pub price: i128,
    pub timestamp: u64,
    pub bond_amount: i128,
    pub dispute_window: u32,
    pub expires_at_ledger: u32,
    pub status: u32,
    pub disputed: bool,
    pub resolved: bool,
    pub resolution: u32,
    pub disputer: Option<Address>,
}

/// Off-chain external data proof used for optimistic dispute resolution (#291).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ExternalDataProof {
    pub source: Address,
    pub data_hash: BytesN<32>,
    pub timestamp: u64,
    pub signature: BytesN<64>,
}

/// Extended price data returned by [`lastprice_ex`], carrying quality metadata
/// so consumers can weigh confidence alongside the price (#1005).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceDataWithConfidence {
    /// Aggregated price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp (seconds) of the price observation.
    pub timestamp: u64,
    /// Number of distinct oracle sources that contributed to this aggregate.
    pub sources: u32,
    /// Coefficient of variation of contributing source prices in basis points
    /// (`stddev * 10_000 / mean`). Lower means tighter agreement.
    /// `u32::MAX` when fewer than two sources contributed or the mean is non-positive.
    pub confidence_bps: u32,
}

/// SEP-40 compatible price data returned by the standard oracle interface methods.
///
/// Used as the return type of [`lastprice`], [`price`], and [`prices`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceData {
    /// Aggregated price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp (seconds) of the price observation.
    pub timestamp: u64,
    /// Ledger sequence number when this data was last updated.
    pub last_updated: u32,
}

/// Admin-configured emergency fallback price with a mandatory expiry (#1013).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EmergencyFallbackPrice {
    /// Asset contract address this fallback applies to.
    pub asset: Address,
    /// Fallback price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp (seconds) when the fallback was set.
    pub set_at: u64,
    /// Mandatory Unix timestamp (seconds) after which this fallback expires.
    pub expires_at: u64,
    /// Admin address that configured the fallback.
    pub set_by: Address,
    /// Human-readable reason for activating the fallback.
    pub reason: String,
}

/// Extended price data that explicitly flags emergency fallback prices (#1013).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceDataEx {
    /// Price value scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp (seconds) of the observation (or fallback activation).
    pub timestamp: u64,
    /// Ledger sequence number when this data was last updated.
    pub last_updated: u32,
    /// `true` when the returned price came from an emergency admin fallback.
    pub is_fallback: bool,
    /// Expiry timestamp (seconds) when `is_fallback` is `true`; `None` otherwise.
    pub fallback_expires_at: Option<u64>,
}

/// Discriminant for operations that require timelock protection before execution.
///
/// Used in [`PendingOperation`] and mapped to/from `u32` in the public API.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum OperationType {
    /// Upgrade the contract WASM hash.
    Upgrade = 0,
    /// Replace the administrator address.
    SetAdmin = 1,
    /// Change the minimum number of required sources.
    SetMinSources = 2,
    /// Change the maximum retained history length.
    SetMaxHistory = 3,
    /// Change the price resolution window.
    SetResolution = 4,
    /// Change the decimal precision.
    SetDecimals = 5,
    /// Update the contract description string.
    SetDescription = 6,
    /// Adjust the timestamp validity threshold.
    SetTimestampThreshold = 7,
}

/// A governance operation that has been proposed and is waiting for its timelock to expire.
///
/// Stored under [`DataKey::PendingOp`] keyed by `id`. Removed once executed or cancelled.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PendingOperation {
    /// Unique sequential identifier assigned at proposal time.
    pub id: u32,
    /// Kind of administrative change being proposed.
    pub op_type: OperationType,
    /// Address of the admin who proposed this operation.
    pub proposed_by: Address,
    /// Ledger sequence number when this operation was proposed.
    pub proposed_ledger: u32,
    /// Arbitrary encoded payload whose interpretation depends on `op_type`.
    pub data: Bytes,
    /// Priority tier that determines the required delay before execution.
    pub priority: OperationPriority,
}

/// A snapshot of the oracle's overall health, returned by `health_check()`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct HealthReport {
    /// Total number of registered oracle sources.
    pub total_sources: u32,
    /// Number of sources that are currently active (not inactive/suspended).
    pub active_sources: u32,
    /// Total number of registered assets.
    pub total_assets: u32,
    /// Number of assets that have at least one aggregate price recorded.
    pub assets_with_prices: u32,
    /// Whether the contract is currently paused (aggregation suspended).
    pub is_aggregation_paused: bool,
    /// Ledger sequence number of the most recent price aggregation, or 0 if none.
    pub last_aggregation_ledger: u32,
    /// Number of assets whose latest price is stale (older than `resolution` seconds).
    /// Always 0 when `resolution` is 0 (staleness checking disabled).
    pub stale_price_count: u32,
    /// Number of sources currently marked as suspended or inactive.
    pub suspended_source_count: u32,
}

/// Optional metadata that can be attached to a registered asset.
///
/// Stored under [`DataKey::AssetMetadata`] and managed via `set_asset_metadata`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AssetMetadata {
    /// Human-readable name of the asset (e.g. `"Wrapped Bitcoin"`).
    pub name: String,
    /// Trading symbol of the asset (e.g. `"WBTC"`).
    pub symbol: String,
    /// Optional override for the number of decimals used by this asset's token contract.
    /// When `None`, the contract-wide decimal setting applies.
    pub decimals: Option<u32>,
    /// Logo URI of the asset.
    pub logo_uri: String,
}

/// Helper struct for batch asset metadata updates.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AssetMetadataUpdate {
    pub asset: Address,
    pub name: String,
    pub symbol: String,
    pub decimals: Option<u32>,
    pub logo_uri: String,
}

/// A single admin operation within a batch, identified by type and its encoded payload.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BatchOperation {
    /// Numeric discriminant matching [`OperationType`] (0–7).
    pub op_type: u32,
    /// Encoded payload for the operation (same encoding as single [`PendingOperation`]).
    pub data: Bytes,
}

/// A pending batch of admin operations waiting for its timelock to expire.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PendingBatch {
    /// Unique sequential identifier assigned at proposal time.
    pub id: u32,
    /// Address of the admin who proposed the batch.
    pub proposed_by: Address,
    /// Ledger when the batch was proposed.
    pub proposed_ledger: u32,
    /// Ordered list of operations to execute atomically.
    pub operations: Vec<BatchOperation>,
}

/// Status of an in-progress storage migration.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum MigrationStatus {
    /// Migration has been started but not yet completed.
    InProgress = 0,
    /// Migration completed successfully.
    Completed = 1,
}

/// Tracks progress of a storage migration from one version to the next.
///
/// Stored under [`DataKey::MigrationState`] while a migration is running.
/// Removed once the migration completes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MigrationState {
    /// Storage version being migrated from.
    pub from_version: u32,
    /// Storage version being migrated to.
    pub to_version: u32,
    /// Index of the next item to process (supports pause/resume).
    pub cursor: u32,
    /// Ledger when the migration was started.
    pub started_ledger: u32,
    /// Current migration status.
    pub status: MigrationStatus,
}

// =============================================================================
// #186 — Adaptive Heartbeat / Liveness Detection
// =============================================================================

/// Liveness health status of an oracle source.
///
/// Returned by `get_source_health(source)`. Each variant encodes progressively
/// worse liveness signals.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SourceHealthStatus {
    /// Source is submitting heartbeats and prices within the adaptive interval.
    Healthy = 0,
    /// Source has missed one or more heartbeats but is still within the allowed window.
    /// The inner `u32` is the consecutive-miss count.
    Degraded = 1,
    /// Source has exceeded the consecutive-miss threshold and is marked inactive.
    Inactive = 2,
    /// Source was automatically removed after exceeding `max_inactive_ledgers`.
    AutoRemoved = 3,
}

// =============================================================================
// #187 — Commit-Reveal MEV Resistance
// =============================================================================

/// A committed (but not yet revealed) price submission.
///
/// Stored in temporary storage under [`DataKey::PriceCommit`] keyed by
/// `(asset, source, round_ledger)`. Expires after `commit_window + reveal_window`
/// ledgers to bound storage growth.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceCommit {
    /// sha256(price_bytes || salt || round_ledger_bytes) as a 32-byte hash.
    pub hash: BytesN<32>,
    /// Ledger sequence number when this commit was submitted (= the round's start ledger).
    pub committed_ledger: u32,
    /// Address of the source that made this commit.
    pub source: Address,
    /// Address of the asset this commit is for.
    pub asset: Address,
    /// Whether this commit has been revealed (prevents double-reveal).
    pub revealed: bool,
}

// =============================================================================
// #188 — Economic Finality Gadget
// =============================================================================

/// Finality status of an aggregated price.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum FinalityStatus {
    /// Price is awaiting the finality window. Inner `u32` = ledger it becomes final.
    Pending = 0,
    /// Price has passed the finality window without retraction — immutable.
    Finalized = 1,
    /// Price was retracted by admin before finalization (reorg protection).
    Retracted = 2,
}

/// A price aggregation result that is in the pending-finality window.
///
/// Stored under [`DataKey::PendingFinality`] keyed by `(asset, committed_ledger)`.
/// After `finality_ledgers` pass, it transitions to [`DataKey::FinalizedPrice`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PendingFinalityEntry {
    /// The aggregated price value (scaled by `10^decimals`).
    pub price: i128,
    /// Unix timestamp of the aggregation.
    pub timestamp: u64,
    /// Number of sources that contributed.
    pub num_sources: u32,
    /// Decimal precision applied to `price`.
    pub decimals: u32,
    /// Ledger at which this price was first aggregated.
    pub committed_ledger: u32,
    /// Ledger after which this price is considered finalized (= committed_ledger + finality_ledgers).
    pub finality_ledger: u32,
    /// Current status.
    pub status: FinalityStatus,
    /// Ledger hash recorded at `committed_ledger` — used for reorg detection.
    pub ledger_hash: BytesN<32>,
}

/// An immutable, finalized price record.
///
/// Written to [`DataKey::FinalizedPrice`] when a [`PendingFinalityEntry`] passes
/// `finality_ledger` without retraction.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FinalizedPrice {
    /// The finalized aggregated price.
    pub price: i128,
    /// Unix timestamp of the finalized aggregation.
    pub timestamp: u64,
    /// Number of contributing sources.
    pub num_sources: u32,
    /// Decimal precision.
    pub decimals: u32,
    /// Ledger at which this price was originally aggregated.
    pub committed_ledger: u32,
    /// Ledger at which finality was confirmed.
    pub finalized_ledger: u32,
}

// =============================================================================
// #171 — Source Reputation & Slashing
// =============================================================================

/// Staking record for an oracle source.
///
/// Stored under [`DataKey::SourceStake`] keyed by source address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceStakeRecord {
    /// Locked stake amount in stroops.
    pub amount: i128,
    /// Ledger at which the stake was last updated.
    pub last_updated_ledger: u32,
}

// =============================================================================
// #172 — Cross-Asset Correlation
// =============================================================================

/// Acceptable ratio band between two correlated assets.
///
/// The ratio is computed as `price_base * RATIO_PRECISION / price_quote` and must
/// fall within `[min_ratio, max_ratio]`. All values are scaled by `RATIO_PRECISION`
/// (10^7) to avoid floating-point arithmetic.
///
/// Stored under [`DataKey::CorrelationBand`] keyed by `(base_asset, quote_asset)`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CorrelationBand {
    /// Minimum acceptable ratio (scaled by 10^7).
    pub min_ratio: u128,
    /// Maximum acceptable ratio (scaled by 10^7).
    pub max_ratio: u128,
    /// Whether this correlation check is currently active.
    pub enabled: bool,
}

/// A registered correlation pair for enumeration purposes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CorrelationPair {
    pub base_asset: Address,
    pub quote_asset: Address,
}

// =============================================================================
// #173 — Tiered Consumer Access
// =============================================================================

/// Consumer access tier.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum ConsumerTier {
    /// Free tier: 10 queries/ledger, data up to 1-hour stale.
    Free = 0,
    /// Basic tier: 100 queries/ledger, max 30-second fresh data.
    Basic = 1,
    /// Premium tier: unlimited queries/ledger, real-time data.
    Premium = 2,
}

/// Per-consumer tier, quota, and subscription state.
///
/// Stored under [`DataKey::ConsumerInfo`] keyed by consumer address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ConsumerInfo {
    /// Current access tier.
    pub tier: ConsumerTier,
    /// Ledger-based subscription expiration. 0 = no active subscription.
    pub subscription_expiry_ledger: u32,
    /// Unix timestamp-based subscription expiration. 0 = no active subscription.
    pub subscription_expiry_ts: u64,
    /// Number of queries consumed in the current ledger.
    pub queries_this_ledger: u32,
    /// Ledger sequence for which `queries_this_ledger` was last reset.
    pub quota_reset_ledger: u32,
}

// =============================================================================
// #174 — On-Chain Alert Subscriptions
// =============================================================================

/// An alert subscription record.
///
/// Stored under [`DataKey::AlertSubscription`] keyed by `(consumer, asset)`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AlertSubscription {
    /// Address of the subscriber (consumer contract or account).
    pub consumer: Address,
    /// Asset being monitored.
    pub asset: Address,
    /// Price movement threshold in basis points (100 bps = 1%) that triggers an alert.
    pub threshold_bps: u32,
    /// Contract address to invoke when the threshold is breached.
    pub callback_contract: Address,
    /// Function selector (Symbol) on the callback contract to call.
    pub callback_fn: Symbol,
    /// Ledger at which this subscription was created or last renewed.
    pub created_ledger: u32,
    /// TTL in ledgers; subscription expires at `created_ledger + ttl`.
    pub ttl_ledgers: u32,
}

// =============================================================================
// Off-chain relayer network integration
// =============================================================================

/// Metadata stored for each admin-approved relayer.
///
/// Stored under [`DataKey::ApprovedRelayer`] keyed by relayer address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RelayerInfo {
    /// Human-readable display name for this relayer.
    pub name: String,
    /// Ledger sequence number when the relayer was approved by the admin.
    pub approved_at_ledger: u32,
}

/// A source-authorized relayer delegation grant.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceRelayerDelegation {
    /// Source that granted permission.
    pub source: Address,
    /// Relayer that is allowed to submit on the source's behalf.
    pub relayer: Address,
    /// Monotonic nonce of the signed delegation message.
    pub nonce: u64,
    /// Ledger sequence at which this delegation expires and becomes invalid.
    pub expiration_ledger: u32,
}

/// A single (source, asset, price, timestamp) leg of a batch relayed submission (#264).
///
/// Each leg is independently authorized by its `source` — the relayer bundles one
/// pre-signed authorization entry per leg alongside its own signature. `priority_fee`
/// implements the relayer fee market (#266): legs must be ordered by non-increasing
/// `priority_fee` within the batch, and the source's signature covers this exact value,
/// so a relayer cannot alter it after the fact without invalidating the signature.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RelayedSubmission {
    /// Address of the oracle source whose price is being relayed.
    pub source: Address,
    /// Contract address of the asset being priced.
    pub asset: Address,
    /// Raw price value scaled by `10^decimals`. Must be > 0.
    pub price: i128,
    /// Unix timestamp (seconds) of the price observation.
    pub timestamp: u64,
    /// Priority fee (in stroops) the source is willing to pay for prioritized processing.
    pub priority_fee: u128,
}

// =============================================================================
// #265 — Relayer Performance Bonds
// =============================================================================

/// Reasons a relayer failure incident may be recorded, used as slash grounds (#265).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum RelayerFailureReason {
    /// Relayer submitted a price on behalf of a source without valid authorization.
    UnauthorizedPrice = 0,
    /// Relayer submitted an otherwise invalid/rejected price.
    InvalidSubmission = 1,
    /// Any other operator-attested misbehavior.
    Other = 2,
}

// =============================================================================
// #267 — Relayer Dashboard
// =============================================================================

/// Per-asset submission breakdown for a relayer, part of [`RelayerDashboard`] (#267).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RelayerAssetStat {
    /// Asset contract address.
    pub asset: Address,
    /// Number of successful submissions relayed for this asset.
    pub submissions: u64,
    /// Successful submissions for this asset (mirrors `submissions` for compatibility).
    pub successful_submissions: u64,
    /// Reported failure incidents recorded for this asset.
    pub failed_submissions: u32,
    /// Success rate in basis points for this asset: `10_000 * successful / total`.
    pub success_rate_bps: u32,
    /// Average latency in seconds for this asset's successful submissions.
    pub avg_latency_seconds: u64,
}

/// Aggregated operational dashboard for a relayer (#267).
///
/// Returned by `get_relayer_dashboard`. Combines volume, accuracy, latency, fee/reward
/// earnings, and a comparative percentile rank against every other approved relayer.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RelayerDashboard {
    /// The relayer this dashboard describes.
    pub relayer: Address,
    /// Total successful relayed submissions (single + batch legs).
    pub total_submissions: u64,
    /// Total reported failure incidents (see [`RelayerFailureReason`]).
    pub failed_submissions: u32,
    /// Success rate in basis points: `10_000 * successful / (successful + failed)`.
    pub success_rate_bps: u32,
    /// Estimated submissions per day, averaged over the relayer's approved lifetime.
    pub submissions_per_day: u64,
    /// Average latency in seconds between observation timestamp and ledger close time.
    pub avg_latency_seconds: u64,
    /// Recent successful submission timestamps used to reconstruct a submission history.
    pub submission_history: Vec<u64>,
    /// Approximate latency percentile map keyed by percentage (e.g. 50, 90, 95, 99).
    pub latency_percentiles: Map<u32, u64>,
    /// Accumulated flat + priority fee earnings (in stroops).
    pub fee_earnings: i128,
    /// Accumulated accuracy-weighted reward earnings (in stroops).
    pub reward_earnings: i128,
    /// Currently deposited performance bond (in stroops).
    pub bond_deposited: i128,
    /// Percentile rank (0-100) of `total_submissions` among all approved relayers.
    pub percentile_rank: u32,
    /// Per-asset submission breakdown.
    pub per_asset: Vec<RelayerAssetStat>,
}

// =============================================================================
// Cross-reference oracle checks
// =============================================================================

/// A registered external oracle contract used for cross-reference price checks.
///
/// Stored under [`DataKey::ReferenceOracle`] keyed by the oracle's contract address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferenceOracleEntry {
    /// Contract address of the external oracle.
    pub contract_id: Address,
    /// Maps our asset addresses to the corresponding asset addresses used by the reference oracle.
    pub asset_mapping: Map<Address, Address>,
}

/// The result of a cross-reference price comparison for a single asset.
///
/// Returned by `get_cross_reference`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CrossReferenceResult {
    /// Our current aggregated price for the asset.
    pub our_price: i128,
    /// Price reported by the reference oracle for the same asset.
    pub ref_price: i128,
    /// Absolute deviation between the two prices expressed in basis points (1 % = 100 bps).
    pub deviation_bps: u32,
    /// Contract address of the reference oracle that provided `ref_price`.
    pub ref_contract: Address,
}

// =============================================================================
// #210 — Progressive Disqualification / Demerits System
// =============================================================================

/// Progressive disqualification status of an oracle source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DisqualificationStatus {
    Active = 0,
    Warning = 1,
    Probation = 2,
    Disqualified = 3,
}

/// State tracking demerits and progressive disqualification status for a source.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceDemeritState {
    pub demerits: u32,
    pub status: DisqualificationStatus,
    pub status_updated_ledger: u32,
}

/// Configurations for progressive disqualification thresholds.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DemeritConfig {
    pub warning_threshold: u32,
    pub probation_threshold: u32,
    pub disqualified_threshold: u32,
    pub cooldown_ledgers: u32,
}

// =============================================================================
// #207 — Multi-sig Source Registration Governance
// =============================================================================

/// Configuration for source registration multi-sig governance.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceGovernance {
    pub approvers: Vec<Address>,
    pub threshold: u32,
}

/// A proposal to register a new source.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceProposal {
    pub id: u32,
    pub source: Address,
    pub name: String,
    pub approvals: Vec<Address>,
    pub executed: bool,
}

// =============================================================================
// #208 — Source Geolocation & Decentralization Metrics
// =============================================================================

/// Geolocation and provider tags for an oracle source.
///
/// #399 extends the original #208 triple (`region`, `provider`, `jurisdiction`)
/// with three independence axes: `infra` (hosting/infrastructure failure domain,
/// e.g. cloud + region + ASN), `upstream` (upstream data origin/feed the source
/// mirrors), and `owner` (operating entity / funding owner for Sybil detection).
/// Older stored entries pre-#399 only carry the first three fields; readers
/// must treat missing new fields as `"unknown"` (see `source_diversity`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceGeoMetadata {
    pub region: String,
    pub provider: String,
    pub jurisdiction: String,
    pub infra: String,
    pub upstream: String,
    pub owner: String,
}

/// Decentralization and concentration report for registered sources.
///
/// Legacy #208 report — preserved unchanged for backward compatibility.
/// New code should prefer [`SourceDiversityReport`] (`get_source_diversity`),
/// which measures effective independence instead of raw label counts.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DecentralizationReport {
    pub region_hhi: u32,
    pub provider_hhi: u32,
    pub jurisdiction_hhi: u32,
    pub overall_score: u32,
}

// =============================================================================
// #399 — Source diversity: effective independence (hardened revision)
// =============================================================================

/// Effective-independence diversity report for the active source set.
///
/// Measures failure-domain concentration, NOT jurisdiction labels. Two sources
/// are independent only if they differ on ALL of (`infra`, `upstream`, `owner`).
/// Sharing any one of those axes means a single cloud outage, upstream feed
/// compromise, or operator key/funding failure can take both down at once.
///
/// See `docs/source-diversity.md` for the formal definition, assumptions, and
/// the explicit list of outcomes this metric CANNOT detect.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceDiversityReport {
    /// Raw registered (active) source count — nominal diversity.
    pub raw_count: u32,
    /// Number of distinct (`infra`, `upstream`, `owner`) failure domains.
    /// This is the effective independent source count. Always `<= raw_count`.
    pub effective_independent_count: u32,
    /// HHI (0–10000) per axis over the active set. 10000 = full concentration.
    pub region_hhi: u32,
    pub provider_hhi: u32,
    pub jurisdiction_hhi: u32,
    pub infra_hhi: u32,
    pub upstream_hhi: u32,
    pub owner_hhi: u32,
    /// `10000 - avg(hhi over 6 axes)`. Higher = more diverse.
    pub overall_score: u32,
    /// Size of the single largest failure-domain group.
    pub largest_domain_size: u32,
    /// True when `effective_independent_count < min_effective` OR any axis
    /// HHI exceeds `max_hhi_per_axis` (see [`DiversityThresholds`]).
    pub is_low_diversity: bool,
}

/// Alert thresholds for source-diversity monitoring.
///
/// Stored under [`DataKey::DiversityThresholds`]. Defaults are conservative:
/// at least 3 effective domains and no axis more concentrated than HHI 5000.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DiversityThresholds {
    /// Minimum acceptable `effective_independent_count`.
    pub min_effective_sources: u32,
    /// Maximum acceptable HHI on ANY single axis (0–10000).
    pub max_hhi_per_axis: u32,
}

// =============================================================================
// Missing types required by feature modules
// =============================================================================

/// Admin operation type discriminant for operation limiting (#238).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AdminOperationType {
    AddSource = 0,
    RemoveSource = 1,
    RegisterAsset = 2,
    UnregisterAsset = 3,
    SetDecimals = 4,
    SetResolution = 5,
}

/// Per-operation-type daily limit configuration (#238).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AdminOpLimit {
    pub daily_limit: u32,
    /// Ledger when this limit config was set.
    pub set_ledger: u32,
}

/// AMM pool data for the constant-product oracle AMM (#180).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AmmPool {
    /// Address of token X in the pool.
    pub asset_x: Address,
    /// Address of token Y in the pool.
    pub asset_y: Address,
    /// Reserve of token X in the pool (scaled).
    pub reserve_x: u128,
    /// Reserve of token Y in the pool (scaled).
    pub reserve_y: u128,
    /// Constant product k = reserve_x * reserve_y.
    pub k: u128,
    /// Whether the pool is currently accepting swaps.
    pub enabled: bool,
    /// Fee in basis points applied to each swap (e.g., 30 = 0.3%).
    pub fee_bps: u32,
}

/// A price challenge record (#235).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Challenge {
    /// Unique challenge identifier.
    pub id: u32,
    /// Asset being challenged.
    pub asset: Address,
    /// Address of the challenger.
    pub challenger: Address,
    /// Challenger's claimed correct price.
    pub expected_price: i128,
    /// Arbitrary proof bytes.
    pub proof_data: Bytes,
    /// Ledger when the challenge was submitted.
    pub challenged_ledger: u32,
    /// Whether the challenge has been resolved.
    pub is_resolved: bool,
    /// Whether the challenge was deemed valid upon resolution.
    pub is_valid: bool,
    /// Reward amount credited on valid resolution.
    pub reward_amount: i128,
}

/// Price event payload for cross-chain relay (#182).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceEventPayload {
    /// Aggregated price.
    pub price: i128,
    /// Unix timestamp of the price.
    pub timestamp: u64,
    /// Ledger sequence at which the event was recorded.
    pub ledger_sequence: u32,
}

/// Minimal Stellar ledger header fields needed for cross-chain light-client verification (#182).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StellarHeader {
    /// Ledger sequence number.
    pub ledger_sequence: u32,
    /// 32-byte hash of the transaction set.
    pub tx_set_hash: BytesN<32>,
    /// 32-byte hash of the bucket list.
    pub bucket_list_hash: BytesN<32>,
    /// Expected header digest for consistency check.
    pub expected_hash: BytesN<32>,
}

/// Asset pricing type for exotic assets (#177).
/// Each variant carries the data needed to compute the asset's fair value.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AssetType {
    /// Directly priced asset (standard oracle feed).
    Direct,
    /// LP token: (reserve0, reserve1, total_supply).
    LPToken(u128, u128, u128),
    /// Basket/index: (component addresses, weights).
    Index(Vec<Address>, Vec<u32>),
    /// Options contract: (underlying asset, strike, expiry_timestamp, is_call).
    Option(Address, u128, u64, bool),
}

/// Configuration for an exotic asset's fair-value pricing (#177).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AssetPricingConfig {
    /// Category of the exotic asset.
    pub asset_type: AssetType,
    /// Whether this configuration is enabled.
    pub enabled: bool,
    /// Volatility in basis points (used for option pricing).
    pub volatility_bps: u32,
}

/// Fee market submission entry (#176).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeeMarketSubmission {
    /// Submitting oracle source address.
    pub source: Address,
    /// Asset being priced.
    pub asset: Address,
    /// Submitted price.
    pub price: i128,
    /// Submitted timestamp.
    pub timestamp: u64,
    /// Priority fee attached (in stroops-equivalent).
    pub priority_fee: u128,
    /// Ledger when submitted.
    pub submitted_ledger: u32,
}

/// Ordered pending-submission queue for the fee market (#176).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PendingFeeSubmissions {
    /// Submissions ordered by (priority_fee DESC, timestamp ASC).
    pub submissions: Vec<FeeMarketSubmission>,
}

/// Multi-sig governance operation (#178).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MultiSigOperation {
    /// Unique sequential ID.
    pub id: u32,
    /// Operation type discriminant.
    pub op_type: OperationType,
    /// Encoded payload.
    pub data: Bytes,
    /// Addresses that have approved this operation.
    pub approvals: Vec<Address>,
    /// Number of approvals required to reach quorum.
    pub required_approvals: u32,
    /// Ledger when the operation was first proposed.
    pub proposed_ledger: u32,
    /// Address of the proposer.
    pub proposed_by: Address,
    /// Ledger when quorum was reached and timelock started (0 = not yet).
    pub timelock_start_ledger: u32,
    /// Linked-list next pointer (0 = tail).
    pub next_op_id: u32,
}

/// A guardian-initiated admin key recovery process (#245).
///
/// Stored under [`DataKey::PendingRecovery`] while a recovery is in flight.
/// Removed once cancelled by the admin or executed.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct GuardianRecovery {
    /// Address that guardians are proposing to install as the new admin.
    pub new_admin: Address,
    /// Guardians that have approved this recovery so far.
    pub approvals: Vec<Address>,
    /// Ledger sequence number when the initiating guardian first proposed this recovery.
    pub initiated_ledger: u32,
    /// Ledger sequence number when the N-of-M guardian threshold was reached and the
    /// cancellation-window delay started. `0` means the threshold has not been reached yet.
    pub ready_ledger: u32,
}

/// Per-asset decimal precision configuration (#227).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AssetDecimalConfig {
    /// Number of decimal places for this asset.
    pub decimals: u32,
    /// Whether this configuration is active.
    pub enabled: bool,
    /// Ledger when this config was set.
    pub set_ledger: u32,
}

/// Source rotation schedule for an asset (#206).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceRotationSchedule {
    /// Ledger interval between rotations.
    pub rotation_interval: u32,
    /// Ledger of the next scheduled rotation.
    pub next_rotation_ledger: u32,
    /// Overlap period in ledgers (old+new sources both active during transition).
    pub overlap_period: u32,
    /// Whether rotation is currently enabled.
    pub enabled: bool,
}

/// Off-chain state channel for high-frequency updates (#179).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StateChannel {
    /// Address of the oracle source that opened the channel.
    pub source: Address,
    /// Deposit amount locked in the channel (stroops).
    pub deposit: i128,
    /// Current nonce (highest processed batch sequence number).
    pub nonce: u64,
    /// Last confirmed price via the channel.
    pub last_price: u128,
    /// Last confirmed timestamp via the channel.
    pub last_timestamp: u64,
    /// Unix timestamp after which a dispute can be raised.
    pub dispute_timeout: u64,
    /// Whether the channel is closed.
    pub is_closed: bool,
    /// XLM/token contract address used for the deposit.
    pub token_contract: Address,
}

/// Aggregation round metadata for VDF sampler (#VDF).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AggregationRound {
    /// Round sequence number.
    pub round_id: u32,
    /// Ledger when this round started.
    pub start_ledger: u32,
    /// Ledger when this round ended (0 if in progress).
    pub end_ledger: u32,
    /// Ledger when this round was created.
    pub created_ledger: u32,
}

/// Groth16 verifying key for ZK proof verification (#175).
/// Fields are stored as flat byte arrays to avoid BN254 point type complexity.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Groth16VerifyingKey {
    /// Number of IC points (= public_inputs + 1).
    pub ic_len: u32,
    /// Flat concatenation of IC points (64 bytes each, x-coord || y-coord).
    pub ic_bytes: Bytes,
    /// Pre-computed pairing bytes for the verification equation.
    pub pairing_precomp: Bytes,
}

/// Groth16 ZK proof for off-chain price attestation (#175).
/// Points stored as flat byte arrays: 64 bytes each for A/C, 128 bytes for B.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Groth16Proof {
    /// A point (64 bytes).
    pub a: Bytes,
    /// B point (128 bytes).
    pub b: Bytes,
    /// C point (64 bytes).
    pub c: Bytes,
    /// Fiat-Shamir verification tag (32 bytes).
    pub fs_check: BytesN<32>,
}

/// ZK-verified price attestation (#175).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ZkPriceAttestation {
    /// Asset address.
    pub asset: Address,
    /// Attested price.
    pub price: i128,
    /// Unix timestamp.
    pub timestamp: u64,
    /// Public signals for the proof.
    pub public_signals: Vec<BytesN<32>>,
    /// The Groth16 proof.
    pub proof: Groth16Proof,
}

/// Snapshot of core global oracle configuration parameters.
///
/// Captured before each successful core-parameter mutation so an admin can
/// roll back to a known-good state via `rollback_config`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ConfigSnapshot {
    /// Monotonically increasing snapshot version (never reused).
    pub version: u32,
    /// Ledger sequence when this snapshot was taken.
    pub ledger: u32,
    /// Unix timestamp when this snapshot was taken.
    pub timestamp: u64,
    /// Minimum contributing sources required for aggregation.
    pub min_sources_required: u32,
    /// Maximum retained price-history entries per asset.
    pub max_history_length: u32,
    /// SEP-40 resolution window in seconds.
    pub resolution: u32,
    /// Global decimal precision.
    pub decimals: u32,
    /// Human-readable oracle description.
    pub description: String,
    /// Aggregation method discriminant.
    pub aggregation_method: u32,
    /// Maximum allowed submission timestamp skew in seconds.
    pub timestamp_threshold: u64,
    /// Maximum allowed price deviation in basis points.
    pub max_price_deviation: u32,
    /// Circuit-breaker trip threshold in basis points.
    pub circuit_breaker_threshold: u32,
    /// Heartbeat interval in seconds.
    pub heartbeat_interval: u64,
    /// Per-asset history cap.
    pub max_history_per_asset: u32,
    /// Maximum events emitted per call.
    pub max_events_per_call: u32,
    /// Maximum sources used during aggregation (`0` = unlimited).
    pub max_aggregation_sources: u32,
    /// Aggregation cooldown in ledgers.
    pub aggregation_cooldown: u32,
    /// Minimum submission interval in ledgers.
    pub min_submission_interval: u32,
    /// Whether historical price interpolation is enabled.
    pub interpolation_enabled: bool,
    /// Maximum registered oracle sources (`0` = unlimited).
    pub max_sources: u32,
    /// Query rate limit per ledger.
    pub query_rate_limit: u32,
    /// Maximum registered assets.
    pub max_assets: u32,
    /// Whether the contract is paused.
    pub paused: bool,
    /// Timelock delay in ledgers.
    pub timelock_duration: u32,
}

/// Audit log entry for admin actions (#239).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AuditEntry {
    /// Sequential log entry ID.
    pub id: u32,
    /// Short action symbol (e.g., "add_src").
    pub action: Symbol,
    /// Admin address that performed the action.
    pub admin: Address,
    /// Arbitrary action data.
    pub data: Bytes,
    /// Ledger sequence number of this entry.
    pub ledger: u32,
    /// Unix timestamp of this entry.
    pub timestamp: u64,
    /// SHA-256 hash of the previous entry (hash chain).
    pub previous_hash: Bytes,
    /// SHA-256 hash of this entry (for chain validation).
    pub current_hash: Bytes,
}

/// RBAC role discriminant (#241).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum Role {
    /// Manage oracle sources.
    SourceManager = 0,
    /// Register/unregister assets.
    AssetManager = 1,
    /// Submit and override prices.
    PriceUpdater = 2,
    /// Modify configuration settings.
    ConfigManager = 3,
    /// Perform upgrades and admin transfers.
    UpgradeManager = 4,
}

/// Emergency pause state (#240).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EmergencyPause {
    /// Admin who triggered the pause.
    pub initiated_by: Address,
    /// Reason for the emergency pause.
    pub reason: String,
    /// Ledger when the pause was triggered.
    pub initiated_ledger: u32,
    /// Ledger after which the pause automatically expires (0 = manual only).
    pub auto_unpause_ledger: u32,
}

/// Configuration for cross-chain relay (#182).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CrossChainRelayConfig {
    /// Whether relay is enabled.
    pub enabled: bool,
    /// Quorum threshold percentage (e.g., 67 means 2/3 of validators).
    pub quorum_threshold_pct: u32,
    /// Bit-vector encoding the Merkle path direction for proof verification.
    pub merkle_path_bits: u32,
}

/// A price observation for an asset fetched from the same oracle on another chain (#226).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CrossChainPriceEntry {
    /// Raw price value scaled by `10^decimals`.
    pub price: i128,
    /// Decimal precision of `price`.
    pub decimals: u32,
    /// Identifier of the source chain (e.g. `"ethereum"`).
    pub chain_id: String,
    /// Local ledger sequence number when this observation was recorded.
    pub ledger: u32,
    /// Unix timestamp of the observation on the source chain.
    pub timestamp: u64,
}

/// A batch item for state channel high-frequency updates.
/// Each item carries a price update with strict nonce ordering.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BatchItem {
    /// Monotonically increasing nonce (must exceed channel's current nonce).
    pub nonce: u64,
    /// Price value (scaled by decimals).
    pub price: u128,
    /// Unix timestamp of the price observation.
    pub timestamp: u64,
}

// =============================================================================
// History Export (#export-history)
// =============================================================================

/// A single exported price history entry for off-chain archiving.
///
/// Mirrors [`PriceHistoryEntry`] but includes the asset address so the export
/// bundle is self-contained.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ExportedEntry {
    /// Asset address.
    pub asset: Address,
    /// Aggregated price scaled by `10^decimals`.
    pub price: i128,
    /// Unix timestamp of the snapshot.
    pub timestamp: u64,
    /// Ledger sequence number of the snapshot.
    pub ledger: u32,
    /// Number of sources that contributed.
    pub num_sources: u32,
    /// Whether this entry was produced by interpolation.
    pub is_interpolated: bool,
}

/// Result returned by `export_history`.
///
/// Contains the page of entries, a simple XOR-based data hash over all included
/// entries (for quick integrity verification off-chain), and pagination state.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ExportedHistorySnapshot {
    /// The exported price history entries (up to `limit` entries).
    pub entries: Vec<ExportedEntry>,
    /// Simple XOR-fold hash of all entry prices — a lightweight integrity token.
    /// Off-chain archivers can recompute this from the entries and compare.
    pub data_hash: u64,
    /// Ledger of the first entry in this page (0 when empty).
    pub from_ledger: u32,
    /// Ledger of the last entry in this page (0 when empty).
    pub to_ledger: u32,
    /// Total number of recorded ledgers available for this asset.
    pub total_available: u32,
    /// Cursor to pass as `from_ledger` to fetch the next page (`0` when no more pages).
    pub next_cursor: u32,
}

// =============================================================================
// Timelock Priority Queues
// =============================================================================

/// Priority tier for a timelock operation.
///
/// Each tier has its own configurable delay (in ledgers).  Lower discriminant
/// values represent more urgent tiers so that numeric comparisons are intuitive.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum OperationPriority {
    /// Immediate-ish execution with multi-sig co-sign requirement.
    /// Default delay: 1 ledger.
    Urgent = 0,
    /// Standard governance delay.
    /// Default delay: 10 ledgers (matches the pre-existing default).
    Normal = 1,
    /// Extended delay for critical, protocol-level changes.
    /// Default delay: 100 ledgers.
    LongTerm = 2,
}

// =============================================================================
// Batch Dry-Run Simulation
// =============================================================================

/// Warning flags that may be set on a simulated operation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SimulationWarning {
    /// No warnings.
    None = 0,
    /// The operation would change a parameter to an extreme value.
    ExtremeValue = 1,
    /// The operation would set min_sources below 2, weakening security.
    LowMinSources = 2,
    /// The operation would set max_history to a very large value.
    LargeHistory = 3,
    /// The operation type is unrecognised in the simulator.
    UnknownOpType = 4,
    /// The operation data is too short to decode.
    InvalidData = 5,
}

/// Result for a single operation in a simulated batch.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OperationSimulationResult {
    /// Zero-based index of this operation in the batch.
    pub index: u32,
    /// Numeric `op_type` discriminant (mirrors [`OperationType`]).
    pub op_type: u32,
    /// Human-readable description of what the operation would change.
    pub description: String,
    /// `true` when the operation would succeed given current contract state.
    pub would_succeed: bool,
    /// Any warnings raised by the simulation.
    pub warning: SimulationWarning,
}

/// Aggregate result of `simulate_batch`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BatchSimulationResult {
    /// Per-operation simulation results.
    pub results: Vec<OperationSimulationResult>,
    /// Total number of operations in the batch.
    pub total_ops: u32,
    /// Number of operations that would succeed.
    pub would_succeed_count: u32,
    /// Number of operations that raised at least one warning.
    pub warning_count: u32,
    /// `true` when *all* operations would succeed (the batch is safe to submit).
    pub all_succeed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum OperationStatus {
    Pending,
    Executed,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Operation {
    pub id: String,
    pub status: OperationStatus,
    pub depends_on: Vec<String>,
}

// ---- Pending operation types ----

/// The kind of administrative action captured in a pending operation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum OperationKind {
    AddSource,
    RemoveSource,
    RegisterAsset,
    UnregisterAsset,
    SetMinSources,
    SetMaxHistory,
    SetDecimals,
    SetDescription,
}

// ---- Template registry types ----

/// A single parameterized step inside a template.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TemplateStep {
    pub kind: OperationKind,
    /// Human-readable description of this step.
    pub description: String,
}

/// A named, reusable sequence of operation steps.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OperationTemplate {
    pub name: Symbol,
    pub description: String,
    pub steps: Vec<TemplateStep>,
    pub created_at_ledger: u32,
}

// =============================================================================
// #278 — Contract State Introspection
// =============================================================================

/// Serializable contract configuration snapshot for `oracle-state-dump`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StateDump {
    pub admin: Address,
    pub description: String,
    pub min_sources_required: u32,
    pub max_history_length: u32,
    pub decimals: u32,
    pub resolution: u32,
    pub timestamp_threshold: u64,
    pub max_deviation_bps: u32,
    pub heartbeat_interval: u64,
}

/// Statistics computed from live contract state for `oracle-state-analyze`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StateAnalysis {
    pub admin: Address,
    pub decimals: u32,
    pub min_sources_required: u32,
    pub max_history_length: u32,
    pub registered_assets: u32,
    pub registered_sources: u32,
    pub aggregate_count: u32,
    pub history_depth_avg: u32,
}

/// Field-level diff between two contract snapshots.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StateDiffEntry {
    pub field: String,
    pub left: String,
    pub right: String,
}

/// Top-level diff container returned by `oracle-state-diff`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StateDiff {
    pub contract_a: String,
    pub contract_b: String,
    pub entries: Vec<StateDiffEntry>,
}

// =============================================================================
// #280 — Stellar DEX Integration
// =============================================================================

/// A price observation read from a Stellar DEX liquidity pool.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DexPrice {
    pub asset: Address,
    pub price: i128,
    pub reserve_x: i128,
    pub reserve_y: i128,
    pub timestamp: u64,
}

// =============================================================================
// #281 — Soroswap / AMM Integration
// =============================================================================

/// AMM pool weight configuration for aggregation inclusion.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AmmWeightConfig {
    pub asset: Address,
    pub weight_bps: u32,
    pub enabled: bool,
}

/// Soroswap pool metadata used to derive a price feed.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SoroswapPool {
    pub asset_a: Address,
    pub asset_b: Address,
    pub reserve_a: i128,
    pub reserve_b: i128,
    pub fee_bps: u32,
    pub enabled: bool,
}

/// Soroswap TWAP adapter configuration for a pair.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SoroswapTwapConfig {
    pub pool: Address,
    pub asset_a: Address,
    pub asset_b: Address,
    pub min_liquidity: i128,
    pub enabled: bool,
}

/// Last reserve snapshot used to calculate a Soroswap TWAP.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SoroswapTwapSnapshot {
    pub price_cumulative: i128,
    pub timestamp: u64,
    pub reserve_a: i128,
    pub reserve_b: i128,
}

// =============================================================================
// Canonical Cross-Chain Asset Registry
// =============================================================================

/// Canonical mapping from a Stellar asset to its representation on a foreign chain.
///
/// Keyed by `(chain, foreign_address)` — see [`crate::asset_registry`]. All
/// cross-chain integrations (Axelar GMP, LayerZero, manual cross-reference
/// checks) resolve foreign asset identifiers through this single registry.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ForeignAssetMapping {
    /// The Stellar asset address this mapping resolves to.
    pub stellar_asset: Address,
    /// Canonical chain identifier (e.g. `"ethereum"`, `"polygon"`).
    pub chain: String,
    /// 32-byte canonical representation of the asset's address on `chain`
    /// (shorter addresses, e.g. 20-byte EVM addresses, are left-padded).
    pub foreign_address: BytesN<32>,
    /// Decimal precision of the price/amount as denominated on `chain`.
    pub decimals: u32,
    /// Whether this mapping is currently active. Disabled mappings are kept
    /// for history but rejected by cross-chain modules.
    pub enabled: bool,
}

// =============================================================================
// Cross-Chain Bridge Message Format (Axelar GMP / LayerZero)
// =============================================================================

/// Canonical cross-chain price update payload shared by every bridge
/// integration (Axelar GMP, LayerZero, ...), so a single wire format is
/// used regardless of which transport carried the message.
///
/// Encoded on the wire (see [`crate::bridge_common`]) as the 68-byte
/// concatenation `foreign_asset(32) || price_le(16) || decimals_le(4) ||
/// timestamp_le(8) || nonce_le(8)`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CrossChainPricePayload {
    /// Foreign-chain asset identifier, resolved via the asset registry.
    pub foreign_asset: BytesN<32>,
    /// Raw price value scaled by `10^decimals`.
    pub price: i128,
    /// Decimal precision of `price` as observed on the source chain.
    pub decimals: u32,
    /// Unix timestamp (seconds) of the price observation on the source chain.
    pub timestamp: u64,
    /// Sender-assigned nonce, carried for auditability (ordering itself is
    /// enforced by the transport, e.g. LayerZero's per-pathway nonce).
    pub nonce: u64,
}

// =============================================================================
// Missing shared types restored for build parity
// =============================================================================

/// SEP-40 style interface identifiers exposed by `get_contract_metadata`.
pub const INTERFACE_ID_SEP40: [u8; 4] = *b"SEP4";
pub const INTERFACE_ID_ADMIN: [u8; 4] = *b"ADMI";
pub const INTERFACE_ID_SOURCE_MGMT: [u8; 4] = *b"SRCM";
pub const INTERFACE_ID_SUBSCRIPTION: [u8; 4] = *b"SUBS";
pub const INTERFACE_ID_OPTIMISTIC: [u8; 4] = *b"OPTI";
pub const INTERFACE_ID_COMMIT_REVEAL: [u8; 4] = *b"CMRV";
pub const INTERFACE_ID_NATIVE_FEES: [u8; 4] = *b"NFEE";
pub const INTERFACE_ID_METADATA: [u8; 4] = *b"META";
/// Result of compacting an asset's price history (#251).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CompactionMetadata {
    pub original_count: u32,
    pub compacted_count: u32,
    pub last_compaction_ledger: u32,
    pub threshold_bps: u32,
}

/// Estimated storage footprint for a single asset's price history (#251).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageBudget {
    pub asset: Address,
    pub entry_count: u32,
    pub estimated_ttl_costs: i128,
    pub projected_monthly_cost: i128,
    pub estimated_bytes: u32,
}

/// Aggregated storage budget across all registered assets (#251).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TotalStorageBudget {
    pub asset_count: u32,
    pub total_entry_count: u32,
    pub total_estimated_ttl_costs: i128,
    pub total_projected_monthly_cost: i128,
    pub total_estimated_bytes: u32,
}

/// Deviation statistics for a source's recent price submissions.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeviationReport {
    pub avg_deviation_bps: u32,
    pub max_deviation_bps: u32,
    pub outlier_count: u32,
    /// Linear-regression slope of deviations over the sampled rounds.
    pub trend: i64,
    pub num_rounds: u32,
}

/// Consumer contract authorization mode (#304).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum ConsumerAccessMode {
    /// No restriction — all callers may query prices (default).
    Public = 0,
    /// Only explicitly authorized consumers may query prices.
    AllowedOnly = 1,
    /// All consumers may query prices except those explicitly blocked.
    BlockedOnly = 2,
}

/// Latest bridged price observation for a non-Stellar asset pair (#282).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BridgedPrice {
    pub asset: Address,
    pub price: i128,
    pub timestamp: u64,
    pub decimals: u32,
    pub source_contract: Address,
}

/// Bridge oracle configuration for a (source_asset, target_asset) pair (#282).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BridgeOracleConfig {
    pub source_asset: Address,
    pub target_asset: Address,
    pub oracle_contract: Address,
    pub decimals: u32,
}

/// Stellar ecosystem metadata registry entry (#285).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EcosystemMetadata {
    pub contract_id: Address,
    pub name: String,
    pub description: String,
    pub version: String,
    pub feeds: Vec<FeedMetadata>,
    pub registered_at: u64,
}

/// Feed metadata registered in the ecosystem directory (#285).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeedMetadata {
    pub asset: Address,
    pub symbol: String,
    pub description: String,
}

/// Source-to-DID identity link (#283).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceDidLink {
    pub source: Address,
    pub did: Address,
    pub verified: bool,
    pub verified_at: u64,
}

/// Current Wormhole guardian set (Ed25519 public keys) and rotation index.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WormholeGuardianSet {
    pub guardians: Vec<BytesN<32>>,
    pub set_index: u32,
}

/// Decoded Wormhole price payload: `price(16) || decimals(4) || timestamp(8)`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WormholePricePayload {
    pub price: i128,
    pub decimals: u32,
    pub timestamp: u64,
}

/// A Wormhole VAA (Verified Action Approval) with Ed25519 guardian signatures.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WormholeVaa {
    pub emitter_chain: u32,
    pub emitter_address: BytesN<32>,
    pub sequence: u64,
    pub payload: Bytes,
    pub signatures: Vec<BytesN<64>>,
    pub guardian_indices: Vec<u32>,
}

/// Contract-level metadata exposed via `get_contract_metadata` (SEP-40 style).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ContractMetadata {
    pub name: String,
    pub version: String,
    pub description: String,
    pub admin: Address,
    pub decimals: u32,
    pub supported_interfaces: Vec<BytesN<4>>,
}

/// A batch read request for [`crate::batch_storage`] (#295).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageBatchRequest {
    pub key: DataKey,
    pub tier: StorageTier,
}

/// A single result from a batch storage read (#295).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageBatchResult {
    pub key: DataKey,
    pub tier: StorageTier,
    pub exists: bool,
    pub value_json: Option<String>,
}

/// Storage tier selector for batch reads (#295).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum StorageTier {
    Persistent = 0,
    Temporary = 1,
    Instance = 2,
}

/// External submission proof attached to a price submission (#296).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceProof {
    pub proof_type: ProofType,
    pub payload_hash: Bytes,
    pub signature: Bytes,
    pub signer_count: u32,
}

/// Supported external proof types (#296).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum ProofType {
    CexSignedResponse = 0,
    DexTrade = 1,
    MultiSigAttestation = 2,
}

/// Per-asset external proof requirement (#296).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AssetProofRequirement {
    AnyOrNone = 0,
    RequireCex = 1,
    RequireDex = 2,
    RequireMultiSig = 3,
}

/// A deduplicated alert incident: equivalent alerts for the same
/// `(incident, asset, source)` group fold into one record (#624).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlertIncident {
    pub incident: Symbol,
    pub asset: Address,
    pub source: Symbol,
    /// Highest severity seen for the group.
    pub severity: AlertSeverity,
    /// Number of occurrences folded into this incident.
    pub event_count: u32,
    pub first_ledger: u32,
    pub last_ledger: u32,
    /// `false` once the incident has been resolved.
    pub active: bool,
}

/// One recorded occurrence inside an [`AlertIncident`], kept for audit (#624).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlertOccurrence {
    pub ledger: u32,
    /// `AlertSeverity` discriminant.
    pub severity: u32,
    pub movement_bps: u32,
}

/// Result of a governance-event completeness audit over the admin audit log
/// (#659). `complete` is `true` only when every count is zero.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceAuditReport {
    pub complete: bool,
    /// Entries checked.
    pub total_events: u32,
    /// Entries absent from storage.
    pub missing_events: u32,
    /// Entries whose stored hash does not match their contents.
    pub malformed_events: u32,
    /// Entries not linked to the previous entry's hash.
    pub unlinked_events: u32,
}

/// Severity classification for price-movement alerts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AlertSeverity {
    Info = 0,
    Warning = 1,
    Critical = 2,
    Emergency = 3,
}

/// Alert routing channel for a severity classification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AlertChannel {
    Dashboard = 0,
    Page = 1,
}

/// Basis-point thresholds used to classify price movement severity.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SeverityThresholds {
    pub warning_bps: u32,
    pub critical_bps: u32,
    pub emergency_bps: u32,
}

/// Rolling contribution-quality record for a (source, asset) pair.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ContribQualityRecord {
    pub source: Address,
    pub asset: Address,
    pub composite_score_avg: u32,
    pub last_round_score: u32,
    pub avg_accuracy_score: u32,
    pub avg_timeliness_score: u32,
    pub avg_consistency_score: u32,
    pub rounds_counted: u32,
    pub last_updated_ledger: u32,
}

/// A consumer's callback registration for a price update (#297).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CallbackRegistration {
    pub consumer: Address,
    pub callback_contract: Address,
    pub method: Symbol,
    pub active: bool,
}

/// Token-based subscription deposit record for a consumer (#294).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TokenSubscriptionRecord {
    pub start_timestamp: u64,
    pub expiry_timestamp: u64,
    pub deposited_amount: i128,
}

/// Partial aggregation policy; `None` fields inherit from the next layer.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PolicyOverride {
    /// Aggregation method (0..=4, see `AggregationMethod`).
    pub method: Option<u32>,
    /// Minimum contributing sources (quorum).
    pub min_sources: Option<u32>,
    /// Maximum submission age in seconds.
    pub freshness_secs: Option<u64>,
    /// Maximum deviation from the median in basis points.
    pub max_deviation_bps: Option<u32>,
}

/// Fully resolved aggregation policy with the layer that supplied each field
/// (0 = global default, 1 = asset class, 2 = asset override).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EffectivePolicy {
    pub method: u32,
    pub min_sources: u32,
    /// 0 = no freshness limit.
    pub freshness_secs: u64,
    /// 0 = deviation filter disabled.
    pub max_deviation_bps: u32,
    pub method_layer: u32,
    pub min_sources_layer: u32,
    pub freshness_layer: u32,
    pub max_deviation_layer: u32,
}

/// Linear freshness decay: full weight at age 0, `min_weight` at `window_secs`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FreshnessCurve {
    pub window_secs: u64,
    pub min_weight: u32,
}

/// Raw and freshness-weighted medians plus the weight applied to each source.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WeightedAggregate {
    pub raw_median: i128,
    pub weighted_median: i128,
    pub sources: soroban_sdk::Vec<Address>,
    pub weights: soroban_sdk::Vec<u32>,
}

/// Interquartile confidence band around an aggregate (#476). All values use
/// the aggregate's `decimals`; see `docs/confidence-bands.md`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ConfidenceBand {
    pub lower: i128,
    pub upper: i128,
    pub median: i128,
    pub num_sources: u32,
    pub decimals: u32,
    pub low_confidence: bool,
}

/// Two-tier price bounds for an asset (#484).
///
/// Ordering is validated on write: `0 < hard_min <= soft_min` and
/// `soft_max <= hard_max`. A value outside `[soft_min, soft_max]` is clamped
/// and flagged; a value outside `[hard_min, hard_max]` is rejected outright.
/// See `docs/price-bounds-tiers.md`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BoundsTier {
    /// Soft lower bound: an aggregate below it is clamped up to it.
    pub soft_min: i128,
    /// Soft upper bound: an aggregate above it is clamped down to it.
    pub soft_max: i128,
    /// Hard lower bound: an aggregate below it is rejected, not published.
    pub hard_min: i128,
    /// Hard upper bound: an aggregate above it is rejected, not published.
    pub hard_max: i128,
}

/// Consumer-visible outcome of the bound check for the latest aggregate (#484).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BoundStatus {
    /// The raw, pre-clamp aggregate.
    pub raw_price: i128,
    /// The published value (clamped when `clamped` is true).
    pub price: i128,
    /// True when the published value was clamped to a soft bound.
    pub clamped: bool,
    /// True when the raw aggregate was outside the hard bounds and rejected.
    pub rejected: bool,
    /// Consumer-visible reason code (see `BoundReason`).
    pub reason_code: u32,
    /// Ledger at which the decision was taken.
    pub ledger: u32,
}

/// Reason codes carried by [`BoundStatus::reason_code`] (#484).
///
/// `0` is the only value that means "in bounds"; every other value is a
/// degradation or failure that a consumer is expected to handle explicitly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum BoundReason {
    /// The aggregate lies inside the soft bounds.
    InBounds = 0,
    /// Clamped up to `soft_min`.
    ClampedToSoftMin = 1,
    /// Clamped down to `soft_max`.
    ClampedToSoftMax = 2,
    /// Rejected: below `hard_min`.
    RejectedBelowHardMin = 3,
    /// Rejected: above `hard_max`.
    RejectedAboveHardMax = 4,
}

/// Quorum-within-window deferral policy for an asset (#485).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeferralPolicy {
    /// Submissions required inside the window before publication is allowed.
    pub quorum: u32,
    /// Length of the submission window, in seconds.
    pub window_secs: u64,
    /// Hard bound on how long publication may stay deferred, in seconds.
    pub max_defer_secs: u64,
}

/// Publication lifecycle of a deferrable asset (#485).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum PublicationState {
    /// No aggregate has ever been published for the asset.
    Absent = 0,
    /// Submissions exist but quorum has not been reached inside the window.
    Deferred = 1,
    /// A quorum-backed aggregate is live.
    Published = 2,
    /// Deferral outlived `max_defer_secs`; the asset is starved.
    Stale = 3,
}

/// Deferral state exposed to consumers, with the missing-source count (#485).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PublicationStatus {
    /// Current lifecycle state.
    pub state: PublicationState,
    /// Submissions counted inside the current window.
    pub received: u32,
    /// Submissions still required (`quorum.saturating_sub(received)`).
    pub missing: u32,
    /// Configured quorum.
    pub quorum: u32,
    /// Configured window, in seconds.
    pub window_secs: u64,
    /// Unix timestamp at which the current deferral began.
    pub deferred_since: u64,
    /// Configured deferral bound, in seconds.
    pub max_defer_secs: u64,
    /// Ledger at which the state was last written.
    pub ledger: u32,
}

/// One immutable link in a published price's revision chain (#486).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceRevision {
    /// Zero-based position in the chain; index 0 is the original publication.
    pub index: u32,
    /// The value published at this revision.
    pub price: i128,
    /// Unix timestamp of the publication.
    pub timestamp: u64,
    /// Ledger of the publication.
    pub ledger: u32,
    /// Address that produced this revision (the contract for the original).
    pub actor: Address,
    /// Mandatory human-readable reason (empty only for the original entry).
    pub reason: String,
    /// True when this entry was produced by `correct_price`.
    pub corrected: bool,
}

/// Cheap global guard flags consulted once per aggregation pass.
///
/// Bundling the optional-feature checks behind one read keeps the default
/// publication path flat: when no source is excluded and no asset has opted
/// into bounds or deferral, every optional lookup below is skipped.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[contracttype]
pub struct PublicationGuards {
    /// At least one source is inactive or disqualified (#483).
    pub any_source_excluded: bool,
    /// At least one asset has soft/hard bounds configured (#484).
    pub any_bounds_configured: bool,
    /// At least one asset defers publication (#485).
    pub any_deferral_configured: bool,
    /// The admin has configured a correction scope (#486), so published
    /// aggregates need their original value preserved.
    pub any_corrections_enabled: bool,
    /// At least one asset has a risk tier assigned (#487).
    pub any_tier_assigned: bool,
    /// The admin has configured at least one cross-asset sanity relation (#488).
    pub any_sanity_relations: bool,
    /// At least one asset has an explicit freshness window (#489).
    pub any_freshness_window: bool,
    /// Scorecard collection is enabled (#490).
    pub scorecards_enabled: bool,
}

/// TWAP value together with the observation statistics backing it.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapResult {
    pub price: i128,
    pub timestamp: u64,
    pub last_updated: u32,
    /// Distinct observations (ledger segments) inside the window.
    pub cardinality: u32,
    /// Largest single-observation share of the window, in basis points.
    pub max_weight_bps: u32,
    /// True when the whole window rests on a single observation.
    pub concentrated: bool,
}

// ---------------------------------------------------------------------------
// #479: Basket / index price feeds
// ---------------------------------------------------------------------------

/// Maximum number of constituents a single basket may hold.
///
/// Bounds the cost of every basket read: composition, value and contribution
/// each walk the constituent list once, so an unbounded basket would let a
/// single call exceed the invocation budget. Chosen to sit well inside the
/// 100-entry ledger footprint the network enforces.
pub const MAX_BASKET_CONSTITUENTS: u32 = 32;

/// Weight scale for a basket: each constituent's weight is in parts per
/// [`BASKET_WEIGHT_SCALE`], so a weight of `BASKET_WEIGHT_SCALE / n` is an
/// equal-weight basket with `n` constituents.
///
/// Integer weights are used rather than `f64` because a weight must sum-check
/// exactly: an off-by-one in a floating-point sum would let a basket publish a
/// value scaled by a total that is not the intended one.
pub const BASKET_WEIGHT_SCALE: u32 = 1_000_000;

/// One constituent of a basket: an asset and its weight.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BasketConstituent {
    /// The asset whose aggregate feeds this constituent.
    pub asset: Address,
    /// Weight in parts per [`BASKET_WEIGHT_SCALE`]. Must be non-zero, so a
    /// constituent can never be present-but-ignored.
    pub weight: u32,
}

/// How a basket treats a constituent that is missing or stale.
///
/// This is the knob behind the issue's core requirement — that a missing
/// constituent must *degrade or reject* the index, never be silently skipped.
/// There is deliberately no `Ignore` variant.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum BasketStalenessPolicy {
    /// Reject the whole index: [`ErrorCode::BasketConstituentStale`].
    ///
    /// The strict default. A basket that cannot be computed exactly reports
    /// nothing, so no consumer can mistake a partial index for the real one.
    Reject = 0,
    /// Compute over the live constituents and mark the result explicitly
    /// degraded via [`crate::basket::BasketValue::is_degraded`].
    ///
    /// The index value is *not* rescaled to the live weights: doing so would
    /// silently redefine what the index means. A consumer that requires an
    /// exact index must check `is_degraded` and refuse.
    Degrade = 1,
}

/// Rebalance policy for a basket.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum BasketRebalancePolicy {
    /// Weights are fixed until an admin re-prices them with `set_basket`.
    Manual = 0,
    /// Weights may be re-priced by any source, but only through
    /// [`crate::basket::rebalance_basket`], which validates and applies the
    /// whole weight vector in one storage write followed by one event.
    AdminDriven = 1,
}

/// A basket's stored configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BasketConfig {
    /// Ordered constituents. Order is part of the canonical form: the value is
    /// a sum over this exact sequence, so a consumer can reproduce it.
    pub constituents: soroban_sdk::Vec<BasketConstituent>,
    /// Sum of all constituent weights, in parts per [`BASKET_WEIGHT_SCALE`].
    /// Cached so the sum-check is verifiable without re-walking the list.
    pub total_weight: u32,
    /// What to do when a constituent is missing or stale.
    pub staleness_policy: BasketStalenessPolicy,
    /// How weights may be re-priced.
    pub rebalance_policy: BasketRebalancePolicy,
}

/// One constituent's resolved state within a basket read.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BasketContribution {
    /// The constituent asset.
    pub asset: Address,
    /// Its weight in parts per [`BASKET_WEIGHT_SCALE`].
    pub weight: u32,
    /// The aggregate used, or `0` when the constituent had no price.
    pub price: i128,
    /// Timestamp of that aggregate, or `0` when missing.
    pub timestamp: u64,
    /// `weight * price / BASKET_WEIGHT_SCALE` — this constituent's additive
    /// share of the index value.
    pub contribution: i128,
    /// Age of the constituent in seconds at read time.
    pub staleness_secs: u64,
    /// `false` when the constituent had no aggregate at all.
    pub present: bool,
    /// `false` when the constituent's aggregate is older than the configured
    /// staleness bound.
    pub fresh: bool,
}

/// The computed value of a basket.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BasketValue {
    /// The weighted index value, at the contract-wide `decimals`.
    pub value: i128,
    /// Decimal precision of `value`.
    pub decimals: u32,
    /// `true` when at least one constituent was missing or stale *and* the
    /// policy is [`BasketStalenessPolicy::Degrade`]. Never `true` under
    /// [`BasketStalenessPolicy::Reject`], which panics instead.
    pub is_degraded: bool,
    /// Constituents that contributed a usable price.
    pub live_constituents: u32,
    /// Constituents in the configuration.
    pub total_constituents: u32,
    /// Worst-case (maximum) staleness across all constituents, in seconds. A
    /// basket is only as fresh as its stalest input.
    pub staleness_secs: u64,
    /// Per-constituent breakdown, in configuration order.
    pub contributions: soroban_sdk::Vec<BasketContribution>,
}

/// Pairwise source disagreement index for one asset at one ledger (#494).
///
/// Scale-invariant by construction: every deviation is divided by the
/// median price, so an index computed on 8-decimal prices equals the index
/// computed on the same prices scaled to 18 decimals. See
/// `docs/disagreement-index.md` for interpretation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DisagreementIndex {
    pub asset: Address,
    pub ledger: u32,
    /// Median of all pairwise relative deviations, in bps. `0` when fewer
    /// than two sources contributed.
    pub index_bps: u32,
    /// Largest pairwise relative deviation, in bps. This is what separates
    /// a lone dissenter (index low, `max_bps` high) from a broad split
    /// (both high).
    pub max_bps: u32,
    /// Rolling median of the last [`crate::disagreement::BASELINE_WINDOW`]
    /// index values, in bps; the value the current index is compared to.
    pub baseline_bps: u32,
    /// `index_bps > baseline_bps * 2` (and `baseline_bps > 0`).
    pub above_baseline: bool,
    pub num_sources: u32,
    /// `num_sources < 3`: the index rests on at most one pair.
    pub low_sample: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AnomalyExplanation {
    /// Stable rule identifier (see [`AnomalyRule`]); never reused.
    pub rule_id: u32,
    /// Short human-readable rule name (e.g. `"bounds"`).
    pub rule: soroban_sdk::Symbol,
    /// Address the explanation is about (the source for submission-level
    /// flags; the asset for aggregate-level flags).
    pub subject: Address,
    /// The asset whose price was flagged.
    pub asset: Address,
    /// Ledger in which the flag was raised.
    pub ledger: u32,
    /// The value the rule compared (e.g. the submitted price, or the aggregate).
    pub observed: i128,
    /// The reference the rule compared against (e.g. the prior price, or a bound).
    pub reference: i128,
    /// The threshold that was breached, in the rule's own units.
    pub threshold: i128,
    /// `true` when the submission was rejected outright, `false` when it was
    /// flagged but still accepted.
    pub rejected: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AnomalyRule {
    /// Submitted price outside the asset's configured `[min_price, max_price]`.
    PriceOutOfBounds = 1,
    /// Submitted price was zero or negative.
    NonPositivePrice = 2,
    /// Submitted timestamp is further than `timestamp_threshold` ahead of the
    /// ledger clock.
    FutureTimestamp = 3,
    /// Submission is older than the source's previous submission for the asset.
    StaleSubmission = 4,
    /// Submission would move the aggregate by more than
    /// `max_change_bps_per_ledger`.
    ChangeRateBreach = 5,
    /// The price ratio against a configured correlation pair fell outside its
    /// band.
    CorrelationBand = 6,
    /// Fewer sources contributed than `min_sources_required`, so the aggregate
    /// was served below quorum.
    InsufficientSources = 7,
    /// The interquartile confidence band collapsed (too few distinct prices).
    LowConfidenceBand = 8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AutoRenewRecord {
    /// The consumer the standing authorization belongs to.
    pub consumer: Address,
    /// SAC token the renewal pulls from.
    pub token: Address,
    /// Plan duration in seconds; one renewal is possible per period of this size.
    pub plan_duration: u32,
    /// Hard per-period ceiling on the amount the contract may move. A renewal
    /// transfers `min(plan_amount, max_amount_per_period)`.
    pub max_amount_per_period: i128,
    /// Number of periods this authorization may ever renew.
    pub periods_authorized: u32,
    /// Number of periods already renewed under it.
    pub periods_used: u32,
    /// The single-use authorization for the period currently being renewed.
    pub authorization_nonce: u64,
    /// Timestamp at which the next period becomes renewable.
    pub next_renewal_timestamp: u64,
    /// `true` while the standing authorization is live.
    pub active: bool,
    /// `true` once the subscription was cancelled or superseded; a cancelled
    /// record can never renew again, even if the token allowance is still live.
    pub cancelled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ConfirmedPrice {
    /// The confirmed price, the median of the confirming rounds' medians.
    pub price: i128,
    /// Decimal precision of `price`.
    pub decimals: u32,
    /// The consecutive round identities that produced this confirmation.
    pub rounds: soroban_sdk::Vec<u32>,
    /// Worst-case spread, in basis points, observed across the confirming rounds.
    pub spread_bps: u32,
    /// Ledger at which the confirmation finalized.
    pub finalized_ledger: u32,
    /// Timestamp of the newest counted observation across the confirming rounds.
    pub timestamp: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CoverageReport {
    /// Raw number of registered sources admitted for the asset.
    pub registered_sources: u32,
    /// Distinct `(infra, upstream, owner)` failure domains among them — the
    /// same independence definition as `source_diversity` (#399).
    pub independent_domains: u32,
    /// Required number of independent domains for this asset.
    pub min_independent_required: u32,
    /// `independent_domains < min_independent_required`, i.e. the asset cannot
    /// meet quorum even if every registered source agrees.
    pub below_independence_threshold: bool,
    /// Windows observed for this asset so far.
    pub windows_observed: u32,
    /// Windows in which participation fell below the independence threshold.
    pub low_participation_windows: u32,
    /// Fewest distinct sources seen in any observed window.
    pub min_window_participation: u32,
    /// Advisory admission recommendations (never enforced — see
    /// `docs/source-coverage.md`).
    pub recommendations: soroban_sdk::Vec<soroban_sdk::String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DegradationConfig {
    /// When false, no degraded read is counted or emitted (zero read overhead).
    pub enabled: bool,
    /// Length of one rolling window in ledgers. `0` accumulates everything into
    /// the single window `0`.
    pub window_ledgers: u32,
    /// Emit a `DegradedReadEvent` for every Nth counted degradation. `0` or `1`
    /// emits every one. Severe states are NEVER sampled.
    pub sample_every: u32,
    /// When false, no window counter is written (events only).
    pub count_windows: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[contracttype]
pub enum DegradationState {
    /// Served a value unchanged and inside every configured bound.
    Fresh = 0,
    /// The value was older than the caller's `max_age` or the asset resolution.
    Stale = 1,
    /// The value was pinned by a freeze or admin override rather than by the
    /// median of live submissions.
    Clamped = 2,
    /// The value was derived from fewer sources than `min_sources_required`.
    LowConfidence = 3,
    /// A fallback (TWAP / last raw aggregate) was served because the live
    /// aggregation path was unavailable (circuit breaker tripped).
    Deferred = 4,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DegradationStats {
    /// Window index these counts belong to (`sequence / window_ledgers`).
    pub window: u32,
    /// Total degraded reads counted in the window, all states.
    pub total_degraded: u32,
    /// Per-state counts, indexed by the `DegradationState` discriminant
    /// (`0 = Fresh` … `4 = Deferred`).
    pub by_state: soroban_sdk::Vec<u32>,
    /// Counts of severe (`Clamped` + `Deferred`) reads — never sampled.
    pub severe: u32,
    /// Individual per-state events emitted, including sampled-out reads.
    /// Off-chain aggregators reconstruct the true rate from these.
    pub emitted_events: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DerivedFeed {
    /// How this feed was derived.
    pub kind: DerivedFeedKind,
    /// The numerator asset (the asset itself for `Inverse`).
    pub base: Address,
    /// The denominator asset; equal to `base` for `Inverse`.
    pub quote: Address,
    /// The derived price, rounded toward zero (see the module docs).
    pub price: i128,
    /// Decimal precision of `price`.
    pub decimals: u32,
    /// Worst-case staleness across the inputs, in seconds: a derived feed is
    /// only ever as fresh as its stalest input.
    pub staleness_secs: u64,
    /// Timestamp of the stalest input.
    pub oldest_timestamp: u64,
    /// Every input that fed the derivation, in evaluation order.
    pub inputs: soroban_sdk::Vec<DerivedFeedInput>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DerivedFeedInput {
    /// The asset that contributed this price.
    pub asset: Address,
    /// Its price, scaled by `10^decimals`.
    pub price: i128,
    /// Its observation timestamp, used to propagate staleness.
    pub timestamp: u64,
    /// `true` when this input came from an admin-set canonical base rather than
    /// the live aggregate.
    pub from_base: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DerivedFeedKind {
    /// `1 / base`, expressed in the same decimals as `base`.
    Inverse = 0,
    /// `base / quote`, expressed in the base assets' decimals.
    Ratio = 1,
    /// `(base / pivot) * (pivot / quote)`, i.e. a cross rate through `pivot`.
    Triangulation = 2,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DisagreementRecord {
    pub index: DisagreementIndex,
    /// Previous index values for this asset, oldest first, capped at
    /// [`crate::disagreement::BASELINE_WINDOW`].
    pub history: soroban_sdk::Vec<u32>,
    /// Ledger in which this asset last published an aggregate (#492). The
    /// next round's publication deferral is measured from here, so the two
    /// readings share an entry instead of costing two.
    pub last_aggregate_ledger: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DriftReport {
    /// Time-aligned samples currently in the rolling window.
    pub samples: u32,
    /// Samples discarded because the two snapshots were further apart than
    /// `max_alignment_secs` (see `docs/drift-detection.md`).
    pub misaligned_skipped: u32,
    /// Signed mean bias of the oracle against the benchmark, in bps. Positive
    /// means the oracle prices above the benchmark.
    pub mean_bias_bps: i128,
    /// Largest absolute single-sample divergence in the window, in bps.
    pub max_abs_divergence_bps: i128,
    /// Share of samples that individually breach `bias_threshold_bps` on the
    /// same side as the mean, in bps (0–10000). This is what separates
    /// sustained directional drift from a transient large divergence.
    pub directional_consistency_bps: u32,
    /// `true` when the window shows a sustained directional bias beyond
    /// `bias_threshold_bps`.
    pub sustained_drift: bool,
    /// Threshold used for `sustained_drift`.
    pub bias_threshold_bps: i128,
    /// Minimum samples required before drift may be declared.
    pub min_samples: u32,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[contracttype]
pub enum HistoryStorageTier {
    /// Cheaper storage whose entries may expire with their TTL. Default for
    /// newly registered assets, preserving the pre-#246 behaviour exactly.
    Temporary = 0,
    /// Archival storage that survives TTL expiry until explicitly pruned.
    Persistent = 1,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LatencyReport {
    pub asset: Address,
    pub source: Address,
    /// Number of samples currently in the rolling window.
    pub samples: u32,
    /// Number of samples in the window that were never counted.
    pub never_counted: u32,
    /// Maximum number of samples retained per (source, asset) pair.
    pub max_samples: u32,
    pub p50_ledgers: u32,
    pub p90_ledgers: u32,
    pub max_ledgers: u32,
    /// Mean deferral over the counted samples, in ledgers.
    pub avg_deferral_ledgers: u32,
    /// Nominal ledger close time used to convert ledgers to seconds.
    pub seconds_per_ledger: u32,
    /// The raw stored samples, oldest first, so the percentiles above can
    /// be recomputed off-chain.
    pub window: soroban_sdk::Vec<LatencySample>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LatencySample {
    /// Ledger in which the submission was accepted.
    pub submission_ledger: u32,
    /// Ledger in which the submission was counted into a published
    /// aggregate; `0` when the submission was never counted.
    pub inclusion_ledger: u32,
    /// `inclusion_ledger - submission_ledger`, or `0` if never counted.
    pub latency_ledgers: u32,
    /// Ledgers the aggregate publication itself was deferred past the
    /// source's own submission. Reported separately from
    /// `latency_ledgers` so a slow source is distinguishable from a slow
    /// aggregator.
    pub deferral_ledgers: u32,
    /// Whether the submission was ever counted into a published aggregate.
    pub counted: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OutlierConfig {
    pub detector: u32,
    pub sensitivity_bps: u32,
    pub min_sources: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OutlierExclusion {
    pub source: Address,
    pub price: i128,
    /// Robust score of the excluded value: the modified z-score in bps for
    /// MAD, or the distance from the nearest quartile in bps of the IQR for
    /// IQR. `>=` the configured sensitivity.
    pub score_bps: u32,
    /// Center the score was measured from (median, or midpoint of the
    /// quartiles for IQR).
    pub center: i128,
    /// Scale the score was measured in (scaled MAD or IQR); `0` when the
    /// scale collapsed and the value was excluded by the absolute floor.
    pub scale: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ProvenanceEntry {
    pub source: Address,
    /// Price the source submitted for this round.
    pub price: i128,
    /// Weight the source carried in the aggregation, in bps of the total.
    pub weight_bps: u32,
    /// Ledger in which the counted submission was made.
    pub submission_ledger: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ProvenanceHead {
    pub hash: soroban_sdk::BytesN<32>,
    pub ledger: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ProvenanceRecord {
    /// Stable identifier: the SHA-256 commitment `hash`.
    pub id: soroban_sdk::BytesN<32>,
    pub asset: Address,
    /// Ledger in which the aggregate was published.
    pub ledger: u32,
    /// The published aggregate price.
    pub price: i128,
    /// Timestamp of the newest counted submission.
    pub timestamp: u64,
    /// The unweighted median of the counted prices — the reference value
    /// the aggregate was checked against.
    pub reference: i128,
    pub num_sources: u32,
    /// Aggregation method in force (0..=4, see `policy::MAX_METHOD`).
    pub method: u32,
    /// Every contributing submission, in aggregation order.
    pub contributors: soroban_sdk::Vec<ProvenanceEntry>,
    /// Ledgers the publications were deferred past, one per contributor,
    /// in the same order.
    pub deferral_ledgers: soroban_sdk::Vec<u32>,
    /// Hash of the previous provenance record of this asset, or 32 zero
    /// bytes for the first one.
    pub previous_hash: soroban_sdk::BytesN<32>,
    /// SHA-256 over the record's fields and `previous_hash`.
    pub hash: soroban_sdk::BytesN<32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RenewalAttempt {
    /// The consumer whose subscription was targeted.
    pub consumer: Address,
    /// `true` only when tokens actually moved and the expiry advanced.
    pub renewed: bool,
    /// Amount moved (0 when the attempt failed).
    pub amount: i128,
    /// 0 on success, otherwise the [`ErrorCode`] discriminant explaining the
    /// failure.
    pub reason: u32,
    /// The period the attempt targeted.
    pub period_id: u64,
    /// The subscription expiry after the attempt.
    pub expiry: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RenewalAuthorization {
    /// The period (identified by its due timestamp) this authorization covers.
    pub period_id: u64,
    /// Monotonic nonce; a value at or below the consumer's last issued nonce is
    /// rejected as a replay.
    pub nonce: u64,
    /// The exact amount this authorization permits the contract to move.
    pub amount: i128,
    /// `true` once a renewal has consumed this authorization.
    pub consumed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoundConfig {
    /// Consecutive agreeing rounds required before a price finalizes. 1 = off.
    pub required_rounds: u32,
    /// Distinct sources that must observe within a round for it to tally.
    pub quorum: u32,
    /// Ledgers a round may stay open before it can be abandoned (the liveness
    /// bound: a stalled round can never block finalization for longer).
    pub round_ledgers: u32,
    /// Maximum spread, in basis points, between consecutive round medians that
    /// still counts as agreement.
    pub agreement_bps: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoundStatus {
    /// The asset's current round identity.
    pub round: u32,
    /// Ledger at which the round opened.
    pub started_ledger: u32,
    /// First ledger at which the round may be abandoned.
    pub deadline_ledger: u32,
    /// Distinct sources observed so far in this round.
    pub votes: u32,
    /// Quorum required for this round to tally.
    pub quorum: u32,
    /// `true` once the deadline has passed without the round reaching quorum.
    pub stalled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoundTally {
    /// Median of the round's distinct-source observations.
    pub median: i128,
    /// Number of distinct sources counted toward the quorum.
    pub votes: u32,
    /// Ledger at which the quorum was reached.
    pub finalized_ledger: u32,
    /// Timestamp of the newest counted observation.
    pub timestamp: u64,
    /// The counted observations themselves.
    ///
    /// Carried on the tally so each one's `observation_id` can be bound to this
    /// round at tally time, which is what makes the same observation
    /// unusable as evidence for any later round (#397).
    pub sources: Vec<RoundVote>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoundVote {
    /// The observing source.
    pub source: Address,
    /// The observed price, scaled by `10^decimals`.
    pub price: i128,
    /// The source's observation timestamp.
    pub timestamp: u64,
    /// Ledger at which the observation was accepted.
    pub ledger: u32,
    /// Commitment over `(source, price, timestamp)`; unique per observation and
    /// therefore the unit of the cross-round replay check.
    pub observation_id: BytesN<32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageTierDowngradeRequest {
    /// The admin that proposed the downgrade.
    pub proposed_by: Address,
    /// Distinct second parties that have approved so far.
    pub approvals: soroban_sdk::Vec<Address>,
    /// Ledger at which the last required approval was recorded; `0` until the
    /// request is fully approved, after which the timelock runs to this value.
    pub ready_at_ledger: u32,
    /// The tier being downgraded away from.
    pub from_tier: HistoryStorageTier,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StorageTierInfo {
    /// The tier the asset's history is currently written to.
    pub tier: HistoryStorageTier,
    /// Retention guarantee for that tier, in ledgers.
    pub retention_ledgers: u32,
    /// `false` for `Temporary`: entries may vanish with their TTL, so a read may
    /// legitimately return an explicit "absent" result.
    pub durable: bool,
    /// Number of history entries currently retained for the asset.
    pub entry_count: u32,
    /// Ledger at which this asset's tier was last changed.
    pub changed_at_ledger: u32,
}

// ---------------------------------------------------------------------------
// Restored constants and inherent impls. These were dropped by the same bad
// merge that lost the type definitions above, while the modules that use them
// stayed wired in, which left the crate uncompilable.
// ---------------------------------------------------------------------------

/// Minimum ledgers a `Temporary`-tier history entry is guaranteed to survive.
///
/// Writes and reads both bump the entry's TTL to this window, so a consumer that
/// polls at least once inside the window never observes a spurious absence.
pub const TEMPORARY_RETENTION_LEDGERS: u32 = 10_000;

/// Ledgers after which a `Persistent`-tier entry is considered archivable. There
/// is no protocol-level bound: persistent entries live until pruned.
pub const PERSISTENT_RETENTION_LEDGERS: u32 = 6_312_000;

/// Number of distinct approving parties (beyond the proposing admin) a tier
/// downgrade requires before its timelock starts (#246).
pub const TIER_DOWNGRADE_REQUIRED_APPROVALS: u32 = 1;

/// Delay, in ledgers, between a fully-approved downgrade request and the ledger
/// at which it may be executed. Matches the default normal timelock delay.
pub const TIER_DOWNGRADE_DELAY_LEDGERS: u32 = 10;

/// Default ledgers a round may stay open before it can be abandoned (#397).
pub const DEFAULT_ROUND_LEDGERS: u32 = 5;

/// Default maximum spread between consecutive round medians, in bps (#397).
pub const DEFAULT_AGREEMENT_BPS: u32 = 500;

/// Upper bound on `required_rounds`, bounding how long a price can be withheld.
pub const MAX_REQUIRED_ROUNDS: u32 = 16;

/// Maximum number of hops allowed in one derivation (#478).
///
/// A derived feed is only ever computed from *base* prices (an admin-set
/// canonical base or a live aggregate), never from another derived feed, so the
/// derivation graph has depth 1 and a cycle is structurally impossible.
pub const MAX_DERIVATION_DEPTH: u32 = 1;

impl HistoryStorageTier {
    /// The on-chain discriminant used in events and public getters.
    pub fn as_u32(self) -> u32 {
        match self {
            HistoryStorageTier::Temporary => 0,
            HistoryStorageTier::Persistent => 1,
        }
    }

    /// Parses an on-chain discriminant, rejecting unknown values.
    pub fn from_u32(v: u32) -> Option<HistoryStorageTier> {
        match v {
            0 => Some(HistoryStorageTier::Temporary),
            1 => Some(HistoryStorageTier::Persistent),
            _ => None,
        }
    }

    /// The retention guarantee, in ledgers, that real data in this tier satisfies.
    ///
    /// `Temporary` data is extended to at least `TEMPORARY_RETENTION_LEDGERS`
    /// on every write and read, so a consumer that reads within that window
    /// always sees a stored entry. `Persistent` data is retained until pruned.
    pub fn retention_ledgers(self) -> u32 {
        match self {
            HistoryStorageTier::Temporary => TEMPORARY_RETENTION_LEDGERS,
            HistoryStorageTier::Persistent => PERSISTENT_RETENTION_LEDGERS,
        }
    }
}

impl RoundConfig {
    /// The default: single-round mode, disabled.
    pub fn disabled() -> RoundConfig {
        RoundConfig {
            required_rounds: 1,
            quorum: 1,
            round_ledgers: DEFAULT_ROUND_LEDGERS,
            agreement_bps: DEFAULT_AGREEMENT_BPS,
        }
    }

    /// `true` when the asset is in multi-round confirmation mode.
    pub fn is_multi_round(&self) -> bool {
        self.required_rounds > 1
    }
}

impl DerivedFeedKind {
    /// The on-chain discriminant used in events and getters.
    pub fn as_u32(self) -> u32 {
        match self {
            DerivedFeedKind::Inverse => 0,
            DerivedFeedKind::Ratio => 1,
            DerivedFeedKind::Triangulation => 2,
        }
    }

    /// Parses an on-chain discriminant, rejecting unknown values.
    pub fn from_u32(v: u32) -> Option<DerivedFeedKind> {
        match v {
            0 => Some(DerivedFeedKind::Inverse),
            1 => Some(DerivedFeedKind::Ratio),
            2 => Some(DerivedFeedKind::Triangulation),
            _ => None,
        }
    }
}

impl DegradationState {
    /// All states, in precedence order.
    pub const ALL: [DegradationState; 5] = [
        DegradationState::Fresh,
        DegradationState::Stale,
        DegradationState::Clamped,
        DegradationState::LowConfidence,
        DegradationState::Deferred,
    ];

    /// Whether a read in this state is degraded at all.
    pub fn is_degraded(self) -> bool {
        self != DegradationState::Fresh
    }

    /// Rare-but-severe states. Sampling must never hide these, so they are
    /// always counted and always emitted.
    pub fn is_severe(self) -> bool {
        matches!(self, DegradationState::Clamped | DegradationState::Deferred)
    }
}

impl AnomalyRule {
    /// Short stable name used in explanations and events.
    pub fn name(self) -> soroban_sdk::Symbol {
        match self {
            AnomalyRule::PriceOutOfBounds => soroban_sdk::symbol_short!("bounds"),
            AnomalyRule::NonPositivePrice => soroban_sdk::symbol_short!("nonpos"),
            AnomalyRule::FutureTimestamp => soroban_sdk::symbol_short!("future"),
            AnomalyRule::StaleSubmission => soroban_sdk::symbol_short!("stale"),
            AnomalyRule::ChangeRateBreach => soroban_sdk::symbol_short!("chgrate"),
            AnomalyRule::CorrelationBand => soroban_sdk::symbol_short!("corr"),
            AnomalyRule::InsufficientSources => soroban_sdk::symbol_short!("quorum"),
            AnomalyRule::LowConfidenceBand => soroban_sdk::symbol_short!("lowconf"),
        }
    }

    /// Every rule, for exhaustive per-path tests and retention sweeps.
    pub const ALL: [AnomalyRule; 8] = [
        AnomalyRule::PriceOutOfBounds,
        AnomalyRule::NonPositivePrice,
        AnomalyRule::FutureTimestamp,
        AnomalyRule::StaleSubmission,
        AnomalyRule::ChangeRateBreach,
        AnomalyRule::CorrelationBand,
        AnomalyRule::InsufficientSources,
        AnomalyRule::LowConfidenceBand,
    ];

    /// Whether the rule rejects the submission outright, as opposed to flagging
    /// it while still accepting the price. Drives `AnomalyExplanation::rejected`.
    pub fn is_rejecting(self) -> bool {
        matches!(
            self,
            AnomalyRule::PriceOutOfBounds
                | AnomalyRule::NonPositivePrice
                | AnomalyRule::FutureTimestamp
                | AnomalyRule::StaleSubmission
                | AnomalyRule::ChangeRateBreach
        )
    }
}

/// Dead-man switch configuration (#510).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeadManConfig {
    /// Seconds of missed heartbeat after which the switch trips. `0` disables
    /// the switch, in which case every other field is ignored.
    pub trigger_after: u64,
    /// Seconds of missed heartbeat after which a pre-trigger warning is
    /// emitted. Always strictly less than `trigger_after` while armed, so a
    /// warning always precedes the trip.
    pub warn_after: u64,
    /// Addresses permitted to send heartbeats. Membership is necessary but not
    /// sufficient: the caller must also `require_auth`.
    pub operators: Vec<Address>,
}

/// Operational state of the dead-man switch (#510).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum DeadManState {
    /// Serving normally; heartbeats are within the configured interval.
    Operational = 0,
    /// The heartbeat deadline passed. Submissions are rejected and reads serve
    /// no value, until the recovery path clears the state.
    Degraded = 1,
}

// -------------------------------------------------------------------------
// #712 — Historical query completeness watermark
// -------------------------------------------------------------------------

/// The completeness watermark for an asset's historical price data.
///
/// The watermark is the highest ledger sequence number up to and including
/// which historical data is known to be complete and contiguous. No gaps
/// exist in the range `[first_ledger, watermark_ledger]`.
///
/// A gap in event ingestion (a ledger range with no recorded history entry)
/// prevents the watermark from advancing past the start of that gap. Consumers
/// MUST NOT treat ledgers above `watermark_ledger` as queryable without first
/// checking whether a snapshot exists for those ledgers.
///
/// Stored under [`DataKey::HistoryWatermark`] keyed by asset address.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CompletenessWatermark {
    /// The asset this watermark belongs to.
    pub asset: Address,
    /// The highest ledger (inclusive) through which history is confirmed
    /// complete. `0` when no history has ever been recorded for this asset.
    pub watermark_ledger: u32,
    /// Unix timestamp of the `watermark_ledger` snapshot, or `0` when absent.
    pub watermark_timestamp: u64,
    /// The ledger of the oldest retained history entry. Together with
    /// `watermark_ledger`, this defines the complete range
    /// `[first_ledger, watermark_ledger]`.
    pub first_ledger: u32,
    /// Whether the watermark is fully contiguous (no gaps detected from
    /// `first_ledger` through `watermark_ledger`). When `false` there is at
    /// least one gap present within the retained window; `gap_start_ledger`
    /// holds the first ledger of the lowest detected gap.
    pub is_contiguous: bool,
    /// When `is_contiguous` is `false`, the first ledger of the lowest gap
    /// in the retained history. `0` when `is_contiguous` is `true`.
    pub gap_start_ledger: u32,
    /// Total number of distinct ledger snapshots retained for this asset.
    pub snapshot_count: u32,
}

// -------------------------------------------------------------------------
// #713 — Consumer-visible uncertainty and confidence semantics
// -------------------------------------------------------------------------

/// Spread and confidence indicator for an asset's current aggregate price.
///
/// This struct describes the **statistical dispersion** of the contributing
/// source submissions, NOT a probability. A narrow spread means sources agree;
/// a wide spread means sources diverge. Neither width implies a specific
/// probability that the published price is correct.
///
/// ## Statistical meaning
///
/// The spread is derived from the interquartile range (IQR) of the contributing
/// prices. For `n` sorted prices `s[0..n]`:
///
/// ```text
/// Q1  = s[floor((n-1)/4)]        (lower quartile)
/// Q3  = s[ceil(3*(n-1)/4)]       (upper quartile)
/// IQR = Q3 - Q1
/// relative_spread_bps = IQR * 10_000 / median   (in basis points)
/// ```
///
/// ## Appropriate use
///
/// | `spread_interpretation` | Suggested consumer action |
/// |---|---|
/// | `Tight` (< 50 bps) | Use the aggregate directly. |
/// | `Normal` (50–200 bps) | Use with standard risk margins. |
/// | `Wide` (200–500 bps) | Widen safety margins; verify with a second source. |
/// | `VeryWide` (> 500 bps or `low_confidence`) | Treat aggregate as indicative; do not act on it for risk-sensitive operations. |
///
/// ## Limits
///
/// - This is **dispersion**, not **accuracy**. Sources can agree on a wrong price.
/// - A `Tight` spread does NOT guarantee the price is correct; it means sources agree.
/// - With fewer than 3 sources the IQR collapses to a single value; `low_confidence`
///   is `true` in that case to signal the width is not meaningful.
/// - Do not interpret `relative_spread_bps` as a percentage probability. It has
///   no probabilistic interpretation.
///
/// Stored under [`DataKey::SpreadIndicator`] keyed by asset address, updated
/// on every successful aggregation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpreadIndicator {
    /// The published aggregate (median) price, at the contract's `decimals`.
    pub price: i128,
    /// The lower quartile (Q1) of the contributing prices.
    pub q1: i128,
    /// The upper quartile (Q3) of the contributing prices.
    pub q3: i128,
    /// Interquartile range: `q3 - q1`.
    pub iqr: i128,
    /// `iqr * 10_000 / price` — relative spread in basis points. `0` when
    /// `price == 0`. This is a dispersion metric, NOT a probability.
    pub relative_spread_bps: u32,
    /// Human-readable dispersion classification.
    pub spread_interpretation: SpreadInterpretation,
    /// Number of sources that contributed to this aggregate.
    pub num_sources: u32,
    /// Decimal precision of `price`, `q1`, `q3`, and `iqr`.
    pub decimals: u32,
    /// `true` when `num_sources < 3`, meaning the quartiles each represent
    /// at most one data point and the spread width is not statistically
    /// meaningful. Treat aggregate as indicative only.
    pub low_confidence: bool,
    /// Ledger sequence number when this indicator was last computed.
    pub ledger: u32,
    /// Unix timestamp of the most-recent contributing submission.
    pub timestamp: u64,
}

/// Human-readable classification of the dispersion observed across sources.
///
/// **These are dispersion bands, not probabilities.** See [`SpreadIndicator`]
/// for interpretation guidance and limits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SpreadInterpretation {
    /// All sources agree closely: relative spread < 50 bps (0.5%).
    Tight = 0,
    /// Sources show normal disagreement: relative spread 50–200 bps.
    Normal = 1,
    /// Significant divergence: spread 200–500 bps. Widen safety margins.
    Wide = 2,
    /// Very high divergence or `low_confidence`: spread > 500 bps or
    /// fewer than 3 sources. Do not rely for risk-sensitive operations.
    VeryWide = 3,
}

// -------------------------------------------------------------------------
// #714 — Data retention and correction trace policy
// -------------------------------------------------------------------------

/// Explicit retention policy for all categories of oracle data.
///
/// This is the single authoritative record of how long each category of data
/// is kept and the rationale. Operators and auditors can query this policy
/// on-chain to understand what records are available and when they expire.
///
/// ## Retention categories
///
/// | Category | Default window | Rationale |
/// |---|---|---|
/// | Price history | `history_ledgers` | Query support for time-series consumers |
/// | Rejected submissions | `audit_ledgers` | Audit trail for source quality and dispute resolution |
/// | Price corrections | `correction_ledgers` | Mandatory correction trace; survives normal pruning |
/// | Audit log entries | `audit_ledgers` | Tamper-evident hash-chain for governance review |
///
/// ## Invariant: corrections survive pruning
///
/// `correction_ledgers >= history_ledgers` is enforced on write. A correction
/// entry MUST remain available for at least as long as the underlying history
/// entry it replaced. Tests in `issues_712_713_714_tests` verify this invariant.
///
/// Stored under [`DataKey::RetentionPolicy`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DataRetentionPolicy {
    /// Minimum ledgers price-history snapshots are retained. Must be >= 1.
    /// Snapshots may be pruned earlier if `max_history_length` is reached first.
    pub history_ledgers: u32,
    /// Minimum ledgers audit log entries (including rejected-submission records)
    /// are retained. Must be >= `history_ledgers` to ensure rejected entries
    /// remain auditable for at least as long as accepted ones.
    pub audit_ledgers: u32,
    /// Minimum ledgers price-correction revision chains are retained.
    /// Must be >= `history_ledgers` so a correction can always be traced back
    /// to the history entry it replaced.
    pub correction_ledgers: u32,
    /// Ledger sequence when this policy was last set by the admin.
    pub set_ledger: u32,
    /// Whether this policy is currently active. When `false` the system falls
    /// back to the default retention (TTL expiry only, no guaranteed minimum).
    pub active: bool,
}

/// Global scorecard configuration (#490).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ScorecardConfig {
    /// Samples in the short (recent) window.
    pub short_window: u32,
    /// Samples in the long (sustained) window.
    pub long_window: u32,
    /// Below this many samples a source is `cold_start`, not scored.
    pub cold_start_samples: u32,
    /// A sample counts as a "hit" when its error is within this many bps.
    pub hit_tolerance_bps: u32,
    /// Per-sample error above this is winsorized to it, so one catastrophic
    /// outlier cannot collapse a long window. See `docs/source-scorecards.md`.
    pub outlier_cap_bps: u32,
}

/// How a source's accuracy is measured, over a rolling window (#490).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ScorecardWindow {
    /// Number of most recent samples in this window.
    pub samples: u32,
    /// Mean absolute relative error against the reference, in bps.
    pub mean_abs_error_bps: u32,
    /// Mean *signed* relative error, in bps. Non-zero means persistent bias.
    pub bias_bps: i32,
    /// Share of samples within [`ScorecardConfig::hit_tolerance_bps`], in bps.
    pub hit_rate_bps: u32,
}

/// A source's rolling accuracy scorecards (#490).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SourceScorecard {
    pub source: Address,
    /// Recent window: responsiveness to current conditions.
    pub short: ScorecardWindow,
    /// Long window: sustained quality.
    pub long: ScorecardWindow,
    /// `true` while the source has fewer than [`ScorecardConfig::cold_start_samples`]
    /// samples, i.e. it is not yet being *scored*, only counted. A cold-start
    /// source is never reported as poor.
    pub cold_start: bool,
    /// Sample count on which the short window's error is based.
    pub short_samples: u32,
    /// Largest single-sample error seen in the long window, in bps. This is the
    /// figure the outlier floor guards against.
    pub long_max_error_bps: u32,
}

/// What a sanity violation does to the offending aggregate (#488).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SanityAction {
    /// Publish, but record and event the violation so it is visible.
    Flag = 0,
    /// Do not publish; the previous aggregate stays live.
    Reject = 1,
    /// Do not publish and mark the asset quarantined until an admin clears it.
    Quarantine = 2,
}

/// One declared consistency relation between assets (#488).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SanityRelation {
    /// The asset the relation is declared on.
    pub asset: Address,
    /// The asset it is checked against. Unused (and equal to `asset`) for
    /// [`SanityRelationKind::Triangle`], which carries two peers instead.
    pub peer: Address,
    /// Second peer, for a triangular cross only.
    pub peer2: Option<Address>,
    pub kind: SanityRelationKind,
    /// Permitted relative deviation, in bps. `1..=MAX_TOLERANCE_BPS`.
    pub tolerance_bps: u32,
    /// Peg ratio numerator/denominator. The relation is
    /// `price(peer) * ratio_num / ratio_den`. Only meaningful for
    /// [`SanityRelationKind::Peg`].
    pub ratio_num: i128,
    pub ratio_den: i128,
    /// Action taken when the relation is violated.
    pub action: SanityAction,
}

/// Kinds of cross-asset consistency relation (#488).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SanityRelationKind {
    /// `price(asset) ~= price(peer) * ratio` within tolerance — a stablecoin
    /// or wrapped-token peg.
    Peg = 0,
    /// `price(a) * price(b) ~= price(c)` within tolerance — a triangular FX
    /// cross. All three legs must be live.
    Triangle = 1,
    /// `|price(asset) - price(peer)| / price(asset) <= tolerance` — a plain
    /// spread cap between two assets quoted in the same unit.
    Spread = 2,
}

/// The outcome of checking one aggregate against its relations (#488).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SanityStatus {
    pub asset: Address,
    /// `true` when at least one relation was violated by the candidate.
    pub violated: bool,
    /// `true` when the asset is suspended by a declared de-peg, in which case
    /// relations are skipped but the asset stays fully usable.
    pub suspended: bool,
    /// Number of relations actually evaluated (suspended ones are excluded).
    pub checked: u32,
    /// The asset whose value broke the relation.
    pub conflicting_asset: Option<Address>,
    /// Observed relative deviation, in bps. Reproduces the check exactly.
    pub magnitude_bps: u32,
    /// Tolerance the observation was compared against.
    pub tolerance_bps: u32,
    /// Action applied to the candidate aggregate.
    pub action: SanityAction,
    /// `true` when the asset is quarantined and must be cleared by an admin.
    pub quarantined: bool,
    pub ledger: u32,
}

/// An asset's tier together with the parameters it actually resolves to (#487).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ResolvedTier {
    /// The assigned tier.
    pub tier: RiskTier,
    /// Tier-supplied parameters, before any per-asset override.
    pub base: TierParams,
    /// Tier parameters after the documented per-asset overrides are applied.
    pub effective: TierParams,
    /// `true` when at least one field was overridden away from the tier value.
    pub overridden: bool,
}

/// The fixed set of risk tiers an asset may be assigned to (#487).
///
/// The set is closed and versioned: adding a tier later is a new discriminant,
/// never a reinterpretation of an existing one, so a stored assignment always
/// resolves to the same parameters it did when it was made. See
/// `docs/asset-risk-tiers.md`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum RiskTier {
    /// Deep, highly liquid markets. Median over a wide quorum, tight deviation.
    Tier1BlueChip = 0,
    /// Ordinary majors. Median over a standard quorum.
    Tier2Standard = 1,
    /// Thin but real markets. Trimmed mean, small quorum, loose bounds.
    Tier3Thin = 2,
    /// Speculative / newly listed. Widest tolerance, weakest quorum, fastest
    /// expiry.
    Tier4Speculative = 3,
}

/// A tier's fixed parameter set (#487).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TierParams {
    /// Aggregation method (see `AggregationMethod`).
    pub method: u32,
    /// Quorum: minimum fresh contributing sources.
    pub min_sources: u32,
    /// Freshness window, in seconds. `0` means "no tier-imposed limit".
    pub freshness_secs: u64,
    /// Maximum deviation from the median, in bps. `0` disables the filter.
    pub max_deviation_bps: u32,
}

/// Why an asset is not currently publishable, and with how much participation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum FreshnessState {
    /// Enough fresh sources to satisfy quorum.
    Fresh = 0,
    /// Submissions exist but too few are inside the freshness window.
    Stale = 1,
    /// The asset has no submissions at all.
    Absent = 2,
}

/// The freshness-filter outcome of the most recent aggregation (#489).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FreshnessStatus {
    pub asset: Address,
    /// Submissions inside the window. Only these count toward quorum.
    pub fresh: u32,
    /// Submissions present but older than the window. These are *excluded*.
    pub stale: u32,
    /// Quorum the fresh count was measured against.
    pub quorum: u32,
    /// The window actually applied, after tier and per-asset overrides.
    pub window_secs: u64,
    /// `true` when the window came from the tier or the asset rather than the
    /// global default.
    pub overridden: bool,
    pub state: FreshnessState,
    /// Ledger time the ages were measured against.
    pub measured_at: u64,
    pub ledger: u32,
}

/// An asset's current regime and the quorum it implies.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct QuorumRegime {
    /// The current bucket index.
    pub bucket: u32,
    /// The quorum this bucket requires.
    pub quorum: u32,
    /// The volatility estimate, in bps, behind the classification.
    pub volatility_bps: u32,
    /// Observations in the rolling window.
    pub samples: u32,
    /// Consecutive observations the estimate has sat in the current bucket.
    pub streak: u32,
}

/// The quorum frozen for one round.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoundQuorum {
    /// The round this quorum is pinned to.
    pub round: u32,
    /// The bucket in force at round start.
    pub bucket: u32,
    /// The quorum this round enforces, fixed for the round's lifetime.
    pub quorum: u32,
    /// The volatility estimate behind the decision.
    pub volatility_bps: u32,
}

/// Volatility bucket boundaries, in basis points, ascending.
///
/// `bucket_of` returns the first index `i` with `volatility_bps <
/// boundaries[i]`, or `VOLATILITY_BUCKETS - 1` when above every boundary. So
/// `boundaries = [500, 2_000]` classifies `< 500` as bucket 0 (calm),
/// `500..2_000` as bucket 1 and `>= 2_000` as bucket 2 (volatile).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VolatilityBuckets {
    /// Ascending upper bounds, in bps. Must be strictly increasing.
    pub boundaries: soroban_sdk::Vec<u32>,
    /// Quorum required in each bucket. One entry per bucket.
    pub quorums: soroban_sdk::Vec<u32>,
    /// Additional consecutive observations required before the regime may be
    /// *relaxed* into a lower bucket.
    ///
    /// Raising the quorum is immediate; lowering it is damped. That asymmetry is
    /// the anti-manipulation property: one submission cannot talk the quorum
    /// down, because the bucket has to hold for `relax_after` observations.
    pub relax_after: u32,
    /// Minimum observations required before the regime is classified at all.
    pub min_samples: u32,
    /// Rolling window of returns the estimate is taken over.
    pub window: u32,
}

/// A deviation breaker's thresholds and re-arm policy.
///
/// The two thresholds are what make the breaker a control rather than a
/// flapping indicator: see `docs/breaker-hysteresis.md`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BreakerPolicy {
    /// Deviation, in bps, at or above which the breaker trips.
    pub trip_bps: u32,
    /// Deviation, in bps, below which the market counts as settled. Must be
    /// **strictly** below `trip_bps`; the gap is the deadband.
    pub clear_bps: u32,
    /// Consecutive ledgers the deviation must stay below `clear_bps` before the
    /// breaker re-arms itself.
    pub settle_ledgers: u32,
    /// Ledgers the breaker may stay open before automatic re-arm is abandoned
    /// in favour of escalation.
    pub max_open_ledgers: u32,
    /// `true` to enable the settle-based automatic re-arm for this asset.
    pub auto_rearm: bool,
}

impl BreakerPolicy {
    /// Sensible defaults: trip at 20 %, clear at 10 %, settle for 10 ledgers,
    /// escalate after 1 000 ledgers, auto re-arm on.
    ///
    /// The deadband is half the trip threshold, which is wide enough that a
    /// price oscillating either side of the trip line does not re-trip the
    /// breaker the moment it clears.
    pub fn default_policy() -> BreakerPolicy {
        BreakerPolicy {
            trip_bps: 2_000,
            clear_bps: 1_000,
            settle_ledgers: 10,
            max_open_ledgers: 1_000,
            auto_rearm: true,
        }
    }
}

/// A breaker's observable state.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BreakerStatus {
    /// `true` while the breaker is refusing submissions.
    pub is_open: bool,
    /// The configured policy.
    pub policy: BreakerPolicy,
    /// The deviation observed at the most recent evaluation, in bps.
    pub last_deviation_bps: u32,
    /// Consecutive ledgers the market has spent below `clear_bps`.
    pub settle_ledgers: u32,
    /// Ledgers the breaker has been open, or `0` when armed.
    pub open_ledgers: u32,
    /// `true` once the breaker has been open past `max_open_ledgers` and
    /// automatic re-arm has been abandoned.
    pub escalated: bool,
}
