# AGENTS.md: rules for agents (Hermes, Claude Code, Codex) in this repo

- **Never push to `main`.** Work on a branch and open a PR against `main`; merging follows the maintainer's current instruction.
- **DVRef rules are hard requirements.** Follow its AUP (<https://dvref.com/aup/>) and API guide (<https://dvref.com/docs/api-guide/>): documented API only, token or anonymous headers, identifying User-Agent, spaced requests, `Retry-After` honoured, no extra fetches. Every published file keeps the credit line, licence, "modified" note and "not affiliated with DVRef". Never put a token in git, logs, reports or published files.
- **Formats follow the gateways' parsers.** A renderer change needs a test mirroring the parser's reads, and a load test with the real gateway binary ("Loaded N … reflectors") before merge; record the upstream commit read in `src/render.rs`.
- **Clean room.** Gateway sources (GPL) may be read for formats; don't copy their code.
- **Tracking:** GitHub issues; PRs reference them (`Closes #N`). **Docs** in `docs/` change in the same PR as the behaviour they describe; decisions go in `docs/decisions.md`.
- **Gates before every push:** `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, actionlint, shellcheck, and `gitleaks dir .` clean. `UPDATE_GOLDEN=1 cargo test` regenerates `reflectors.schema.json`; review the diff.
- Pin every GitHub Action by commit SHA with the version in a comment, and tool versions in workflows.
