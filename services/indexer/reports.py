"""Off-chain analytics, scorecards, dashboards and transparency reports (#1001).

The contract emits raw events only; every derived report is computed here from
the indexer's SQLite store so the on-chain WASM stays small. Each function is a
pure read over the ``events`` table (see ``services/indexer/indexer.py``) and
returns plain dicts that the explorer / API can serialise directly.

Reports implemented:

* ``transparency_report`` — mirrors ``contracts/price-oracle/src/transparency_report.rs``
  (per-period event counts, participating sources, uptime bps, fees).
* ``relayer_dashboard`` — mirrors ``relayer_dashboard.rs`` (per-relayer volume,
  latency, per-asset breakdown and percentile rank).
* ``source_scorecards`` — mirrors ``scorecards.rs`` (per-source accuracy).
* ``coverage_report`` — mirrors ``coverage.rs`` (independent coverage per asset).
"""
from __future__ import annotations

import sqlite3
from typing import Any, Optional

# Report cadence: one transparency report per 7 days (transparency_report.rs).
CADENCE_SECS = 7 * 24 * 3_600

# Event kinds feeding the transparency report (EventKind in transparency_report.rs).
KIND_SUBMISSION = 0
KIND_ROUND_OK = 1
KIND_ROUND_DEGRADED = 2
KIND_CORRECTION = 3
KIND_FEE = 4


def period_of(timestamp: int) -> int:
    """Bucket a unix timestamp into its fixed ``CADENCE_SECS`` period."""
    return timestamp // CADENCE_SECS


def _rows(db: sqlite3.Connection, sql: str, params: tuple = ()) -> list[sqlite3.Row]:
    db.row_factory = sqlite3.Row
    return list(db.execute(sql, params))


def _kind(row: sqlite3.Row) -> int:
    """Best-effort mapping of an indexed event row to an ``EventKind``."""
    name = (row["kind"] or "").lower()
    if "fee" in name:
        return KIND_FEE
    if "correct" in name:
        return KIND_CORRECTION
    if "degrad" in name or "fail" in name:
        return KIND_ROUND_DEGRADED
    if "round" in name or "aggregat" in name:
        return KIND_ROUND_OK
    return KIND_SUBMISSION


def transparency_report(db: sqlite3.Connection, period: int) -> dict[str, Any]:
    """Build the transparency report for ``period`` from raw events."""
    start, end = period * CADENCE_SECS, (period + 1) * CADENCE_SECS
    rows = _rows(
        db,
        "SELECT kind, source, amount, timestamp FROM events "
        "WHERE timestamp >= ? AND timestamp < ?",
        (start, end),
    )
    submissions = rounds_total = rounds_ok = 0
    fees = 0
    sources: set[str] = set()
    for row in rows:
        kind = _kind(row)
        if kind == KIND_SUBMISSION:
            submissions += 1
            if row["source"]:
                sources.add(row["source"])
        elif kind == KIND_ROUND_OK:
            rounds_total += 1
            rounds_ok += 1
        elif kind == KIND_ROUND_DEGRADED:
            rounds_total += 1
        elif kind == KIND_FEE:
            fees += int(row["amount"] or 0)
    uptime_bps = (rounds_ok * 10_000 // rounds_total) if rounds_total else 0
    return {
        "period": period,
        "event_count": len(rows),
        "participating_sources": len(sources),
        "submissions": submissions,
        "rounds_total": rounds_total,
        "uptime_bps": uptime_bps,
        "fees": fees,
    }


def relayer_dashboard(db: sqlite3.Connection, relayer: str) -> dict[str, Any]:
    """Per-relayer operational metrics plus a percentile rank vs all relayers."""
    rows = _rows(
        db,
        "SELECT relayer, asset, latency, fee, reward FROM events "
        "WHERE relayer IS NOT NULL",
    )
    totals: dict[str, dict[str, Any]] = {}
    for row in rows:
        entry = totals.setdefault(
            row["relayer"],
            {"submissions": 0, "latency_sum": 0, "fees": 0, "rewards": 0, "assets": {}},
        )
        entry["submissions"] += 1
        entry["latency_sum"] += int(row["latency"] or 0)
        entry["fees"] += int(row["fee"] or 0)
        entry["rewards"] += int(row["reward"] or 0)
        asset = row["asset"] or "unknown"
        entry["assets"][asset] = entry["assets"].get(asset, 0) + 1

    mine = totals.get(relayer)
    if mine is None:
        return {"relayer": relayer, "submissions": 0, "percentile_bps": 0, "assets": {}}
    below = sum(1 for e in totals.values() if e["submissions"] < mine["submissions"])
    percentile_bps = (below * 10_000 // max(len(totals) - 1, 1)) if len(totals) > 1 else 10_000
    return {
        "relayer": relayer,
        "submissions": mine["submissions"],
        "avg_latency": mine["latency_sum"] // mine["submissions"],
        "fees": mine["fees"],
        "rewards": mine["rewards"],
        "assets": mine["assets"],
        "percentile_bps": percentile_bps,
    }


def source_scorecards(db: sqlite3.Connection) -> list[dict[str, Any]]:
    """Per-source accuracy scorecards derived from recorded round outcomes."""
    rows = _rows(
        db,
        "SELECT source, accuracy_bps FROM events "
        "WHERE source IS NOT NULL AND accuracy_bps IS NOT NULL",
    )
    agg: dict[str, list[int]] = {}
    for row in rows:
        agg.setdefault(row["source"], []).append(int(row["accuracy_bps"]))
    cards = []
    for source, scores in agg.items():
        cards.append(
            {
                "source": source,
                "rounds": len(scores),
                "accuracy_bps": sum(scores) // len(scores),
            }
        )
    cards.sort(key=lambda c: (-c["accuracy_bps"], c["source"]))
    return cards


def coverage_report(db: sqlite3.Connection, asset: Optional[str] = None) -> list[dict[str, Any]]:
    """Independent coverage per asset: distinct sources and failure domains."""
    sql = (
        "SELECT asset, source, infra, upstream, owner FROM events "
        "WHERE asset IS NOT NULL AND source IS NOT NULL"
    )
    params: tuple = ()
    if asset is not None:
        sql += " AND asset = ?"
        params = (asset,)
    rows = _rows(db, sql, params)
    per_asset: dict[str, dict[str, Any]] = {}
    for row in rows:
        entry = per_asset.setdefault(row["asset"], {"sources": set(), "domains": set()})
        entry["sources"].add(row["source"])
        entry["domains"].add(
            (row["infra"] or "unknown", row["upstream"] or "unknown", row["owner"] or "unknown")
        )
    return [
        {
            "asset": name,
            "sources": len(entry["sources"]),
            "independent_domains": len(entry["domains"]),
        }
        for name, entry in sorted(per_asset.items())
    ]
