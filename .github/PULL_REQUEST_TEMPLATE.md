## Summary

<!-- What changed, and why? -->

## Type of change

- [ ] Bug fix
- [ ] Numerical or reproducibility fix
- [ ] New feature
- [ ] Documentation or book update
- [ ] CI, tooling, or release change
- [ ] Refactor or maintenance

## Verification

- [ ] cargo fmt --all -- --check
- [ ] cargo clippy --workspace --all-targets -- -D warnings
- [ ] cargo test --release --workspace
- [ ] cargo test --release --workspace -- --ignored
- [ ] bash scripts/check_zone_a_zero_dep.sh --delta HEAD~1 (or --full)
- [ ] bash scripts/check_lean_anchors.sh (if Lean anchors changed)
- [ ] Linux OpenBLAS differential/lock tests (if accel-openblas changed)
- [ ] macOS Accelerate audit tests (if accel-accelerate changed; optional `.github/workflows/macos-accelerate.yml` when runner capacity is available)

## Zone A and licensing

- [ ] Zone A keeps zero external crates and no unsafe code.
- [ ] I read NOTICE and GOVERNANCE.md, and I agree to the contribution terms.
- [ ] Every commit has a Signed-off-by line (DCO 1.1); I did not add a CLA.
- [ ] I have the right to contribute this material under MIT OR Apache-2.0 for code and CC BY-NC-SA 4.0 for documentation, figures, and numerical result data.

## AI disclosure

- [ ] No AI tools were used.
- [ ] AI tools were used. Tools and scope:

## Scientific claims and generated data

- [ ] Numerical claims point to stored tables, tests, or Lean declarations.
- [ ] I did not overwrite stored canonical results or introduce local filesystem paths.
- [ ] Any changed tables or figures include an explanation of the expected tolerance.
