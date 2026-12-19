# Contributing to e8-simulator

Thank you for considering a contribution. This repository is a verified computational laboratory: the standard is not only that new code runs, but that its claims can be reproduced and checked.

## Ground rules

1. **Zone A stays zero-dependency.** `sim-core`, `sim-geom`, `sim-fields`, and `sim-oracle` must not gain external crates or `unsafe` code. Zone B may use `rayon`; the optional Accelerate backend is the only permitted platform acceleration path.
2. **No unsupported scientific claims.** Every numerical claim must trace to `results/*/tables.txt`, and every Lean anchor must point to real Lean declarations. A clean negative result is welcome; a fabricated positive result is not.
3. **Keep the layers separate.** Q1 single-particle probability, Q2 semiclassical fields, Q3 many-body vacuum effects, and Q4 quantum geometry must not be mixed. Semiclassical and symmetry-reduced results must say so explicitly.

## Before opening a pull request

Run the relevant checks from the repository root:

```bash
cargo fmt --all -- --check
cargo test --release --workspace
bash scripts/check_zone_a_zero_dep.sh --delta HEAD~1
bash scripts/check_lean_anchors.sh
```

For changes that touch Lean anchors, also run `bash scripts/check_zone_a_zero_dep.sh --full` and report the six gates.

## Book and documentation changes

- English/Chinese mdBook sources live in `docs/book/` and `docs/book/en/`. After changing them, run `bash scripts/build_book.sh --strict` or `bash scripts/build_book.sh --strict --en`.
- The eight-chapter monograph sources live in `docs/monograph/`. Its English Typst build is `bash scripts/monograph/build_en.sh`; the Chinese PDF build is `bash scripts/monograph/build_zh_pdf.sh`.
- PDF build outputs, previews, and mdBook build directories are generated artifacts and are intentionally excluded from Git. Attach release PDFs to GitHub Releases instead of committing them.

## Reporting issues

- Use GitHub Issues for reproducible bugs, numerical discrepancies, documentation errors, and feature requests.
- For security-sensitive reports, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.
- All participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Licensing

By contributing, you agree that code contributions are licensed under `MIT OR Apache-2.0`, and documentation/book/figure contributions under `CC BY-NC-SA 4.0`. See [LICENSE-DOCS](LICENSE-DOCS), [LICENSE-MIT](LICENSE-MIT), and [LICENSE-APACHE](LICENSE-APACHE).

Contact: `dev@jecision.com`.
