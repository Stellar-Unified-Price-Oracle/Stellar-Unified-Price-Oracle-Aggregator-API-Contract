#!/usr/bin/env python3
"""Off-chain alerting rule engine for the Stellar Unified Price Oracle (#1020).

Polls a Soroban RPC `getEvents` endpoint (or consumes events directly in tests)
and evaluates three incident rules:

1. **staleness** (`feed_stale`) — an asset has not received an aggregate or
   price update within `staleness_threshold_secs`.
2. **disagreement** (`source_disagreement`) — the spread across active source
   prices for an asset exceeds `disagreement_threshold_bps` relative to the
   median price.
3. **source_silence** (`source_silent`) — a known oracle source has not
   submitted any price within `source_silence_threshold_secs`.

Alerts are dispatched to one or more configured destinations: generic JSON
webhook, Slack incoming webhook, or Discord incoming webhook. Deduplication /
cooldown is tracked per `(rule, subject)` so recurring polls do not spam
channels, and recovery notifications are emitted when an active alert clears.

Usage:
    python3 scripts/alert_engine.py --config scripts/alert_engine_config.example.toml
    python3 scripts/alert_engine.py --config my_alerts.toml --once --dry-run
"""
from __future__ import annotations

import argparse
import json
import logging
import statistics
import time
import tomllib
import urllib.error
import urllib.request
from dataclasses import dataclass, field
from typing import Any, Callable, Optional

logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(message)s")
log = logging.getLogger("oracle-alert-engine")


@dataclass(frozen=True)
class AlertRuleConfig:
    """Thresholds and cooldown configuration for the alerting engine."""

    staleness_threshold_secs: int = 300
    disagreement_threshold_bps: int = 500
    source_silence_threshold_secs: int = 600
    cooldown_secs: int = 300
    min_sources_for_disagreement: int = 2


@dataclass(frozen=True)
class SinkConfig:
    """Notification sink configuration (`webhook`, `slack`, or `discord`)."""

    kind: str  # "webhook" | "slack" | "discord"
    url: str
    name: str = ""


@dataclass(frozen=True)
class Alert:
    """A single firing or resolved alert produced by `AlertEngine`."""

    rule: str
    severity: str  # "warning" | "critical" | "resolved"
    subject: str
    message: str
    timestamp: float
    details: dict[str, Any] = field(default_factory=dict)

    @property
    def key(self) -> tuple[str, str]:
        return (self.rule, self.subject)


@dataclass
class EngineConfig:
    rpc_url: str = "https://soroban-testnet.stellar.org"
    contract_id: str = ""
    poll_interval_secs: int = 15
    rules: AlertRuleConfig = field(default_factory=AlertRuleConfig)
    sinks: list[SinkConfig] = field(default_factory=list)


def load_config(path: str) -> EngineConfig:
    with open(path, "rb") as fh:
        raw = tomllib.load(fh)

    rules_raw = raw.get("rules", {})
    rules = AlertRuleConfig(
        staleness_threshold_secs=int(rules_raw.get("staleness_threshold_secs", 300)),
        disagreement_threshold_bps=int(rules_raw.get("disagreement_threshold_bps", 500)),
        source_silence_threshold_secs=int(
            rules_raw.get("source_silence_threshold_secs", 600)
        ),
        cooldown_secs=int(rules_raw.get("cooldown_secs", 300)),
        min_sources_for_disagreement=int(
            rules_raw.get("min_sources_for_disagreement", 2)
        ),
    )

    sinks: list[SinkConfig] = []
    for item in raw.get("sinks", []):
        kind = str(item["kind"]).lower()
        if kind not in ("webhook", "slack", "discord"):
            raise ValueError(f"Unsupported sink kind: {kind!r}")
        sinks.append(SinkConfig(kind=kind, url=str(item["url"]), name=str(item.get("name", kind))))

    return EngineConfig(
        rpc_url=str(raw.get("rpc_url", "https://soroban-testnet.stellar.org")),
        contract_id=str(raw.get("contract_id", "")),
        poll_interval_secs=int(raw.get("poll_interval_secs", 15)),
        rules=rules,
        sinks=sinks,
    )


