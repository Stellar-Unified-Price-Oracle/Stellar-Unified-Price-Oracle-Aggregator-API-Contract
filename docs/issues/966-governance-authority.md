# #966 — Single multisig/timelock implementation

## Problem
`contracts/price-oracle/src/multisig.rs` and `contracts/price-oracle/src/timelock.rs`
duplicate the N-of-M multisig and ordered timelock that already live in
`contracts/oracle-governance` (`multisig.rs`, `timelock.rs`). Two copies of the
authority layer drift and double the audit surface.

## Approach
1. Add an authority indirection in `price-oracle`:
   - `DataKey::GovernanceContract` (optional `Address`) plus a plain `Admin`
     fallback, so privileged entrypoints accept either.
   - `admin::require_privileged(env, caller)` — if `GovernanceContract` is set,
     require `caller == governance` (the governance contract has already
     enforced multisig + timelock); otherwise require `caller == admin`.
2. Route every privileged entrypoint in `lib.rs` through `require_privileged`
   instead of the local `multisig::*` / `timelock::*` checks.
3. Delete `contracts/price-oracle/src/multisig.rs` and
   `contracts/price-oracle/src/timelock.rs`, their `mod` declarations, the
   `ms_*` / `tl_*` entrypoints, and the `Ms*` / `Tl*` `DataKey` variants.
4. Keep `CfgTimelockDuration` only as a read-only config snapshot field, or drop
   it from `config_history` if unused after removal.
5. Add `set_governance_contract(admin, address)` / `get_governance_contract()`.

## Files
- `contracts/price-oracle/src/admin.rs` — `require_privileged`, governance getter/setter
- `contracts/price-oracle/src/types.rs` — `DataKey::GovernanceContract`, remove `Ms*`/`Tl*`
- `contracts/price-oracle/src/lib.rs` — rewire privileged entrypoints, drop `ms_*`/`tl_*`
- delete `multisig.rs`, `timelock.rs`, `multisig_rotation_tests.rs`, `issue_352_*`
- `docs/abi.md`, `docs/error-codes.md` — regenerate ABI/error surface
- `docs/adr/ADR-006-governance-authority.md` — required (entry points + storage keys change)

## Order
admin helper → DataKey changes → lib.rs rewiring → delete modules → docs/ADR.

## Done when
- `grep -r "mod multisig\|mod timelock" contracts/price-oracle` is empty.
- Only `contracts/oracle-governance` implements multisig and timelock.
- `make test`, `make lint`, `make check` pass.
