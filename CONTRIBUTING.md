# Contributing to e8-simulator

Thank you for considering a contribution. This repository is a verified computational laboratory: the standard is not only that new code runs, but that its claims can be reproduced and checked.

## Ground rules

1. **Zone A stays zero-dependency.** sim-core, sim-geom, sim-fields, and sim-oracle must not gain external crates or unsafe code. Zone B may use the declared workspace dependencies; rayon is the only general-purpose external crate. Optional platform acceleration is implemented in Zone B behind the operator traits: Apple Accelerate on macOS and OpenBLAS on Linux. PureRust remains the zero-dependency reference path.
2. **No unsupported scientific claims.** Every numerical claim must trace to results/*/tables.txt, and every Lean anchor must point to real Lean declarations. A clean negative result is welcome; a fabricated positive result is not.
3. **Keep the layers separate.** Q1 single-particle probability, Q2 semiclassical fields, Q3 many-body vacuum effects, and Q4 quantum geometry must not be mixed. Semiclassical and symmetry-reduced results must say so explicitly.

## Before opening a pull request

Run the relevant checks from the repository root:

~~~bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --release --workspace
cargo test --release --workspace -- --ignored
bash scripts/check_zone_a_zero_dep.sh --delta HEAD~1
bash scripts/check_lean_anchors.sh
~~~

For changes that touch Lean anchors, also run bash scripts/check_zone_a_zero_dep.sh --full and report the six gates.

For changes that touch the optional Linux OpenBLAS path, also run:

~~~bash
sudo apt-get install -y libopenblas-dev
cargo test --release -p sim-search --features accel-openblas --test numerical_audit_locks
cargo test --release -p sim-search --features accel-openblas --test openblas_differential
cargo test --release -p sim-cli --features sim-search/accel-openblas --test tools
~~~

For macOS Accelerate changes, run the corresponding differential_audit and numerical-audit suites with the accel-accelerate feature.

## Book and documentation changes

- English and Chinese mdBook sources live in docs/book/ and docs/book/en/. After changing them, run bash scripts/build_book.sh --strict or bash scripts/build_book.sh --strict --en.
- The public repository does not contain the eight-chapter Typst monograph source. Release PDFs are built from separate release source inputs and are attached to GitHub Releases; do not commit PDF build outputs or previews.
- When changing numbers, terminology, or claims, update both language editions and run the number/parity checks.
- Do not introduce internal working nicknames, local filesystem paths, or private contact details into public documentation or commit messages.

## Licensing terms for contributions

There is no CLA. Contributions are accepted on an inbound = outbound basis:

- Code contributions are licensed under MIT OR Apache-2.0.
- Documentation, book, figure, and numerical-result-data contributions are licensed under CC BY-NC-SA 4.0.
- By submitting a pull request, you represent that you have the right to contribute the material under these terms and that you agree to the Developer Certificate of Origin 1.1 (https://developercertificate.org/).

Every commit must include a sign-off line. Use git commit -s, which adds:

~~~text
Signed-off-by: Your Name <you@example.com>
~~~

The sign-off is a certification; it is not a copyright assignment. Copyright in accepted contributions is held as described in NOTICE and AI_COLLABORATION.md.

## AI-assisted contributions

Disclose in the pull request whether AI tools were used and for what purpose. AI tools are not legal authors, copyright holders, or maintainers. You remain responsible for every line you submit, including any AI-assisted part, and for its correctness, licensing, and scientific claims. Do not use AI tools to fabricate results, citations, proofs, or test evidence.

## Reporting issues

- Use GitHub Issues for reproducible bugs, numerical discrepancies, physics-audit findings, documentation errors, and feature requests. Use the issue templates where available.
- For security-sensitive reports, follow SECURITY.md instead of opening a public issue.
- All participation is governed by CODE_OF_CONDUCT.md.

See also GOVERNANCE.md, AI_COLLABORATION.md, and NOTICE.

Contact: dev@jecision.com.
