# Architecture: Stellar Unified Price Oracle Aggregator

## Overview

The Stellar Unified Price Oracle Aggregator is a decentralized price oracle smart contract built on Soroban (Stellar's smart contract platform). It collects price data from multiple permissioned oracle sources, aggregates them using a median calculation, and exposes both current and historical price data to consumer contracts via the SEP-40 standard interface.

## System Diagram

```mermaid
flowchart LR
    subgraph OffChain["Off-chain services"]
        SRC["Oracle sources<br/>(price feeds)"]
        BOT["Price submission bot<br/>(scripts/oracle-cli.sh)"]
        IDX["Indexer<br/>(examples/indexer)"]
        MON["Monitoring / alerts<br/>(docs/monitoring)"]
    end

    subgraph OnChain["Soroban contracts"]
        ORACLE["price-oracle<br/>(aggregator, SEP-40)"]
        MIN["minimal-oracle<br/>(reference consumer)"]
        GOVC["oracle-governance<br/>(governance / timelock)"]
        GUARD["sep40-guard<br/>(SEP-40 conformance guard)"]
        CONS["Consumer contracts<br/>(lending, perps, stablecoins —<br/>external, not in this repo)"]
    end

    GOV["Admin / governance<br/>(multisig + timelock —<br/>deployment pattern, not a crate)"]

    SRC -->|"submit_price / submit_heartbeat"| ORACLE
    BOT -->|"submit_price"| ORACLE
    GOV -->|"admin config, source & asset lifecycle, upgrade"| ORACLE
    GOVC -->|"proposals / timelock execution"| ORACLE
    GUARD -->|"SEP-40 conformance checks"| ORACLE
    ORACLE -->|"events"| IDX
    ORACLE -->|"events"| MON
    ORACLE -->|"lastprice / price / prices"| CONS
    ORACLE -->|"lastprice"| MIN
```

## Price Update Data Flow

```mermaid
sequenceDiagram
    autonumber
    participant S as Oracle source
    participant O as price-oracle
    participant H as History (temporary)
    participant C as Consumer contract

    S->>O: submit_price(asset, price, timestamp)
    O->>O: verify source active & asset registered
    O->>O: validate price > 0, timestamp within threshold
    O->>O: store Submission(asset, source)
    O-->>S: PriceSubmittedEvent
    O->>O: collect active source prices
    alt sources >= min_sources_required
        O->>O: compute median
        O->>O: update Aggregate(asset)
        O->>H: append PriceHistory(asset, ledger)
        O-->>S: PriceAggregatedEvent
    else not enough sources
        O-->>S: SourcesInsufficientEvent
    end
    C->>O: lastprice(asset)
    O-->>C: AggregatePrice (staleness-checked)
```

## Governance Change Data Flow

```mermaid
sequenceDiagram
    autonumber
    participant A as Admin / governance
    participant O as price-oracle
    participant I as Indexer / monitoring

    A->>O: propose config change (off-chain review)
    A->>O: set_min_sources_required / set_resolution / set_decimals ...
    O->>O: require admin auth
    O->>O: validate parameter (InvalidConfiguration on failure)
    O->>O: persist new config value
    O-->>I: config event
    A->>O: add_source / activate_source / remove_source
    O-->>I: SourceAddedEvent / SourceRemovedEvent
    A->>O: register_asset / unregister_asset
    O-->>I: AssetRegisteredEvent / AssetUnregisteredEvent
    A->>O: upgrade(new_wasm_hash)
    O-->>I: ContractUpgradedEvent
```

## Module Structure

> **How this section is maintained:** the diagrams and tables below are generated from the
> source tree (a scripted scan of `mod` declarations, `Cargo.toml` crate dependencies and
> `use` edges), not hand-written. Regenerate them whenever modules are added, moved or
> removed. Anything that is *not* present in the source is marked **Planned (not yet
> implemented)** and must not be relied on by consumers.

### Workspace crates

```mermaid
flowchart TB
    subgraph Contracts["Soroban contract crates (contracts/)"]
        PO["price-oracle<br/>(aggregator, SEP-40)"]
        MO["minimal-oracle<br/>(reference consumer)"]
        OG["oracle-governance<br/>(governance / timelock)"]
        SG["sep40-guard<br/>(SEP-40 conformance guard)"]
    end

    subgraph Shared["Shared crates"]
        COMMON["shared / common types<br/>(if present in workspace)"]
    end

    MO -->|"SEP-40 calls"| PO
    SG -->|"SEP-40 conformance checks"| PO
    OG -->|"admin / config proposals"| PO
    PO --> COMMON
    MO --> COMMON
    OG --> COMMON
    SG --> COMMON
```

Crate-level dependency edges above reflect the workspace `Cargo.toml` dependency graph. The
`shared / common types` node is only drawn when such a crate exists in the workspace; if it
does not, the contracts are self-contained and the node should be dropped on regeneration.

### `contracts/price-oracle/src/` — modules grouped by subsystem

The crate is large (~280 modules). Modules are grouped below by subsystem; the exact file
list is produced by the generator and is intentionally not enumerated by hand.

| Subsystem | Representative modules | Responsibility |
|-----------|------------------------|----------------|
| Entry point & wiring | `lib.rs` | Contract struct, `#[contractimpl]` public endpoints, module declarations |
| Types & errors | `types.rs`, `errors.rs` | Data structures, `DataKey` storage keys, error codes |
| Storage | `storage.rs` (and storage submodules) | Storage helpers, TTL management, key accessors |
| Admin & configuration | `admin.rs` | Admin auth, decimals, thresholds, resolution, deviation limits |
| Assets | `assets.rs` | Asset registration / unregistration |
| Sources | `sources.rs` | Source registration, activation, heartbeat & inactivity tracking |
| Pricing & aggregation | `prices.rs` | Price submission, median aggregation, deviation checks |
| History | `history.rs` | Historical price storage, indexing and queries |
| Events | `events.rs` | Contract event definitions and emitters |
| SEP-40 interface | SEP-40 endpoint modules | `base`, `assets`, `decimals`, `resolution`, `lastprice`, `price`, `prices` |
| Governance hooks | governance-related modules | Proposal / timelock integration points used by `oracle-governance` |
| Testing | `test_helpers.rs`, `test.rs`, `*_test.rs` | Unit tests, shared fixtures, property tests |

**Notes reconciled against the source:**

- The public endpoint count and the number of event/error definitions are *not* fixed
  numbers in this document; they change as the crate evolves. Read them from `lib.rs`,
  `events.rs` and `errors.rs` (or from the generator output) rather than trusting a
  hard-coded count.
- The test suite is split across `test.rs` and per-subsystem test modules; the count of
  tests is reported by `cargo test -p price-oracle --lib`, not by this document.
- **Planned (not yet implemented):** an on-chain timelock/multisig module inside
  `price-oracle` itself. Today, governance is exercised by the admin calling the
  configuration endpoints directly (optionally via `oracle-governance`); the "multisig +
  timelock" box in the system diagram describes the intended deployment pattern, not a
  contract module in this repository.
- **Planned (not yet implemented):** any off-chain indexer or monitoring service shipped
  in this repository. `examples/indexer`, `docs/monitoring` and `scripts/oracle-cli.sh`
  are referenced in the system diagram as *example / operational* tooling; if a path does
  not exist in the tree, treat that box as illustrative only.
=======

## Data Flow

### Price Submission Flow

```
Source calls submit_price()
    ↓
Verify source is registered & authenticated
Verify asset is registered
Validate price > 0 and timestamp within threshold
    ↓
Store price as latest submission for (asset, source) pair
Emit PriceSubmittedEvent
    ↓
Collect all source prices for asset
    ↓
If sufficient sources (≥ min_sources_required):
  - Compute median of all prices
  - Update aggregate price storage
  - Store price in history (temporary storage)
  - Emit PriceAggregatedEvent
    ↓
Else: Emit SourcesInsufficientEvent
```

### Price Query Flow

```
Consumer calls get_price(asset)
    ↓
Check asset is registered
Retrieve aggregate price from persistent storage
    ↓
Apply staleness checks (resolution window)
    ↓
Return AggregatePrice or None
```

## Storage Architecture

### Storage Keys (DataKey enum)

| Key | Type | Purpose |
|-----|------|---------|
| `Admin` | Address | Current admin address |
| `Source(address)` | bool | Registered oracle source flag |
| `AssetRegistered(address)` | bool | Registered asset flag |
| `Submission(asset, source)` | PriceEntry | Latest price from source for asset |
| `Aggregate(asset)` | AggregatePrice | Latest median-aggregated price |
| `PriceHistory(asset, ledger)` | PriceHistoryEntry | Historical price at ledger (temporary) |
| `PriceHistoryLedgers(asset)` | Vec<u32> | Index of history ledgers (persistent) |
| `MinSourcesRequired` | u32 | Minimum sources for aggregation |
| `MaxHistoryLength` | u32 | Max history records per asset |
| `Decimals` | u32 | Price decimal precision |
| `Description` | String | Contract description |
| `Resolution` | u32 | Staleness window in seconds |
| `TimestampThreshold` | u64 | Max future timestamp allowed (seconds) |
| `MaxPriceDeviation` | u32 | Max allowed deviation in basis points (5% = 500) |
| `SourceHeartbeat(source)` | u64 | Last heartbeat timestamp |
| `HeartbeatInterval` | u64 | Required heartbeat interval (seconds) |
| `InactiveSource(source)` | bool | Marked as inactive flag |

### Storage Tiers

- **Persistent Storage**: Admin config, asset/source registries, current aggregate prices
  - TTL: 1000 ledgers + 4000 ledger bump
  - Use case: Long-lived state

- **Temporary Storage**: Historical prices
  - TTL: Configured but typically shorter
  - Use case: Audit trail & back-testing

## Median Computation

The contract uses a **quicksort-based median algorithm**:

```rust
fn compute_median(prices: &Vec<i128>) -> i128 {
    // Sort prices in-place
    sort_prices(&mut sorted);
    
    if even_count {
        // Return average of two middle values
        (sorted[n/2 - 1] + sorted[n/2]) / 2
    } else {
        // Return middle value
        sorted[n/2]
    }
}
```

**Properties**:
- Resistant to outliers (up to 50% of sources can be corrupted)
- Requires minimum sources before aggregation occurs
- Latest timestamp of all contributing sources is recorded

## Admin Functions

### Configuration Management

| Function | Purpose |
|----------|---------|
| `set_min_sources_required(u32)` | Minimum sources for valid aggregation |
| `set_max_history_length(u32)` | Maximum historical records retained |
| `set_decimals(u32)` | Price decimal precision (e.g., 18 for 1e-18) |
| `set_description(String)` | Human-readable contract description |
| `set_resolution(u32)` | Staleness window: prices older than this are stale |
| `set_timestamp_threshold(u64)` | Max allowed future timestamp offset (default: 300s) |
| `set_max_price_deviation(u32)` | Max deviation % in basis points (e.g., 500 = 5%) |
| `set_heartbeat_interval(u64)` | Required heartbeat interval for sources (seconds) |

## Source Heartbeat Mechanism

Sources must periodically call `submit_heartbeat()` to remain active:

```
submit_heartbeat(source) is called
    ↓
Update source.last_heartbeat = now()
If source was inactive:
  - Mark as active
  - Emit SourceActiveAgainEvent
    ↓
Emit SourceHeartbeatEvent
```

**Inactivity Tracking**:
- If `now() > last_heartbeat + heartbeat_interval`, source is marked inactive
- Inactive sources are excluded from aggregation
- Admin can query inactive sources: `get_inactive_sources()` returns count
- Individual check: `is_source_inactive(source)` returns bool

## Event System

Contract emits events for all state changes (see `events.rs` for the authoritative list):

| Event | Trigger | Topics |
|-------|---------|--------|
| `PriceSubmittedEvent` | Price submission | asset, source |
| `PriceAggregatedEvent` | Aggregation success | asset |
| `SourcesInsufficientEvent` | Not enough sources | asset |
| `PriceDeviationFlaggedEvent` | Price exceeds deviation threshold | asset, source |
| `SourceHeartbeatEvent` | Heartbeat submitted | source |
| `SourceInactiveEvent` | Source marked inactive | source |
| `SourceActiveAgainEvent` | Inactive source reactivates | source |
| `SourceAddedEvent` | New source registered | source, admin |
| `SourceRemovedEvent` | Source removed | source, admin |
| `AssetRegisteredEvent` | New asset registered | asset, admin |
| `AssetUnregisteredEvent` | Asset removed | asset, admin |
| `AdminChangedEvent` | Admin role transferred | old_admin, new_admin |
| `ContractUpgradedEvent` | WASM upgraded | new_wasm_hash |

## SEP-40 Oracle Consumer Interface

The contract implements the full SEP-40 standard for oracle consumers:

```
base()              → Asset (USD)
assets()            → Vec<Asset> (all registered assets as Stellar)
decimals()          → u32 (price decimal places)
resolution()        → u32 (staleness window in seconds)
lastprice(asset)    → Option<PriceData> (latest aggregated price)
price(asset, ts)    → Option<PriceData> (price at or before timestamp)
prices(asset, n)    → Option<Vec<PriceData>> (last n prices)
```

## Error Handling

| Code | Name | Scenario |
|------|------|----------|
| 0 | `NotAuthorized` | Caller is not admin or source |
| 1 | `AlreadyInitialized` | Contract already initialized |
| 2 | `AssetNotRegistered` | Asset not in registry |
| 3 | `AssetAlreadyRegistered` | Asset already registered |
| 4 | `SourceAlreadyExists` | Source already registered |
| 5 | `SourceNotFound` | Source not found |
| 6 | `InsufficientSources` | Not enough sources for aggregation |
| 7 | `InvalidPrice` | Price ≤ 0 |
| 8 | `NoData` | No price data available |
| 9 | `InvalidTimestamp` | Timestamp too far in future |
| 10 | `InvalidConfiguration` | Invalid config parameter |
| 11 | `DescriptionTooLong` | Description exceeds 256 chars |

> The table above is a summary; `errors.rs` is the source of truth for error codes and
> their numeric values.

## Testing Strategy

- **Unit tests** (run `cargo test -p price-oracle --lib` for the current count) covering:
  - Admin functions & authorization
  - Asset & source management
  - Price submission & aggregation
  - Median calculation (odd/even cases)
  - Historical price queries
  - SEP-40 interface compliance
  - Authorization & error cases
  - Heartbeat & inactivity tracking
  - Deviation threshold checks
- **Property-based tests** (proptest) for median invariants
- All tests pass with zero warnings

## Security Considerations

1. **Authorization**: All admin functions require admin signature; all source functions require source signature
2. **Median Aggregation**: Naturally resistant to up to 50% malicious sources
3. **Timestamp Validation**: Prevents far-future prices that could mislead consumers
4. **TTL Management**: Automatic cleanup of stale data via Soroban's persistent/temporary storage
5. **History Pruning**: Automatic removal of oldest prices when max_history_length is exceeded

## Performance Characteristics

- **Median Computation**: O(n log n) quicksort on active source prices
- **Storage Operations**: O(1) for price lookups, O(n) for full history scan
- **Gas Cost**: Depends on number of sources; designed for ~10-20 sources per asset
