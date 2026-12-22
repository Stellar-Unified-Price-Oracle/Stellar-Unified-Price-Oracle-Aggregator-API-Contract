# #981 — Make the Kani proofs build again and run on schedule

## Status

- **Built:** `.github/workflows/kani-weekly.yml` — a weekly (Monday 04:00 UTC)
  plus `workflow_dispatch` job that installs Kani via
  `model-checking/kani-github-action` and runs `./scripts/kani-proofs.sh`
  (`make kani-gate`), mirroring the existing `kani` job in `ci.yml`.
- **Left:** the harnesses in `contracts/price-oracle/src/kani_proofs.rs` have not
  been re-verified against the current `core_pricing` API, so the weekly job is
  not yet known to be green.

## Approach

1. Install Kani locally (`cargo install --locked cargo-kani`) and run
   `make kani-gate` to collect the current compile/verification failures.
2. For each failing harness in `contracts/price-oracle/src/kani_proofs.rs`,
   update the call to match the current `crate::core_pricing` signatures
   (`quickselect_core`, `median_core`, `mean_core`, `trimmed_mean_core`,
   `weighted_median_core`) — keep the documented bounded domain
   (`LO = -4`, `HI = 4`, `MAX_N = 6`) and the P1–P8 property statements intact.
3. Where a proof now needs an unwind bound or a tighter `kani::assume`, add it
   rather than weakening the property; record any domain change in
   `docs/security/formal-verification.md`.
4. Re-run `make kani-gate` until every harness verifies, then confirm the
   weekly workflow is green on a manual `workflow_dispatch` run.

## Files

- `contracts/price-oracle/src/kani_proofs.rs` — harness fixes.
- `contracts/price-oracle/src/lib.rs` — `#[cfg(kani)] mod kani_proofs;` wiring
  (already present; keep it).
- `docs/security/formal-verification.md` — property table / domain notes.
- `.github/workflows/kani-weekly.yml` — schedule (done).

## Done when

`make kani-gate` exits 0 locally and the `Kani weekly` workflow run is green.
