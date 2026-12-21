# Issue Label Taxonomy (#880, #1024)

This document defines the repository's canonical issue label taxonomy so
contributors can filter issues by domain area, priority, and estimated size.

## Label Groups

### Area (`area/*`)

| Label | Color | Description |
|---|---|---|
| `area/core` | `#1d76db` | Core contract logic, aggregation math, storage, SEP-40 |
| `area/governance` | `#5319e7` | Admin, multisig, timelock, proposals, voting |
| `area/relay` | `#0e8a16` | Relayers, signed submissions, cross-chain bridges |
| `area/economics` | `#fbca04` | Fees, bonds, staking, slashing, subscriptions |
| `area/infra` | `#006b75` | Explorer, indexers, alerting, metrics, deployment |
| `area/sdk` | `#c5def5` | Client SDKs, CLI wrappers, ABI generation |
| `area/docs` | `#0075ca` | Documentation, ADRs, runbooks, community guides |
| `area/ci` | `#d4c5f9` | CI workflows, security gates, tooling, scripts |

### Priority (`priority/*`)

| Label | Color | Description |
|---|---|---|
| `priority/p0` | `#b60205` | Build breakage, critical security vulnerability, or blocker |
| `priority/p1` | `#d93f0b` | High-impact correctness, security, or core functionality bug |
| `priority/p2` | `#fbca04` | Standard enhancement, hardening, or medium-priority bug |
| `priority/p3` | `#c2e0c6` | Nice-to-have polish, docs, or low-urgency cleanup |

### Size (`size/*`)

| Label | Color | Description |
|---|---|---|
| `size/s` | `#bfdadc` | Small (< 1 hour, single file or minor change) |
| `size/m` | `#fef2c0` | Medium (few hours, targeted module + tests) |
| `size/l` | `#f9d0c4` | Large (multi-module feature or significant refactor) |

## Applying Labels (Maintainers)

Run [`scripts/apply_labels.py`](../../scripts/apply_labels.py) with maintainer
credentials via the GitHub CLI:

```bash
# Preview label creation and issue classification without mutating GitHub:
python3 scripts/apply_labels.py --dry-run

# Create labels and apply them to all open issues:
python3 scripts/apply_labels.py
```
