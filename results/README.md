# Stored results: backend and provenance

## Canonical long-form results

All canonical long-form example tables and C-1/C-1W stage summaries under `results/` were produced with the **Apple Accelerate** backend, using the commands in `experiments/EXPERIMENTS_INDEX.md` (for example `cargo run --release -p sim-search --features accel-accelerate --example c3_dwave_splitting`). The C-1/C-1W on-disk stage metadata record `solver: apple-accelerate-zheevd-fp64` where applicable.

**PureRust is the Zone A zero-dependency reference and basic numerical-lock path.** It is used by the audit/golden tests and by `cargo run --release` for light suites, but it is not the baseline for the long-form stored tables. Some long-form pure-Rust runs are impractical (for example, C-3/C-3b and B-6), so the historical production and stored tables use Accelerate. On non-macOS hosts, `sim-cli` requires `--allow-slow-reference` for the long C-1/C-1W reference path; the Slow reference is not the canonical stored-table backend.

C-3/C-3b parameter history: before commit `59782ef` (2026-12-09), Table 3 used `n_ph = 4` for `L >= 2.0` and `8` otherwise; the current canonical results use `n_ph = 16` at every L.

## Numerical result updates

- C-1/C-1W stage-2 `m_gamma` values were regenerated after the G5 specification-lambda fix.
- The six example result files whose stored values lagged the Accelerate production were refreshed from the current Accelerate outputs in this audit.
- `results/fs_scan/c1w_fs_060_r900` was completed with its missing stage 2 files.
- Timing columns and wall-clock measurements vary between runs; scientific fields are deterministic for the stated backend.

## Known finite-size caveat

Canonical C-1 and the B-6 stochastic window satisfy `m_gamma < 1e-12`. Three large-cavity C-1W scan points do not and are retained with caveat:

- `c1w_fs_050_r900`: `2.745359e-12`
- `c1w_fs_060_r900`: `3.362643e-12`
- `c1w_fs_080_r820`: `1.056932e-12`

They are finite-size FP64 conditioning-floor diagnostics, not G5 passes.
