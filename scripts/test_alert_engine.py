#!/usr/bin/env python3
"""Unit tests for scripts/alert_engine.py (#1020)."""
from __future__ import annotations

import unittest

from alert_engine import (
    AlertEngine,
    AlertRuleConfig,
    SinkConfig,
    dispatch_alert,
    format_payload,
)


class AlertEngineTest(unittest.TestCase):
    def test_staleness_alert_and_recovery(self) -> None:
        engine = AlertEngine(
            AlertRuleConfig(staleness_threshold_secs=60, cooldown_secs=300)
        )
        engine.record_submission("XLM", "src1", 1000, timestamp=100.0)

        self.assertEqual(engine.evaluate(now=150.0), [])

        alerts = engine.evaluate(now=200.0)
        stale = [a for a in alerts if a.rule == "feed_stale"]
        self.assertEqual(len(stale), 1)
        self.assertEqual(stale[0].severity, "critical")
        self.assertEqual(stale[0].subject, "XLM")

        # Cooldown suppresses duplicate alerts.
        alerts_dup = engine.evaluate(now=250.0)
        self.assertEqual([a for a in alerts_dup if a.rule == "feed_stale"], [])

        # Recovery clears active alert.
        engine.record_submission("XLM", "src1", 1010, timestamp=260.0)
        recovered = engine.evaluate(now=270.0)
        resolved = [a for a in recovered if a.rule == "feed_stale" and a.severity == "resolved"]
        self.assertEqual(len(resolved), 1)

    def test_disagreement_alert(self) -> None:
        engine = AlertEngine(
            AlertRuleConfig(
                staleness_threshold_secs=300,
                disagreement_threshold_bps=500,
                min_sources_for_disagreement=2,
            )
        )
        engine.record_submission("BTC", "src1", 100_000, timestamp=1000.0)
        engine.record_submission("BTC", "src2", 110_000, timestamp=1005.0)

        alerts = engine.evaluate(now=1010.0)
        disagree = [a for a in alerts if a.rule == "source_disagreement"]
        self.assertEqual(len(disagree), 1)
        self.assertEqual(disagree[0].severity, "warning")
        self.assertGreater(disagree[0].details["spread_bps"], 500)

    def test_source_silence_alert(self) -> None:
        engine = AlertEngine(
            AlertRuleConfig(
                staleness_threshold_secs=1000,
                source_silence_threshold_secs=120,
            )
        )
        engine.record_submission("ETH", "src_quiet", 3000, timestamp=100.0)
        engine.record_submission("ETH", "src_active", 3001, timestamp=250.0)

        alerts = engine.evaluate(now=260.0)
        silent = [a for a in alerts if a.rule == "source_silent"]
        self.assertEqual(len(silent), 1)
        self.assertEqual(silent[0].subject, "src_quiet")

    def test_sink_payload_formats_and_dispatch(self) -> None:
        engine = AlertEngine(AlertRuleConfig(staleness_threshold_secs=10))
        engine.record_submission("USDC", "src1", 1_000_000, timestamp=1.0)
        alert = [a for a in engine.evaluate(now=100.0) if a.rule == "feed_stale"][0]

        webhook = format_payload("webhook", alert)
        self.assertEqual(webhook["rule"], "feed_stale")

        slack = format_payload("slack", alert)
        self.assertIn("text", slack)
        self.assertIn("attachments", slack)

        discord = format_payload("discord", alert)
        self.assertIn("content", discord)
        self.assertIn("embeds", discord)

        captured: list[tuple[str, dict]] = []
        dispatch_alert(
            SinkConfig(kind="slack", url="https://hooks.slack.test/x", name="test"),
            alert,
            sender=lambda url, payload: captured.append((url, payload)),
        )
        self.assertEqual(len(captured), 1)
        self.assertEqual(captured[0][0], "https://hooks.slack.test/x")


if __name__ == "__main__":
    unittest.main()
