# Security policy

## Reporting a vulnerability

Report vulnerabilities privately via GitHub's "Report a vulnerability"
(Security → Advisories) on this repository rather than in a public issue.

## Design rules

- Secrets (`DVREF_API_TOKEN`, `CLOUDFLARE_API_TOKEN`) live only in GitHub
  Actions secrets and reach only the step that needs them. The DVRef token is
  sent from a 0600 header file, never on a command line.
- The Cloudflare token has a single permission: Account → Cloudflare Pages →
  Edit.
- Published files are static; the index page has a strict CSP and every value
  from upstream data is HTML-escaped.
- Workflow actions are pinned by commit SHA; Dependabot proposes updates.
