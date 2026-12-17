# dvHostFileGeneration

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
