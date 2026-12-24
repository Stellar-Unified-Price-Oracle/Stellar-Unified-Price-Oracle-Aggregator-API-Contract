# Oracle contract build & operational tooling
#
# Targets:
#   all     - build and test
#   build   - compile the contract to WASM
#   test    - run all tests
#   test-fast     - nextest fast tier, pre-push / push (#825)
#   test-security - nextest security tier, PRs (#825)
#   test-slow     - nextest slow tier, nightly (#825)
#   lint    - run clippy
#   fmt     - format code
#   check   - check formatting without modifying files
#   clean   - remove build artifacts
#   gas-gate  - adversarial gas-budget regression gates (#419)
#   attack-gate - #511 attack-regression corpus within its time budget
#   fuzz-gate   - #514 fuzz corpus size check + replay
#   kani-gate   - #512 bounded proofs (needs the Kani verifier)
#   load-test - adversarial load test v2 (#413)
#   source-count-bench - worst-case configured source-count benchmark (#693)
#   endpoint-budgets   - per-endpoint compute and storage budget gate (#692)
#   retention-bench    - worst-case history retention benchmark (#694)
#   burst-capacity     - ledger burst submission capacity test (#695)
#   mutation-gate       - mutation gate self-test, no cargo-mutants needed (#520)
#   mutation-per-module - per-module mutation scores and thresholds (#520)
#   hermetic           - hermetic integration harness, verifies determinism (#519)
#   rpc-gate           - RPC response trust boundary fixture corpus (#684)
#   indexer-trust      - indexer authenticity + gap-safe cursor suite (#685)
#   tx-review-gate     - privileged transaction tamper corpus (#686)
#   redaction-gate     - incident evidence redaction, fail-closed (#687)
#   trust-boundary     - all four off-chain trust boundaries above
#   sast               - SAST + advisory + unsafe-baseline gate (#500)
#   secret-scan        - secret scan of the tree, with a history report (#502)
#   check-pins         - every dependency pinned exactly, lockfile in sync (#501)
#   reproducible-build - two clean builds must produce identical WASM (#501)
#   dr-drill           - disaster recovery restoration evidence drill (#620)
#   size-report        - per-module WASM size breakdown via twiggy (#996)

# Determinism & Interleaving Suite (#516)
#
# SEP-40 conformance (#515), event-schema golden snapshots (#518) and the
# N-2..N upgrade matrix (#517) also have their own targets. All of them are
# plain `cargo test` filters over the contract's test binary.
.PHONY: all build test test-workspace lint fmt check clean watch gas-gate load-test \
        mutation-gate mutation-per-module hermetic sast secret-scan \
        check-pins reproducible-build security rpc-gate indexer-trust \
        tx-review-gate redaction-gate trust-boundary source-count-bench \
        endpoint-budgets retention-bench burst-capacity malware-scan \
        attack-gate fuzz-gate kani-gate size-gate abi-snapshot pr-ready

all: build test

# Passes exactly when CI's required checks pass: fmt, clippy, tests,
# orphan-module check, and the WASM size gate (#1063). Run before opening a PR.
# See CONTRIBUTING.md for a full description of what each step checks.
pr-ready:
	@echo "==> [1/5] Formatting check"
	cargo fmt --manifest-path contracts/price-oracle/Cargo.toml -- --check
	@echo "==> [2/5] Clippy"
	cargo clippy -p price-oracle -- -D warnings
	@echo "==> [3/5] Tests"
	cargo test -p price-oracle --lib
	@echo "==> [4/5] Orphan modules"
	python3 scripts/devx/check_orphan_modules.py --check
	@echo "==> [5/5] WASM size gate"
	$(MAKE) size-gate
	@echo ""
	@echo "All pr-ready checks passed. Your branch is mergeable."

# Compile the contract to wasm32v1-none release
build:
	cargo build -p price-oracle --target wasm32v1-none --release --locked

# Format source code
fmt:
	cargo fmt --all

# Check formatting without modifying files
check:
	cargo fmt --all -- --check