class AlertEngine:
    """Stateful, RPC-free rule evaluator for oracle incident detection."""

    def __init__(self, rules: Optional[AlertRuleConfig] = None) -> None:
        self.rules = rules or AlertRuleConfig()
        # asset -> last observed update timestamp (epoch seconds)
        self.asset_last_update: dict[str, float] = {}
        # asset -> {source: (price, timestamp)}
        self.asset_source_prices: dict[str, dict[str, tuple[int, float]]] = {}
        # source -> last observed submission timestamp (epoch seconds)
        self.source_last_seen: dict[str, float] = {}
        # (rule, subject) -> last alert dispatch timestamp
        self._last_fired: dict[tuple[str, str], float] = {}
        # currently active incident keys for recovery tracking
        self._active: set[tuple[str, str]] = set()

    def record_submission(
        self, asset: str, source: str, price: int, timestamp: float
    ) -> None:
        """Record a `PriceSubmittedEvent` observation."""
        self.asset_last_update[asset] = max(
            self.asset_last_update.get(asset, 0.0), timestamp
        )
        self.source_last_seen[source] = max(
            self.source_last_seen.get(source, 0.0), timestamp
        )
        prices = self.asset_source_prices.setdefault(asset, {})
        prev = prices.get(source)
        if prev is None or timestamp >= prev[1]:
            prices[source] = (price, timestamp)

    def record_aggregate(self, asset: str, timestamp: float) -> None:
        """Record an aggregate update timestamp for an asset."""
        self.asset_last_update[asset] = max(
            self.asset_last_update.get(asset, 0.0), timestamp
        )

    def evaluate(self, now: Optional[float] = None) -> list[Alert]:
        """Evaluate all rules at timestamp `now` and return alerts to dispatch."""
        ts = time.time() if now is None else now
        candidates: dict[tuple[str, str], Alert] = {}

        # 1. Staleness rule
        for asset, last_ts in self.asset_last_update.items():
            age = ts - last_ts
            if age > self.rules.staleness_threshold_secs:
                alert = Alert(
                    rule="feed_stale",
                    severity="critical",
                    subject=asset,
                    message=(
                        f"Asset {asset} is stale: last update was {age:.0f}s ago "
                        f"(threshold {self.rules.staleness_threshold_secs}s)"
                    ),
                    timestamp=ts,
                    details={
                        "asset": asset,
                        "age_secs": round(age, 2),
                        "threshold_secs": self.rules.staleness_threshold_secs,
                        "last_update": last_ts,
                    },
                )
                candidates[alert.key] = alert

        # 2. Source disagreement rule (only considers non-stale submissions)
        for asset, sources in self.asset_source_prices.items():
            fresh_prices = [
                price
                for price, src_ts in sources.values()
                if (ts - src_ts) <= self.rules.staleness_threshold_secs and price > 0
            ]
            if len(fresh_prices) < self.rules.min_sources_for_disagreement:
                continue
            median_price = statistics.median(fresh_prices)
            if median_price <= 0:
                continue
            spread = max(fresh_prices) - min(fresh_prices)
            spread_bps = int((spread * 10_000) / median_price)
            if spread_bps > self.rules.disagreement_threshold_bps:
                alert = Alert(
                    rule="source_disagreement",
                    severity="warning",
                    subject=asset,
                    message=(
                        f"Source disagreement on {asset}: spread is {spread_bps} bps "
                        f"(threshold {self.rules.disagreement_threshold_bps} bps) "
                        f"across {len(fresh_prices)} sources"
                    ),
                    timestamp=ts,
                    details={
                        "asset": asset,
                        "spread_bps": spread_bps,
                        "threshold_bps": self.rules.disagreement_threshold_bps,
                        "num_sources": len(fresh_prices),
                        "min_price": min(fresh_prices),
                        "max_price": max(fresh_prices),
                        "median_price": median_price,
                    },
                )
                candidates[alert.key] = alert

        # 3. Source silence rule
        for source, last_ts in self.source_last_seen.items():
            silence = ts - last_ts
            if silence > self.rules.source_silence_threshold_secs:
                alert = Alert(
                    rule="source_silent",
                    severity="warning",
                    subject=source,
                    message=(
                        f"Oracle source {source} has been silent for {silence:.0f}s "
                        f"(threshold {self.rules.source_silence_threshold_secs}s)"
                    ),
                    timestamp=ts,
                    details={
                        "source": source,
                        "silence_secs": round(silence, 2),
                        "threshold_secs": self.rules.source_silence_threshold_secs,
                        "last_seen": last_ts,
                    },
                )
                candidates[alert.key] = alert

        to_emit: list[Alert] = []

        # Firing alerts with cooldown deduplication
        for key, alert in candidates.items():
            last_sent = self._last_fired.get(key)
            if last_sent is None or (ts - last_sent) >= self.rules.cooldown_secs:
                self._last_fired[key] = ts
                self._active.add(key)
                to_emit.append(alert)

        # Resolved alerts for keys that were active and are no longer firing
        resolved_keys = [key for key in self._active if key not in candidates]
        for key in resolved_keys:
            rule, subject = key
            self._active.discard(key)
            self._last_fired.pop(key, None)
            to_emit.append(
                Alert(
                    rule=rule,
                    severity="resolved",
                    subject=subject,
                    message=f"RESOLVED: {rule} cleared for {subject}",
                    timestamp=ts,
                    details={"rule": rule, "subject": subject},
                )
            )

        return to_emit


