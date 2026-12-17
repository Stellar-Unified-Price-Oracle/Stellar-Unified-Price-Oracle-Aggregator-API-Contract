# Fix oracle issues and add maintainer review guidance

## Summary

- Add regression coverage for the SEP-40 resolution default when its storage entry is absent.
- Assert that `ErrorCode` discriminants are unique and correct the documented code ranges.
- Add a maintainer review checklist for generated and bulk changes and link it from the PR template.
- Restore the triangulated-feed function signature so its existing regression tests compile.

## Validation

- Focused resolution, error-code uniqueness, and triangulated-feed tests passed before syncing upstream `main`.
- `python3 scripts/devx/gen_error_registry.py --check` — passed.
- After syncing upstream `main`, the WASM build and tests are blocked by an unrelated compile error in `amm_adapters.rs` (`AmmAdapterConfig` lacks Soroban storage conversions).
- Formatting reports pre-existing style differences in `amm_adapters.rs`; Clippy is blocked by a duplicate `allow` attribute in `incremental_aggregate.rs`.

Closes #940
Closes #939
Closes #938
Closes #884