# Watch for changes and re-run cargo check + tests
# Requires: cargo install cargo-watch
watch:
	cargo watch -x "check --locked -p price-oracle" -x "test --locked -p price-oracle --lib" -x "clippy --locked -p price-oracle -- -D warnings"

# SEP-40 conformance suite (#515): every normative requirement of the published
# spec, with the deviations and ambiguities recorded in docs/sep40-conformance.md.
sep40-conformance:
	cargo test --locked -p price-oracle --lib sep40_conformance -- --nocapture

# Determinism and interleaving suite (#516): permutations of the bounded
# operation set, mid-ledger reads, re-entrant callbacks.
# See docs/interleaving-determinism.md.
interleaving:
	cargo test --locked -p price-oracle --lib interleaving -- --nocapture

# N-2..N upgrade/downgrade round-trip matrix (#517).
# See docs/version-matrix.md.
version-matrix:
	cargo test --locked -p price-oracle --lib version_matrix -- --nocapture

# Golden event-schema snapshots (#518). Check only: fails on any unversioned
# change to an event's topics, payload, field order or field types.
event-snapshots:
	cargo test --locked -p price-oracle --lib event_schema -- --nocapture

# Golden SEP-40 contract interface snapshot (#975). Check only: fails on any
# drift between the built WASM's interface and the committed snapshot.
abi-snapshot:
	./scripts/generate-abi.sh --check

# Deliberate regeneration of the golden event-schema snapshots. CI never runs
# this: a snapshot is only ever regenerated as a reviewed step, and the diff is
# part of the pull request.
event-snapshots-regen:
	UPDATE_EVENT_SCHEMA_SNAPSHOT=1 cargo test --locked -p price-oracle --lib event_schema -- --nocapture
	@echo "Review the regenerated contracts/price-oracle/testdata/event_schema.golden before committing."

# All four verification suites in one go.
conformance: sep40-conformance interleaving version-matrix event-snapshots

# Ops documentation gates: every paging alert has a runbook entry (#527),
# every postmortem is structured, indexed and owned (#528), and the capacity
# and backup docs match their code (#529, #530).
ops-check:
	python3 -m services.runbook.check_runbook
	python3 -m services.incident_review.check_postmortems
	python3 -m pytest services/runbook services/incident_review services/backup services/capacity -q

test:
	cargo test --locked -p price-oracle --lib

# Test all default workspace members (the fuzzing crate is intentionally excluded).
test-workspace:
	cargo test --locked --all-targets

# #825 — tiered nextest runs. `fast` is the pre-push / push tier, `security`
# runs on PRs, `slow` runs nightly. See docs/nextest-tiers.md.
test-fast:
	cargo nextest run -p price-oracle --lib --profile fast

test-security:
	cargo nextest run -p price-oracle --lib --profile security

test-slow:
	cargo nextest run -p price-oracle --lib --profile slow

# Adversarial gas-budget regression gates (docs/gas-budget.md)
gas-gate:
	cargo test --locked -p price-oracle --lib gas_budget_tests -- --nocapture

# Adversarial load test v2 (docs/gas-usage.md)
load-test:
	cargo test --locked -p price-oracle --lib load_v2 -- --nocapture --test-threads=1

# Worst-case configured source-count benchmark (docs/source-count-benchmark.md)
source-count-bench:
	cargo test --locked -p price-oracle --lib source_count_bench -- --nocapture --test-threads=1

# Per-endpoint compute and storage budget gate (docs/endpoint-budgets.md)
endpoint-budgets:
	cargo test --locked -p price-oracle --lib endpoint_budget -- --nocapture

# Worst-case history retention benchmark (docs/history-retention-benchmark.md)
retention-bench:
	cargo test --locked -p price-oracle --lib retention_bench -- --nocapture --test-threads=1

# Ledger burst submission capacity test (docs/ledger-burst-capacity.md)
burst-capacity:
	cargo test --locked -p price-oracle --lib burst_capacity -- --nocapture --test-threads=1

# Verify the mutation gate's own logic (scoring, thresholds, waivers).
# Needs only bash + jq, so it runs in seconds and needs no cargo-mutants.
mutation-gate:
	./scripts/mutation-gate.sh self-test

