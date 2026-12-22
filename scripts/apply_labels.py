#!/usr/bin/env python3
"""Create and apply the repository label taxonomy (#880, #1024).

Requires `gh` CLI authenticated with repository maintainer/triage permissions.
Use `--dry-run` to preview the labels that would be created and applied.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys

DEFAULT_REPO = "Stellar-Unified-Price-Oracle/Stellar-Unified-Price-Oracle-Aggregator-API-Contract"

LABELS: list[tuple[str, str, str]] = [
    # area/*
    ("area/core", "1d76db", "Core contract logic, aggregation math, storage, SEP-40"),
    ("area/governance", "5319e7", "Admin, multisig, timelock, proposals, voting"),
    ("area/relay", "0e8a16", "Relayers, signed submissions, cross-chain bridges"),
    ("area/economics", "fbca04", "Fees, bonds, staking, slashing, subscriptions"),
    ("area/infra", "006b75", "Explorer, indexers, alerting, metrics, deployment"),
    ("area/sdk", "c5def5", "Client SDKs, CLI wrappers, ABI generation"),
    ("area/docs", "0075ca", "Documentation, ADRs, runbooks, community guides"),
    ("area/ci", "d4c5f9", "CI workflows, security gates, tooling, scripts"),
    # priority/*
    ("priority/p0", "b60205", "Build breakage, critical security issue, or blocker"),
    ("priority/p1", "d93f0b", "High-impact correctness, security, or core bug"),
    ("priority/p2", "fbca04", "Standard enhancement, hardening, or medium bug"),
    ("priority/p3", "c2e0c6", "Low-urgency polish, docs, or cleanup"),
    # size/*
    ("size/s", "bfdadc", "Small (< 1 hour)"),
    ("size/m", "fef2c0", "Medium (few hours)"),
    ("size/l", "f9d0c4", "Large (multi-module feature/refactor)"),
]


def run_gh(args: list[str]) -> str:
    proc = subprocess.run(["gh", *args], check=True, capture_output=True, text=True)
    return proc.stdout


def infer_labels(title: str, existing: set[str]) -> list[str]:
    lower = title.lower()
    out: list[str] = []

    if "[security]" in lower or "[correctness]" in lower:
        out.append("area/core")
        out.append("priority/p1")
    elif "[infra]" in lower or "explorer" in lower or "alerting" in lower:
        out.append("area/infra")
        out.append("priority/p2")
    elif "[community]" in lower or "[docs]" in lower:
        out.append("area/docs")
        out.append("priority/p3")
    elif "governance" in lower or "multisig" in lower or "timelock" in lower:
        out.append("area/governance")
        out.append("priority/p2")
    elif "relay" in lower or "bridge" in lower or "axelar" in lower or "layerzero" in lower:
        out.append("area/relay")
        out.append("priority/p2")
    elif "fee" in lower or "bond" in lower or "stake" in lower or "slash" in lower:
        out.append("area/economics")
        out.append("priority/p2")
    elif "[ci]" in lower or "build" in lower or "clippy" in lower or "fmt" in lower:
        out.append("area/ci")
        out.append("priority/p0" if "p0" in lower or "build" in lower else "priority/p2")
    elif "sdk" in lower or "cli" in lower:
        out.append("area/sdk")
        out.append("priority/p2")
    else:
        out.append("area/core")
        out.append("priority/p2")

    return [lbl for lbl in out if lbl not in existing]


def main() -> int:
    parser = argparse.ArgumentParser(description="Create and apply repo labels (#880, #1024)")
    parser.add_argument("--repo", default=DEFAULT_REPO, help="owner/repo")
    parser.add_argument("--dry-run", action="store_true", help="Print actions without mutating GitHub")
    args = parser.parse_args()

    for name, color, desc in LABELS:
        if args.dry_run:
            print(f"[DRY-RUN] ensure label {name} (#{color}) - {desc}")
        else:
            run_gh(["label", "create", name, "-R", args.repo, "--color", color, "--description", desc, "--force"])

    raw = run_gh(["issue", "list", "-R", args.repo, "--state", "open", "--limit", "500", "--json", "number,title,labels"])
    issues = json.loads(raw)

    for issue in issues:
        num = issue["number"]
        title = issue["title"]
        existing = {lbl["name"] for lbl in issue.get("labels", [])}
        to_add = infer_labels(title, existing)
        if not to_add:
            continue
        if args.dry_run:
            print(f"[DRY-RUN] #{num} {title} -> add {to_add}")
        else:
            run_gh(["issue", "edit", str(num), "-R", args.repo, "--add-label", ",".join(to_add)])
            print(f"Labeled #{num}: {', '.join(to_add)}")

    return 0


if __name__ == "__main__":
    sys.exit(main())
