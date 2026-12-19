# Changelog

## sim-v0.9.3 — public playground edition

- 37 reproducible experiments and 29 templates.
- 25 centralized numerical-audit locks plus 4 sparse locks.
- Lean 4.36.0 project with 11 modules, 100 machine-checked theorem/lemma declarations, and 45 Rust anchors.
- English 57-page and Chinese 56-page monographs prepared for release.
- Reproducibility audit fixes: restored the B-6 negative-c2 guard with a regression test; regenerated stale C-1/C-1W, C-3 and G-1 stored results; synchronized the C-1 `m_gamma` reference.
- C-1W finite-size caveat: canonical C-1 and the B-6 stochastic window remain strictly below `m_gamma < 1e-12`; three large-cavity `c1w_fs_*` scan points (`c1w_fs_050_r900` 2.745359e-12, `c1w_fs_060_r900` 3.362643e-12, `c1w_fs_080_r820` 1.056932e-12) exceed the strict gate and are retained as finite-size FP64 conditioning-floor diagnostics, not G5 passes.
- Backend provenance: canonical long-form tables and C-1/C-1W stage summaries use the Apple Accelerate backend (`--features sim-search/accel-accelerate`); PureRust remains the Zone A zero-dependency reference and basic numerical-lock path, as recorded in `results/README.md`.
- Removed the eight-chapter bilingual comparison mdBook/Pages edition. The public documentation deliverables are now the English/Chinese twelve-chapter mdBook sites plus the English/Chinese good-reading PDFs (57/56 pages); the PDF Typst sources remain.
- Documentation set: current public docs are the English/Chinese twelve-chapter mdBook, English/Chinese good-reading PDFs, bilingual Architecture v1.9.0 and diagrams, and release notes. Historical evidence, old architecture snapshots, and internal planning records are not part of the public documentation set; see `docs/README.md`.

The complete historical changelog is maintained at [docs/sim/CHANGELOG.md](docs/sim/CHANGELOG.md).
- Release identity: annotated tag `sim-v0.9.3`; the verified tree SHA and gate result are recorded in the tag annotation. PDFs and the visual showcase are published outside this repository.