# Per-module mutation scores and thresholds (requires cargo-mutants; slow).
mutation-per-module:
	./scripts/mutation-gate.sh per-module

# Hermetic integration harness (#519). Runs the cross-contract suite twice and
# fails if the runs disagree. No network or testnet required.
hermetic:
	./scripts/hermetic-integration.sh

# Static analysis gate: source-level SAST, the unsafe/finding baseline, and
# dependency advisories (cargo-audit). Writes a report for the run artifacts.
sast:
	python3 -m services.static_analysis.gate --report security-artifacts/static-analysis.md

# Secret scanning: working tree + full history, redacted report.
secret-scan:
	python3 -m services.secret_scan.scanner . --history --report secret-artifacts/secret-scan.md

# Dependency pinning: exact requirements, committed + hashed lockfile, no drift.
check-pins:
	python3 -m services.pinned_deps.pin_check .

# Supply-chain malware scan (PolinRider-style injected payloads). Reads only.
malware-scan:
	./scripts/supply-chain-scan.sh

# Security gates named in AGENTS.md, each with its own time budget.
# #511 attack-regression corpus (ATTACK_BUDGET_SECONDS, default 300).
attack-gate:
	./scripts/attack-regression-gate.sh

# #514 fuzz corpus size check + replay.
fuzz-gate:
	./scripts/fuzz-corpus-gate.sh

# #836/#990 WASM size gate: the release artifact must stay under the cap
# declared for the target network in config/network.toml. SIZE_BUDGET_BYTES
# overrides the configured limit when set.
size-gate: build
	@set -eu; \
	wasm=target/wasm32v1-none/release/price_oracle.wasm; \
	network=$${NETWORK:-mainnet}; \
	budget=$${SIZE_BUDGET_BYTES:-$$(python3 -c 'import sys, tomllib; cfg = tomllib.load(open("config/network.toml", "rb")); net = cfg.get(sys.argv[1]); sys.exit("unknown network: " + sys.argv[1]) if net is None else print(net["wasm_size_limit_bytes"])' "$$network")}; \
	size=$$(wc -c < "$$wasm"); \
	echo "wasm size: $$size bytes (budget $$budget, network $$network)"; \
	if [ "$$size" -gt "$$budget" ]; then \
		echo "::error::$$wasm is $$size bytes, over the $$budget byte budget for $$network"; \
		exit 1; \
	fi

# #996 per-module WASM size breakdown via twiggy. Writes a text report to
# size-artifacts/twiggy.txt (override with SIZE_REPORT). Requires twiggy:
#   cargo install twiggy --locked
size-report: build
	@set -eu; \
	wasm=target/wasm32v1-none/release/price_oracle.wasm; \
	report=$${SIZE_REPORT:-size-artifacts/twiggy.txt}; \
	mkdir -p "$$(dirname "$$report")"; \
	if ! command -v twiggy >/dev/null 2>&1; then \
		echo "::error::twiggy not found; install with: cargo install twiggy --locked"; \
		exit 1; \
	fi; \
	{ echo "== twiggy top (shallow) =="; twiggy top -n 50 "$$wasm"; \
	  echo; echo "== twiggy top (modules) =="; twiggy top -n 50 -f modules "$$wasm"; \
	} > "$$report"; \
	echo "size report written to $$report"

# #512 bounded proofs; needs the Kani verifier (KANI_BUDGET_SECONDS, default 1800).
kani-gate:
	./scripts/kani-proofs.sh

# Byte-reproducibility: two clean builds, compared digests.
reproducible-build:
	./scripts/reproducible-build.sh

# Everything the three hardening issues gate on, plus their test suites.
security: malware-scan sast secret-scan check-pins
	python3 -m pytest services/static_analysis services/secret_scan services/pinned_deps -q

# #684: replay the RPC response fixture corpus. Fails if a documented
# rejection class stops being rejected, or a valid response stops being accepted.
rpc-gate:
	python3 -m services.rpc_guard.gate --report security-artifacts/rpc-boundary.md

