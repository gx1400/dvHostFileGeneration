# dvHostFileGeneration

[![AI-DECLARATION: auto](https://img.shields.io/badge/䷼%20AI--DECLARATION-auto-ede9fe?labelColor=ede9fe)](AI-DECLARATION.md)

> [!WARNING]
> **This project is AI-agent generated. It is "vibe coded" and you should treat it as AI slop.**
>
> The code and the publishing pipeline were written by AI agents. The person behind it is a ham playing with
> these tools; he is **not** competent in Rust and doesn't review the code line by line. It's a **personal tool**,
> **not** a dependable, reliable, secure, scalable or supported service for the public.
>
> The files and <https://hostfiles.nz0p.com> are free to use (code GPL-3.0, data per DVRef's licence), but only
> if you accept that: no warranty, no support, no uptime promise, and the site or its formats may change or
> disappear without notice. Keep your own last good copy, and don't build anything you can't afford to break on it.

---

> **Built with AI agents**
>
> The design, code, tests and documentation of dvHostFileGeneration were produced by
> [Hermes Agent](https://hermes-agent.nousresearch.com) running [Claude](https://claude.ai) by Anthropic.
> This is disclosed prominently because we believe AI development transparency matters.
>
> The level of AI involvement is declared in [`AI-DECLARATION.md`](AI-DECLARATION.md) using the
> [AI-DECLARATION.md](https://ai-declaration.md) standard (level: `auto`).
>
> If you're contributing with an agent, start with [`AGENTS.md`](AGENTS.md).

---

Host files for G4KLX's digital-voice gateways, built from the
[DVRef](https://dvref.com/) reflector registry and published free at
**<https://hostfiles.nz0p.com>**.

| File | Gateway |
|---|---|
| `YSFHosts.json` | YSFGateway, DGIdGateway |
| `P25Hosts.json` | P25Gateway |
| `NXDNHosts.json` | NXDNGateway |
| `M17Hosts.txt` | M17Gateway |
| `reflectors.json` | Canonical snapshot of every list, for tools and dashboards |

Why: DVRef publishes reflector data but no gateway files, and RefCheck's public
host-file feed, which G4KLX's update scripts use, shuts down on 2027-01-01.

Every file holds only records that pass every read in its gateway's parser
(one bad record makes the G4KLX JSON parsers reject the whole file), and each
was load-tested with the real gateway. There is no D-Star file while DVRef's
REF/DCS/XRF listings are paused.

## Using the files

```sh
curl -fsSL -A "MyHotspot/1.0 (N0CALL)" -z YSFHosts.json -o YSFHosts.json \
  https://hostfiles.nz0p.com/YSFHosts.json
```

Fetch each file at most once per hour (every 6 hours or daily is plenty), send
conditional requests and a User-Agent that names your software. No account,
no token, no uptime guarantee: keep your last good copy. Details on the
[site](https://hostfiles.nz0p.com) and in [docs/site.md](docs/site.md).

## How it works

`.github/workflows/publish.yml` runs every two hours: it fetches six DVRef
lists with the project's API token (`scripts/dvref-fetch.sh`), converts them
record by record into `reflectors.json`, checks the result (no list too short
or shrinking by more than 25 %, at most 5 % bad records, licence still CC BY
4.0) and renders the gateway files. Only when a published byte changes does
it update the `hostfiles-data` branch and deploy to Cloudflare Pages.

Run it yourself:

```sh
cargo build --release
DVREF_CALLSIGN=N0CALL DVREF_CONTACT=https://www.qrz.com/db/N0CALL \
  scripts/dvref-fetch.sh raw        # anonymous tier: once per list per 6 h
target/release/dvhostfiles build --raw raw --out out
```

## Documentation

| | |
|---|---|
| [Requirements](docs/requirements.md) | What the tool and site must do |
| [Architecture](docs/architecture.md) | Modules, data flow, outputs, CI |
| [Decisions](docs/decisions.md) | Design decisions and their reasons |
| [Methodology](docs/methodology.md) | Tracking, gates, testing |
| [Public site](docs/site.md) | Setup, publish logic, rules, rate limiting, monitoring |

Work is tracked in [GitHub issues](https://github.com/gx1400/dvHostFileGeneration/issues).

## Credit and licence

Reflector data provided by DVRef — <https://dvref.com/>, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), reformatted by this
project. Not affiliated with or endorsed by DVRef; send listing corrections to
DVRef. Use of DVRef's API follows its [acceptable use policy](https://dvref.com/aup/).

Code: GPL-3.0-or-later (`LICENSE`). Split off from
[FerroSpot](https://github.com/gx1400/FerroSpot), whose images bundle these
files.
