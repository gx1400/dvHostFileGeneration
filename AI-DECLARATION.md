---
version: "0.1.2"
level: auto
processes:
  design: auto
  implementation: auto
  testing: auto
  documentation: auto
  review: copilot
  deployment: auto
---

This format is based on [AI-DECLARATION.md](https://ai-declaration.md/en/0.1.2).

## Notes

- dvHostFileGeneration is AI-agent generated. Its design, code, tests, documentation and CI/publishing workflows
  were written by [Hermes Agent](https://hermes-agent.nousresearch.com) running [Claude](https://claude.ai) by
  Anthropic for the maintainer (@gx1400), split out of [FerroSpot](https://github.com/gx1400/FerroSpot).
- The maintainer merges pull requests, but he is not competent in Rust and doesn't review the code line by line.
  Treat the code as unreviewed by a human expert.
- Guardrails are automated: CI gates (fmt, clippy, tests, cargo-deny, actionlint, shellcheck, gitleaks), the
  data gates in the publish workflow (per-list floors, maximum drop, rejected-record and licence checks), and the
  rules for agents in [`AGENTS.md`](AGENTS.md).
- The reflector data itself comes from [DVRef](https://dvref.com/) under its own licence and is not covered by
  this declaration.
