# SEP-40 Conformance

This document describes the SEP-40 (Price Oracle) interface implemented by the `price-oracle` contract, as exposed by the contract entry points in `contracts/price-oracle/src/lib.rs`. Each row below is verified against `contracts/price-oracle/src/sep40_conformance_tests.rs`.

## Conformance table

| SEP-40 function | Contract entry point | Signature | Staleness behaviour | What `None` means |
| --- | --- | --- | --- | --- |
| `base` | `base` | `base(env: Env) -> Option<Asset>` | Not applicable — returns the configured base asset, independent of any price data. | No base asset has been configured on the contract. |
| `assets` | `assets` | `assets(env: Env) -> Vec<Asset>` | Not applicable — returns the configured asset list, independent of price data. | Not applicable — returns an empty `Vec` when no assets are configured. |
| `decimals` | `decimals` | `decimals(env: Env) -> u32` | Not applicable — returns the fixed precision used for all prices. | Not applicable — always returns a `u32`. |
| `resolution` | `resolution` | `resolution(env: Env) -> u32` | Not applicable — returns the fixed timestamp resolution (seconds) used for price records. | Not applicable — always returns a `u32`. |
| `price` | `price` | `price(env: Env, asset: Asset) -> Option<PriceData>` | Returns the most recent price record for `asset` regardless of age; callers must compare `PriceData.timestamp` against their own staleness threshold. | The asset is unknown, or no price has ever been recorded for it. |
| `prices` | `prices` | `prices(env: Env, assets: Vec<Asset>) -> Vec<Option<PriceData>>` | Same per-asset staleness behaviour as `price`; the result vector is positionally aligned with the input `assets` vector. | The corresponding entry is `None` when that asset is unknown or has no recorded price. |
| `lastprice` | `lastprice` | `lastprice(env: Env, asset: Asset) -> Option<PriceData>` | Returns the most recent price record for `asset` regardless of age; identical staleness semantics to `price`. | The asset is unknown, or no price has ever been recorded for it. |

## Notes and deviations

- **Staleness is caller-defined.** The contract does not reject or filter stale prices. `price`, `prices`, and `lastprice` always return the latest stored record; integrators are responsible for checking `PriceData.timestamp` against their own freshness requirement.
- **`price` and `lastprice` are equivalent.** Both return the latest `PriceData` for the requested asset and share the same `None` semantics. `lastprice` is provided for SEP-40 compatibility.
- **`prices` preserves input order.** The returned `Vec<Option<PriceData>>` has the same length and ordering as the input `assets` vector, so a `None` at index `i` corresponds to `assets[i]`.
- **`base` and `assets` are configuration, not price data.** They never return `None` due to staleness; `base` returns `None` only when no base asset is configured, and `assets` returns an empty vector when none are configured.
- **`decimals` and `resolution` are constants.** They are fixed at contract configuration time and do not depend on any price record.

## Functions not implemented

The following SEP-40 functions are **not** implemented by this contract and are therefore not part of its conformance surface:

- `x_*` extension functions
- `twap`

Callers relying on these should treat them as unavailable.

## Verification

The behaviour documented above is exercised by `contracts/price-oracle/src/sep40_conformance_tests.rs`. Run:

```sh
cargo test -p price-oracle --lib
```

to confirm the table matches the implementation.