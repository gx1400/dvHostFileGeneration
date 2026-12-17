# Architecture

```text
DVRef API v2 --(publish.yml every 2 h: scripts/dvref-fetch.sh)--> raw/<list>.json
   raw/*.json --dvref.rs (record by record)--> model::Snapshot --snapshot.rs gates-->
   reflectors.json --render.rs--> YSFHosts.json P25Hosts.json NXDNHosts.json M17Hosts.txt
                 --site.rs--> index.html manifest.json _headers robots.txt ATTRIBUTION.txt
   out/ --(site hash changed)--> hostfiles-data branch (FerroSpot image bundle)
        --(differs from live)--> Cloudflare Pages (hostfiles.nz0p.com)
```

## Modules (`src/`)

| Module | Job |
|---|---|
| `dvref.rs` | Parses one DVRef list response. Each record is converted on its own: a bad record is rejected with a reason, not the list. Unknown fields are reported as drift. Checks the envelope (`status`, licence). |
| `model.rs` | The canonical snapshot (`reflectors.json`, versioned by `FORMAT`; JSON Schema in `reflectors.schema.json`, checked by a test). `content_hash` and `stable()` ignore volatile fields. |
| `snapshot.rs` | Builds a snapshot from `raw/` and applies the gates: per-list minimum counts, ≤ 25 % drop versus the previous snapshot, ≤ 5 % rejected records. Writes the Markdown report. |
| `render.rs` | Gateway files; each renderer cites the parser it follows. |
| `site.rs` | The published set: index page, manifest (sizes, SHA-256, policy, site hash), Pages `_headers`, `robots.txt`. |
| `main.rs` | CLI: `build`, `render`, `schema`. |

## CI

- `ci.yml` (PRs, `main`): fmt, clippy, tests, a site build from the fixtures,
  cargo-deny, actionlint, shellcheck, gitleaks; `CI OK` aggregates them.
- `publish.yml` (every 2 h, manual): fetch, build, gate, publish; see
  [site.md](site.md).

## Consumers

- **The public site**, for any MMDVM installation.
- **FerroSpot**: its image workflow bundles the `hostfiles-data` branch; its
  planned on-hotspot updater can use this crate as a library.
