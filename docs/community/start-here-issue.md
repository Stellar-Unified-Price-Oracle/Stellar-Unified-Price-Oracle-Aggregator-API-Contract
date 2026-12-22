# Start here: P0 build fixes & contributor onboarding (#1025)

> Ready-to-pin issue content for maintainers. Create this as a GitHub issue and
> pin it to the top of the repository's Issues tab so new contributors always
> start with a green build.

---

## Welcome — Start here!

If you are picking up your first issue in **Stellar Unified Price Oracle
Aggregator**, please start by verifying the P0 build and reading
[`AGENTS.md`](../../AGENTS.md).

### 1. Recommended order for P0 build & baseline fixes

1. **Toolchain & WASM build** — verify `rust-toolchain.toml` and `wasm32v1-none`:
   ```bash
   cargo build -p price-oracle --target wasm32v1-none --release
   ```
2. **Unit & property test suite**:
   ```bash
   cargo test -p price-oracle --lib
   ```
3. **Lint & formatting**:
   ```bash
   cargo clippy -p price-oracle -- -D warnings
   cargo fmt --manifest-path contracts/price-oracle/Cargo.toml -- --check
   ```
4. **Security gates**:
   ```bash
   make attack-gate
   make fuzz-gate
   make kani-gate
   ```

### 2. Finding an issue to work on

Use the label taxonomy (see [`docs/community/label-taxonomy.md`](./label-taxonomy.md)):

- `priority/p0` — build breakage or critical blockers (**fix these first**)
- `priority/p1` — correctness & security bugs
- `good first issue` — scoped onboarding tasks
- `area/*` — filter by `core`, `governance`, `relay`, `economics`, `infra`, `sdk`, `docs`, or `ci`

### 3. Opening a pull request

- Branch from upstream `main`
- Reference the issue(s) you resolve (`Closes #<number>`)
- Run the verification checklist in `AGENTS.md` before requesting review