# #685: spoofed events, ledger continuity and cursor safety.
indexer-trust:
	python3 -m pytest services/indexer -q

# #686: privileged transaction review; every tampered payload must be refused.
tx-review-gate:
	python3 -m services.tx_review.gate replay --report security-artifacts/tx-review.md

# #687: incident evidence redaction, including the fail-closed paths.
redaction-gate:
	python3 -m services.evidence_redaction.gate --report security-artifacts/redaction.md

# All four off-chain trust boundaries, plus their unit tests.
trust-boundary: rpc-gate indexer-trust tx-review-gate redaction-gate
	python3 -m pytest services/rpc_guard services/indexer services/tx_review \
		services/evidence_redaction -q

# #1058: the error-code registry is generated from errors.rs. Fails if
# docs/error-codes.md, docs/errors/REGISTRY.md, docs/errors/registry.json or
# docs/errors/errors.lock.json are stale, or if codes collide or were renumbered.
# Regenerate with: python3 scripts/devx/gen_error_registry.py
error-registry-check:
	python3 scripts/devx/gen_error_registry.py --check

# #620: disaster recovery restoration evidence drill. Restores a
# production-shaped off-chain state backup into an isolated environment and
# records completeness checks (checksums, schema version, reconciled ledger
# height) before declaring the restore successful.
dr-drill:
	python3 -m services.dr_drill.gate --report dr-artifacts/restore-drill.md

# #1056: every script referenced by docs, this Makefile or a workflow must
# exist on disk. Fails the build on a dangling reference.
check-scripts:
	./scripts/check-script-references.sh

# Run clippy linter
lint:
	cargo clippy --locked -p price-oracle -- -D warnings

SHELL := /bin/bash

# Network + contract ids are supplied by the operator, never committed.
NETWORK ?= mainnet
RPC_URL ?= https://soroban-rpc.mainnet.stellar.gateway.fm
CONTRACTS ?=

WASM_DIR := target/wasm32v1-none/release
BUILD_FLAGS := -p price-oracle --locked --release --target wasm32v1-none

.PHONY: build fmt check watch sep40-conformance interleaving version-matrix \
        event-snapshots event-snapshots-regen conformance ops-check \
        verify-toolchain verify-lockfile verify-build verify-onchain verify \
        check-scripts

# Production contract verification checklist (#612).
# Step 1: record the exact toolchain used for the release build.
verify-toolchain:
	@echo "== toolchain =="
	@rustc --version
	@cargo --version
	@soroban version 2>/dev/null || stellar version 2>/dev/null || echo "soroban/stellar cli not found"
	@echo "Compare the above against the versions recorded in the release notes."

# Step 2: the lockfile must be committed and unchanged for reproducibility.
verify-lockfile:
	@echo "== lockfile =="
	@test -f Cargo.lock || (echo "Cargo.lock missing" && exit 1)
	@git diff --exit-code -- Cargo.lock || (echo "Cargo.lock has uncommitted changes" && exit 1)
	@sha256sum Cargo.lock

# Step 3: deterministic build and hash of every produced WASM artifact.
verify-build: verify-lockfile
	cargo build $(BUILD_FLAGS)
	@echo "== wasm sha256 =="
	@for f in $(WASM_DIR)/*.wasm; do sha256sum "$$f"; done

# Step 4: fetch the deployed WASM hash for each contract id from the network.
# CONTRACTS is a space-separated list of contract ids supplied by the operator.
verify-onchain:
	@test -n "$(CONTRACTS)" || (echo "set CONTRACTS=\"<id> [<id>...]\"" && exit 1)
	@echo "== on-chain wasm hash (network=$(NETWORK)) =="
	@for id in $(CONTRACTS); do \
		echo "contract $$id"; \
		stellar contract fetch --id "$$id" --network "$(NETWORK)" --rpc-url "$(RPC_URL)" --out /tmp/$$id.wasm; \
		sha256sum /tmp/$$id.wasm; \
	done

# Convenience: run the reproducible portion of the checklist.
verify: verify-toolchain verify-build

# #1056: referenced-script existence check, run before any release step.
verify: check-scripts

clean:
	cargo clean
