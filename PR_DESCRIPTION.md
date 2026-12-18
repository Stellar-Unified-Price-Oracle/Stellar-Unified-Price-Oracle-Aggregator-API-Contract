## Summary

- Correct the `ErrorCode` section comment and align the error-code reference with the current enum.
- Add a regression test that checks all declared error-code discriminants for uniqueness.
- Add maintainer review guidance to `CONTRIBUTING.md` and link it from the pull request template.
- The fixes and existing regression tests for #938 and #940 are already present on the base branch.

## Validation

- `cargo build -p price-oracle --target wasm32v1-none --release` — passed.
- Targeted tests for error-code uniqueness, triangulated feeds, and SEP-40 resolution — passed.
- Rust formatting and generated error-registry checks — passed.
- Clippy is blocked by a pre-existing duplicate lint attribute in `incremental_aggregate.rs`.
- Check the latest GitHub Actions runs on this branch before merge.

Closes #940
Closes #939
Closes #938
Closes #884
