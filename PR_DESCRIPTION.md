# Fix oracle issues and add maintainer review guidance

## Summary

- Add regression coverage for the SEP-40 resolution default when its storage entry is absent.
- Assert that `ErrorCode` discriminants are unique and correct the documented code ranges.
- Add a maintainer review checklist for generated and bulk changes and link it from the PR template.
- The triangulated-feed implementation and regression coverage for #938 are already present in the base branch.

## Validation

- `cargo build -p price-oracle --target wasm32v1-none --release --locked` — passed.
- Focused resolution, error-code uniqueness, and triangulated-feed tests — passed.
- `cargo fmt --manifest-path contracts/price-oracle/Cargo.toml -- --check` — passed.
- `python3 scripts/devx/gen_error_registry.py --check` — passed.
- Clippy is blocked by a pre-existing duplicate `allow` attribute in `incremental_aggregate.rs`.

Closes #940
Closes #939
Closes #938
Closes #884
