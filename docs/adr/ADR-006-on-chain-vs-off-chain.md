# ADR-006: On-Chain vs Off-Chain Responsibilities

- Status: Accepted
- Date: 2026-12-17
- Issue: #1065

## Context

The contract has accumulated analytics endpoints, alerting helpers, dashboard
scorecards, and monitoring utilities that run inside the WASM. Each adds to
the contract size, increases per-call gas, and grows the on-chain footprint.
Stellar's execution model charges real fees for every byte stored and every
CPU instruction executed, so the boundary between what belongs in the contract
and what belongs in off-chain tooling directly affects cost and security.

## Decision

The contract is responsible for exactly what on-chain consumers cannot safely
compute themselves:

1. **Aggregation** — accept price submissions from permissioned sources,
   compute the aggregate (median by default, configurable per asset), and
   store the result.
2. **History** — retain the rolling window of past aggregates that SEP-40
   requires (`prices(asset, records)`).
3. **Authorization gates** — enforce admin and source authentication on every
   mutating call.
4. **SEP-40 interface** — expose `lastprice`, `prices`, `base`, `decimals`,
   `assets`, `sources`, `resolution`.
5. **Minimal events** — emit one event per state-changing operation so that
   indexers can reconstruct state without polling.

Everything else is off-chain:

- **Analytics and dashboards** — compute volatility, spread, and TWAP from
  the event stream or the history endpoint in an indexer or subgraph.
- **Alerting** — subscribe to events off-chain; do not add `is_stale` or
  deviation-check entry points to the contract.
- **Scorecards and reputation** — maintain source accuracy scores in a
  database, not in persistent contract storage.
- **Monitoring** — health-check scripts call `lastprice` and compare the
  result to an off-chain reference; they do not need a contract endpoint.

The only exception is a lightweight **depeg guard**: emitting a single event
when a stablecoin price deviates beyond a threshold is acceptable because
the check is O(1) and the event allows indexers to surface it without polling.

## Alternatives considered

**Keep analytics on-chain for composability.** Rejected: on-chain TWAP and
volatility require iterating history on every call, which scales poorly and
makes the contract a bottleneck. Consumer contracts that need TWAP should use
a dedicated TWAP oracle.

**Move all events off-chain.** Rejected: without events, indexers must poll
every asset on every ledger to detect changes. A single compact event per
submission is the minimum to keep indexers efficient.

## Consequences

- New feature proposals that add analytics, monitoring, or reporting logic to
  the contract require an ADR that justifies the on-chain placement against
  this policy.
- Existing analytics endpoints are candidates for removal in a future cleanup
  ADR if they are shown to have no on-chain consumers.
- Off-chain tooling (indexer adapters, reference node) is the correct home for
  aggregated metrics.

## Rollback

This is a policy ADR. No code change is required to adopt it; existing code is
unaffected. Future PRs that violate the policy are blocked at review.
