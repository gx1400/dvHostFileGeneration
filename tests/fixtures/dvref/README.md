# DVRef fixtures

Real DVRef API v2 list responses (a few entries each, `extended_description`
removed), captured 2026-12-17. YSF has synthetic records `99901`–`99906` (and one duplicate designator),
P25 a talkgroup above 16 bits (`70000`) and M17 a 4-character designator
(`ABCD`), all of which break a gateway's parser or the checks on purpose.
URF has synthetic records `991`–`999` and `99` for the URF handling in
the host files: an mrefd address, no modules, D-Star modules only, no M17,
two URFs at one IPv4 and at one IPv6 (written differently), DNS only, and a
2-character designator; `992` also lists P25/NXDN at an unlisted address and
`999` P25/NXDN at a listed one.

Reflector data provided by DVRef — https://dvref.com/ (CC BY 4.0,
https://creativecommons.org/licenses/by/4.0/). Modified: trimmed, synthetic
records added.
