# Governance

## Project model

e8-simulator is an open computational laboratory maintained by Jecision Digital Co., Ltd. (銡策數位有限公司). The project follows a single-canonical-repository model: the public source of record is this repository. Forks and downstream ports are welcome, but they do not become the official repository.

The principal human maintainer is Yen-Fu Chen (陳彥甫), acting on behalf of Jecision Digital Co., Ltd. The company holds final responsibility for legal, licensing, release, and brand decisions. Additional maintainers may be appointed through sustained, reviewed contributions.

## Decisions and review

- Code, tests, Lean proofs, data, and public documentation enter the repository through pull requests.
- The maintainer reviews for correctness, scope, reproducibility, Zone A boundaries, licensing, and AI disclosure.
- The project uses the Developer Certificate of Origin (DCO) 1.1. Each commit must carry a Signed-off-by line; see CONTRIBUTING.md.
- Changes to main use squash merge and must pass required checks. Force pushes to protected main and protected release tags are not permitted.
- Commit messages follow Conventional Commits where practical (for example feat, fix, docs, test, ci, chore, refactor).
- AI assistance must be disclosed in the pull request. AI tools are not authors or maintainers; see AI_COLLABORATION.md.

## Zone boundaries

Zone A (sim-core, sim-geom, sim-fields, sim-oracle) keeps zero external Rust crates and no unsafe code. Zone B may use the declared workspace dependencies. Platform acceleration is injected through Zone B traits: Apple Accelerate on macOS and OpenBLAS on Linux are optional; PureRust remains the zero-dependency reference path.

## Release and archival process

- Release tags use the sim-vX.Y.Z form and are annotated.
- A release candidate is validated on macOS and Linux with the six gates, Lean anchors, numerical-audit locks, differential tests, canonical example runs, and book checks as applicable.
- Release PDFs are generated from the release source inputs and attached to the GitHub Release; they are not tracked as source files.
- The Zenodo archive and DOI are associated with a published release. Public tags are not moved after publication.
- The release notes and README identify the exact commit, verified tree, and validation scope.

## Support and security

Support is best-effort and provided without a service-level agreement. Report security-sensitive issues privately as described in SECURITY.md. Do not open public issues that contain credentials or sensitive data.

All participation is subject to CODE_OF_CONDUCT.md and the contribution terms in CONTRIBUTING.md.

## Roadmap and future work

Correctness and reproducibility take priority over feature count. Post-public work may include operator-level batching, additional Linux acceleration, and GPU/NPU backend research through the existing operator traits. Proposals should state their verification and maintenance plan before implementation.
