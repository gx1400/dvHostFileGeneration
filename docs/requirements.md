# Requirements

Goal: free, correct host files for G4KLX's digital-voice gateways, built from
DVRef and served so that hotspots can use them without accounts.

| ID | Requirement | Status |
|---|---|---|
| FR-1 | Build `YSFHosts.json`, `P25Hosts.json`, `NXDNHosts.json`, `M17Hosts.txt` that the current gateways load completely | Done (load-tested 2026-12-17) |
| FR-2 | Canonical `reflectors.json` with a published schema | Done |
| FR-3 | Publish to `hostfiles.nz0p.com` every 2 h, only on change | Done |
| FR-4 | Gates: no publishing of short, shrinking or mostly-invalid lists | Done |
| FR-5 | `hostfiles-data` branch for FerroSpot's image bundle | Done |
| FR-6 | More sources (XLX, DMR masters, DMR IDs, D-Star) after checking each source's terms | Planned |
| FR-7 | Optional legacy Pi-Star text formats | Planned |
| FR-8 | URF reflectors in the host file of every mode they serve (#7) | M17 done; YSF, P25, NXDN report unlisted URFs (no ID in DVRef); DMR out of scope (D6) |
| NFR-1 | Follow DVRef's AUP and API guide (see `AGENTS.md`) | Ongoing |
| NFR-2 | No accounts or tokens for clients; no tracking | Done |
| NFR-3 | Secrets only in Actions secrets, least privilege | Done |

Out of scope: probing reflector reachability (load on reflector operators),
user accounts, per-client keys.
