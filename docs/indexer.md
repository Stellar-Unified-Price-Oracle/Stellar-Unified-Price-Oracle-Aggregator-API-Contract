# Reference Indexer & Explorer

A minimal, stdlib-only reference for turning contract events into a queryable
history (#539). Code: [`services/indexer/`](../services/indexer/).

```bash
python3 -m services.indexer.indexer events.jsonl --db oracle-index.db
python3 -m services.indexer.explorer --db oracle-index.db --port 8088
```

Input is the canonical event envelope ([event-streaming](event-streaming/README.md)),
one JSON object per line, optionally carrying `event_index` (position within the
ledger; defaults to arrival order) and `ledger_hash` (enables reorg detection).

## Authenticity (#685)

Every event is verified before the first write: the contract id must be the one
the store indexes (pinned on first ingest, or fixed with `--contract-id`), the
ledger must be positive and at or above the configured floor, the topic must be
one the indexer interprets, and a ledger's close time may not go backwards.
A refused event is recorded in `rejected` with a bounded reason code and never
moves the cursor. Details and the full rejection table:
[security/indexer-authenticity.md](security/indexer-authenticity.md).

```bash
python3 -m services.indexer.indexer events.jsonl --db oracle-index.db --contract-id CDEMO...
```

## What it materializes

| Table | From topic | Used for |
|---|---|---|
| `sources` | `source_added` / `source_removed` | active source set over time |
| `submissions` | `price_submitted` | provenance of each aggregate |
| `aggregates` | `price_aggregated` | price history; `recomputed` holds the indexer's own median |
| `gaps` | — | ledgers known to be missing |

Every aggregate is re-derived as the median of the latest submission from each
source still active at that ledger, using the contract's rounding
(`storage::compute_median`). `Indexer.mismatches()` lists any disagreement, and
`verify_against_chain(lastprice)` compares each asset's latest indexed price with
the contract's `lastprice` query.

## Restart, replay and idempotency

Events are keyed by `(ledger, event_index)`. Re-ingesting anything already
stored is a no-op, so after a crash simply replay from any earlier point — the
safest choice is always "from the last cursor minus a few ledgers".

`--db` is a durable SQLite store. To rebuild it from an archive, pass a local
or HTTPS-hosted JSONL export of the canonical event envelopes as the input.
An archive must include the complete range from the contract's first ledger;
include stable `event_index` values so replay keys remain consistent:

```bash
python3 -m services.indexer.indexer \
  https://archive.example/oracle-events.jsonl \
  --db oracle-index.db \
  --contract-id C...
```

HTTPS input is streamed with a bounded read timeout; it is not downloaded into
memory or written to a temporary file. Archive providers that use another
format (including Parquet) must first export the envelopes described in
[`event-streaming`](event-streaming/README.md).

## Memory ceiling and backpressure (#697)

`services/indexer/backpressure.py` streams a sustained event feed into the
indexer through a bounded buffer, so a slow store slows the reader down instead
of growing memory:

```python
from services.indexer.backpressure import IngestPump

report = IngestPump(idx, max_buffered_events=1_000, max_buffered_bytes=1 << 20,
                    batch_size=100).run("events.jsonl")
```

* **Ceiling.** At most `max_buffered_events` events and `max_buffered_bytes`
  bytes are buffered, with each event costed at its serialized JSON size. An
  event larger than the byte cap is admitted only into an empty buffer, so it
  cannot deadlock the pump.
* **Backpressure.** When the buffer is full the reader blocks until the store
  drains a batch. No event is dropped. `report.producer_waits` counts how often
  the reader was held back, and `report.high_water_events` /
  `high_water_bytes` show the peak occupancy.
* **Resume.** If the store fails, the reader is stopped, buffered events are
  discarded, and the error is re-raised. Running the pump again on the same
  stream resumes from the cursor ledger. That ledger is replayed, because a
  batch boundary may have fallen inside it, and re-ingesting stored events is
  a no-op, so nothing is lost or duplicated.
* **Stable indices.** Events without an `event_index` are numbered within their
  ledger before batching. A ledger split across two batches would otherwise
  reuse indices, and its second half would be skipped as a replay.

## Distributed tracing (#867)

The Node RPC indexer creates spans for event polling and each decoded event.
The event span records the contract, ledger round, and asset when available;
its W3C `traceparent` is included with the emitted row. The Python indexer
continues that trace when the envelope adapter carries `traceparent` through.
Set `OTEL_EXPORTER_OTLP_ENDPOINT` on both processes to export spans:

```bash
docker compose -f compose.observability.yml up -d
pip install '.[telemetry]'
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318/v1/traces \
  python3 -m services.indexer.indexer events.jsonl --db oracle-index.db
```

Jaeger is available at http://localhost:16686. Without the environment
variable, telemetry dependencies are not imported and indexing is unchanged.

`services/indexer/test/test_backpressure.py` replays a sustained stream against
a slowed store. It checks the event and byte ceilings, flat Python memory as the
stream grows six-fold, and a store crash mid-stream followed by a resume that
ends with every event indexed and no gaps.

## Gap handling

Ledgers must arrive contiguously. If a batch jumps past `cursor + 1`:

1. the missing range is recorded in `gaps`;
2. `ingest` raises `GapError` and does **not** store the jumping event (pass
   `--allow-gaps` to keep going and backfill);
3. replaying the missing ledgers closes the gap — splitting it when only part of
   the interval arrives.

Two cursors, because they answer different questions:

* `cursor` — highest ledger ingested; the resume point for a replay.
* `trusted_ledger` — highest ledger with no open gap before it; the point a
  consumer may rely on for a complete history. It never moves past a missing
  interval, including when `--allow-gaps` was used.

While a gap is open, aggregates after it may have incomplete provenance; the
explorer shows open gaps and the trusted ledger on its index page.

## Reorgs

When a ledger arrives with a `ledger_hash` different from the stored one, all
data from that ledger onwards is rolled back (`rollback_to`) and rebuilt from the
new events, and the replacement is recorded in `reorgs` (`GET /api/reorgs`).
Two different hashes for the same ledger *inside one batch* are rejected as
contradictory input rather than treated as a reorg.

## Reflector comparison and weekly deviation report (#1021)

`services/indexer/reflector.py` compares the oracle's indexed prices against
Reflector on testnet and publishes a weekly deviation report. It is an
independent cross-check: the oracle and Reflector are read separately and
neither feed is adjusted.

### Scheduling

The job runs hourly and the report is rolled up weekly:

* **Hourly sample.** `python3 -m services.indexer.reflector sample` reads the
  latest indexed aggregate per asset from the SQLite store, fetches the
  matching Reflector price, and appends one row per asset to
  `reflector_samples`. Sampling is idempotent per `(asset, hour)` — re-running
  within the same hour replaces the row rather than duplicating it.
* **Weekly report.** `python3 -m services.indexer.reflector report` aggregates
  the last seven days of `reflector_samples` into one row per asset in
  `reflector_reports`, keyed by the ISO week (`week`, e.g. `2026-W51`).
  Re-running for a week replaces that week's report, so a late sample is
  picked up on the next run.

Both subcommands accept `--db` (default `oracle-index.db`) and `--now` (an
ISO-8601 timestamp, for deterministic runs and tests). In CI and on the
deployment host they are driven by cron:

```cron
5 * * * *  python3 -m services.indexer.reflector sample --db /var/lib/oracle/oracle-index.db
15 0 * * 1 python3 -m services.indexer.reflector report --db /var/lib/oracle/oracle-index.db
```

### Tables

| Table | Key | Columns |
|---|---|---|
| `reflector_samples` | `(asset, hour)` | `asset`, `hour` (UTC, truncated to the hour), `oracle_price`, `reflector_price`, `deviation_bps`, `stale`, `sampled_at` |
| `reflector_reports` | `(week, asset)` | `week`, `asset`, `samples`, `stale_samples`, `mean_deviation_bps`, `max_abs_deviation_bps`, `within_tolerance`, `generated_at` |

`oracle_price` is the latest indexed aggregate for the asset at or before the
sample hour; `reflector_price` is Reflector's price for the same asset. A
sample where either feed is missing is stored with a `NULL` price and
`stale = 1` so the gap is visible instead of silently dropped.

### Deviation formula

Deviation is expressed in basis points relative to the **oracle** price:

```
deviation_bps = (reflector_price - oracle_price) / oracle_price * 10_000
```

The sign is kept (positive means Reflector is higher). `mean_deviation_bps` is
the arithmetic mean over non-stale samples and `max_abs_deviation_bps` is the
largest absolute deviation. `within_tolerance` is true when the asset has at
least one non-stale sample and `max_abs_deviation_bps` is at or below the
configured tolerance (default 50 bps, `--tolerance-bps`).

### Staleness handling

A feed is stale when its timestamp is older than `--max-age` (default 15
minutes) relative to the sample hour, or when no price is available. Stale
samples are recorded with `stale = 1` and excluded from the mean and maximum
deviation, and counted in `stale_samples`. An asset whose samples are all
stale produces a report row with `samples = 0`, `within_tolerance = false`,
and `NULL` deviation fields — it is never reported as passing.

### Report JSON schema

`GET /api/reflector-report` (and `GET /api/reflector-report?week=2026-W51`)
returns the latest — or the named — weekly report:

```json
{
  "week": "2026-W51",
  "generated_at": "2026-12-21T00:15:00Z",
  "tolerance_bps": 50,
  "assets": [
    {
      "asset": "XLM",
      "samples": 168,
      "stale_samples": 2,
      "mean_deviation_bps": 3.4,
      "max_abs_deviation_bps": 18.0,
      "within_tolerance": true
    }
  ]
}
```

The explorer's index page links to the report, and `/reflector` renders the
same table for humans. The report is therefore visible in the explorer
without any additional tooling.

### Running the comparison manually against testnet

```bash
# 1. Index testnet events into a local store (see above).
python3 -m services.indexer.indexer events.jsonl --db oracle-index.db

# 2. Take one sample now against the testnet Reflector contract.
python3 -m services.indexer.reflector sample \
  --db oracle-index.db \
  --reflector-contract C... \
  --network testnet

# 3. Roll up the current week and print it.
python3 -m services.indexer.reflector report --db oracle-index.db --print

# 4. View it in the explorer.
python3 -m services.indexer.explorer --db oracle-index.db --port 8088
# then open http://localhost:8088/reflector or /api/reflector-report
```

`--reflector-contract` defaults to the testnet Reflector contract id configured
for the deployment; pass it explicitly when comparing against a different
deployment. `--network` selects the Reflector RPC endpoint and defaults to
`testnet`.
=======

## CI

The `indexer` job runs `services/indexer/test` (on-chain aggregate reproduction,
idempotent replay, restart, gap, reorg, explorer) alongside the hermetic harness
job. `make indexer-trust` runs the same suite as a named check, including the
authenticity cases: spoofed contract event, missing ledger interval with an
unchanged cursor, and a batch with conflicting ledger hashes.
