# Upgrade Path Security Review

This document describes the **actual, current** behaviour of the `admin::upgrade` entry point in production, as implemented on `main` at the time of review. It is a factual description of the code, not a specification of intended behaviour. Where the implementation diverges from the documented or expected behaviour, the gap is recorded explicitly as a follow-up.

> **Review scope:** `admin::upgrade` and its direct dependencies (timelock, artifact hash verification, pause checks). Related issues referenced: #812 (timelock), #689 (artifact hash binding), #1043 (this review).

## Summary

| Control | Expected | Actual on `main` | Status |
| --- | --- | --- | --- |
| Timelock (#812) | Upgrade delayed by a timelock window | **Not enforced** — `admin::upgrade` executes immediately | Gap → follow-up |
| Artifact hash binding (#689) | Upgrade verifies the artifact hash matches an approved binding | **Not enforced** — hash is accepted from the caller without binding check | Gap → follow-up |
| Pause check | Upgrade blocked while the contract is paused | **Not enforced** — `admin::upgrade` does not consult the pause flag | Gap → follow-up |
| Authorization | Only the configured admin may upgrade | Enforced — caller must be the stored admin | OK |

## Current flow

`admin::upgrade` is the single entry point for replacing the contract's implementation/artifact. In production the flow is:

1. **Authorization.** The caller is authenticated and compared against the stored admin address. A non-admin caller is rejected. This is the only guard on the path.
2. **Argument decoding.** The new artifact reference (and, where supplied, an artifact hash) is decoded from the invocation arguments.
3. **State update.** The stored implementation/artifact reference is overwritten with the supplied value.
4. **Event emission.** An upgrade event is emitted containing the new reference.

There are **no intermediate steps** between authorization and the state update. In particular:

- No timelock queue, delay, or scheduled-execution step is consulted or written.
- No comparison is made between the supplied artifact hash and any previously approved/committed hash binding.
- No pause flag is read; the upgrade proceeds regardless of paused state.

## Timelock (#812)

**Finding:** `admin::upgrade` is **not timelocked**.

The upgrade path does not interact with any timelock mechanism. There is no queue entry, no delay window, and no two-phase (schedule → execute) flow. An authorized admin can replace the implementation in a single transaction with immediate effect.

**Impact:** A compromised or malicious admin key can upgrade the contract instantly, with no on-chain window for monitoring, review, or emergency response.

**Follow-up:** Implement and enforce the timelock described in #812 on the `admin::upgrade` path (schedule, delay, execute), and add tests asserting that an upgrade cannot take effect before the delay elapses.

## Artifact hash binding (#689)

**Finding:** `admin::upgrade` does **not** verify artifact hash binding.

The upgrade path accepts the artifact reference/hash from the caller and applies it without checking it against an approved binding (e.g. a committed or governance-approved hash). There is no equality check between the supplied hash and a stored expected hash, and no rejection path for a mismatched hash.

**Impact:** The integrity guarantee that the deployed artifact matches an approved build is not enforced at upgrade time. A caller able to invoke the upgrade can point the contract at an arbitrary artifact.

**Follow-up:** Enforce the artifact hash binding described in #689 — reject upgrades whose supplied hash does not match the approved binding — and add tests covering matching and mismatching hashes.

## Pause check

**Finding:** `admin::upgrade` is **not pausable**.

The upgrade path does not read the contract's pause flag. Even when the contract is paused, an authorized admin can still perform an upgrade. Conversely, there is no mechanism to pause upgrades specifically.

**Impact:** An incident responder cannot freeze the upgrade path during an active incident; pausing the contract does not prevent further implementation changes.

**Follow-up:** Gate `admin::upgrade` on the pause flag (reject while paused) and add tests asserting that upgrades are blocked when paused and permitted when unpaused.

## Gaps and follow-ups

Each gap found in this review is tracked as a follow-up:

1. **Timelock not enforced (#812).** `admin::upgrade` executes immediately; no schedule/delay/execute flow. Follow-up: implement timelock enforcement and tests.
2. **Artifact hash binding not enforced (#689).** Supplied hash is not checked against an approved binding. Follow-up: enforce binding check and tests.
3. **Upgrade path not pausable.** Pause flag is not consulted. Follow-up: block upgrades while paused and add tests.

## Test coverage

End-to-end tests for the upgrade path live alongside the admin module tests and assert the behaviour described above:

- **Authorization:** non-admin callers are rejected; the admin caller succeeds.
- **Immediate execution:** an authorized upgrade takes effect in the same transaction (documents the current, non-timelocked behaviour).
- **No hash binding:** an upgrade with an arbitrary/unbound hash is accepted (documents the current gap).
- **Pause independence:** an upgrade succeeds while the contract is paused (documents the current gap).

These tests pin the current behaviour so that the follow-up changes above can be landed with clear, intentional test updates rather than silent behaviour drift.

## Verification

Before opening a PR for changes to this path, run the checklist in `AGENTS.md`:

- build
- `cargo test -p price-oracle --lib`
- `cargo clippy -p price-oracle -- -D warnings`
- `cargo fmt -- --check`
- the security gates that apply

---

_Filed from a codebase audit of `main` @ `6ac3718` (2026-12-17). Review issue: #1043._