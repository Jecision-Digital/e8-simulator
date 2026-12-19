# Security Policy

## Supported versions

Security fixes are provided for the current release line, `sim-v0.9.3`, and the `main` branch.

## Reporting a vulnerability

Please **do not** open a public issue for a security vulnerability. Report it privately to `dev@jecision.com` with a subject beginning with `[SECURITY]`.

Include, when possible:

- the affected version, platform, and commit;
- a minimal reproduction or proof-of-concept;
- the expected and observed behavior;
- whether the issue affects Zone A (`sim-core`, `sim-geom`, `sim-fields`, `sim-oracle`), Zone B, the Lean project, or the build/documentation tooling.

We will acknowledge the report, investigate it, and coordinate disclosure with you. This is a research software project without a bug-bounty programme.

## Scope

In scope: memory-safety or correctness issues in the Rust workspace, dependency-boundary violations in Zone A, CI or release integrity issues, and vulnerabilities in repository tooling. Issues in third-party crates or external services should be reported to their maintainers.
