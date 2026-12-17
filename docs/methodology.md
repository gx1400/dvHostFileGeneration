# Methodology

- **Tracking:** GitHub issues; PRs say `Closes #N`. Decisions in
  [decisions.md](decisions.md).
- **Gates** (CI and before every push): `cargo fmt --all --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`, cargo-deny,
  actionlint, shellcheck, gitleaks. `CI OK` is the single required check.
- **Testing:**
  - Unit tests per module; `tests/build.rs` runs end to end over real DVRef
    responses in `tests/fixtures/dvref` (trimmed, plus synthetic bad records).
  - Each renderer has a test that mirrors its gateway's reads.
  - Format changes are load-tested with the real gateway binaries built from
    upstream, run without network access, and the "Loaded N … reflectors" log
    line is recorded in the PR.
- **Docs** change in the same PR as the behaviour they describe.
- **Dependencies:** Dependabot (cargo, GitHub Actions), weekly.