def format_payload(sink_kind: str, alert: Alert) -> dict[str, Any]:
    """Format an `Alert` into a webhook, Slack, or Discord JSON payload."""
    if sink_kind == "slack":
        emoji = {"critical": ":red_circle:", "warning": ":warning:", "resolved": ":white_check_mark:"}.get(
            alert.severity, ":bell:"
        )
        return {
            "text": f"{emoji} *[{alert.severity.upper()}] {alert.rule}* — {alert.message}",
            "attachments": [
                {
                    "color": {
                        "critical": "#d73a4a",
                        "warning": "#e3b341",
                        "resolved": "#2da44e",
                    }.get(alert.severity, "#6e7781"),
                    "fields": [
                        {"title": k, "value": str(v), "short": True}
                        for k, v in alert.details.items()
                    ],
                }
            ],
        }
    if sink_kind == "discord":
        color = {
            "critical": 0xD73A4A,
            "warning": 0xE3B341,
            "resolved": 0x2DA44E,
        }.get(alert.severity, 0x6E7781)
        return {
            "content": f"**[{alert.severity.upper()}] {alert.rule}** — {alert.message}",
            "embeds": [
                {
                    "title": f"{alert.rule} ({alert.subject})",
                    "description": alert.message,
                    "color": color,
                    "fields": [
                        {"name": k, "value": str(v), "inline": True}
                        for k, v in alert.details.items()
                    ],
                }
            ],
        }
    # Generic JSON webhook
    return {
        "rule": alert.rule,
        "severity": alert.severity,
        "subject": alert.subject,
        "message": alert.message,
        "timestamp": alert.timestamp,
        "details": alert.details,
    }


def dispatch_alert(
    sink: SinkConfig,
    alert: Alert,
    sender: Optional[Callable[[str, dict[str, Any]], None]] = None,
) -> None:
    """Send a formatted alert payload to a sink."""
    payload = format_payload(sink.kind, alert)
    if sender is not None:
        sender(sink.url, payload)
        return
    body = json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(
        sink.url,
        data=body,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=10) as resp:
            log.info("Dispatched %s/%s to %s (%s)", alert.rule, alert.severity, sink.name, resp.status)
    except urllib.error.URLError as exc:
        log.error("Failed to dispatch alert to %s: %s", sink.name, exc)


def fetch_events(rpc_url: str, contract_id: str, cursor: Optional[str]) -> tuple[list[dict[str, Any]], Optional[str]]:
    """Call Soroban RPC `getEvents` for a single contract."""
    params: dict[str, Any] = {
        "filters": [{"type": "contract", "contractIds": [contract_id]}],
        "pagination": {"limit": 100},
    }
    if cursor:
        params["pagination"]["cursor"] = cursor

    req_body = json.dumps(
        {"jsonrpc": "2.0", "id": 1, "method": "getEvents", "params": params}
    ).encode("utf-8")
    req = urllib.request.Request(
        rpc_url,
        data=req_body,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=15) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    result = data.get("result", {})
    events = result.get("events", [])
    next_cursor = result.get("cursor")
    return events, next_cursor


def ingest_rpc_events(engine: AlertEngine, events: list[dict[str, Any]]) -> None:
    """Ingest simplified Soroban RPC event records into `AlertEngine`."""
    for ev in events:
        topics = ev.get("topic", [])
        value = ev.get("value", {})
        if not isinstance(value, dict):
            continue
        topic_name = str(topics[0]) if topics else ""
        if "price_submitted" in topic_name or "PriceSubmitted" in topic_name:
            asset = str(value.get("asset", topics[1] if len(topics) > 1 else "unknown"))
            source = str(value.get("source", topics[2] if len(topics) > 2 else "unknown"))
            price = int(value.get("price", 0))
            ts = float(value.get("timestamp", time.time()))
            engine.record_submission(asset=asset, source=source, price=price, timestamp=ts)
        elif "price_updated" in topic_name or "PriceUpdated" in topic_name:
            asset = str(value.get("asset", topics[1] if len(topics) > 1 else "unknown"))
            ts = float(value.get("timestamp", time.time()))
            engine.record_aggregate(asset=asset, timestamp=ts)


def main() -> None:
    parser = argparse.ArgumentParser(description="Off-chain alerting engine for Stellar Price Oracle")
    parser.add_argument("--config", required=True, help="Path to TOML configuration file")
    parser.add_argument("--once", action="store_true", help="Run a single poll/evaluate cycle and exit")
    parser.add_argument("--dry-run", action="store_true", help="Log alerts instead of posting to sinks")
    args = parser.parse_args()

    cfg = load_config(args.config)
    engine = AlertEngine(cfg.rules)
    cursor: Optional[str] = None

    while True:
        try:
            if cfg.contract_id:
                events, cursor = fetch_events(cfg.rpc_url, cfg.contract_id, cursor)
                ingest_rpc_events(engine, events)
            alerts = engine.evaluate()
            for alert in alerts:
                if args.dry_run or not cfg.sinks:
                    log.info("[DRY-RUN] %s", json.dumps(format_payload("webhook", alert)))
                else:
                    for sink in cfg.sinks:
                        dispatch_alert(sink, alert)
        except Exception as exc:
            log.error("Alert engine cycle failed: %s", exc)

        if args.once:
            break
        time.sleep(cfg.poll_interval_secs)


if __name__ == "__main__":
    main()
