//! End to end over captured `DVRef` responses (`tests/fixtures/dvref`).

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use dvhostfiles::model::Snapshot;
use dvhostfiles::render::{self, Numbered};
use dvhostfiles::site;
use dvhostfiles::snapshot::{Gates, Outcome, build};
use serde_json::Value;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dvref")
}

fn lenient() -> Gates {
    Gates {
        min_entries: Some(1),
        max_drop: 0.25,
        max_rejected: 1.0,
    }
}

fn ok_build(previous: Option<&Snapshot>) -> (Snapshot, Outcome) {
    let mut o = build(&fixtures(), previous, &lenient(), "2026-12-17T12:00:00Z");
    assert!(o.failures.is_empty(), "{:?}\n{}", o.failures, o.report);
    (o.snapshot.take().unwrap(), o)
}

#[test]
fn builds_every_list_and_rejects_bad_records() {
    let (s, o) = ok_build(None);
    let counts: Vec<_> = s.lists.counts();
    assert_eq!(
        counts,
        [
            ("ysf", 6),
            ("p25", 4),
            ("nxdn", 3),
            ("m17", 4),
            ("urf", 13),
            ("dmr_networks", 3)
        ],
        "{}",
        o.report
    );
    // Synthetic YSF records: numeric user_count, no port, duplicate designator.
    for needle in [
        "`99902`",
        "`99904`",
        "duplicate designator",
        "brand_new_field",
    ] {
        assert!(
            o.report.contains(needle),
            "{needle} missing from report:\n{}",
            o.report
        );
    }
    assert_eq!(s.source.license, "CC-BY-4.0");
    assert!(s.source.attribution.contains("DVRef"));
    // Written JSON reads back under deny_unknown_fields.
    let text = serde_json::to_string(&s).unwrap();
    assert_eq!(serde_json::from_str::<Snapshot>(&text).unwrap(), s);
}

#[test]
fn ysf_hosts_satisfy_every_ysfgateway_read() {
    let (s, _) = ok_build(None);
    let render::Rendered {
        text,
        skipped,
        kept,
        ..
    } = render::ysf_hosts_json(&s);
    let doc: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(kept, 4);
    let refl = doc["reflectors"].as_array().unwrap();
    // Null country and the dns-only record are left out; the other four stay.
    assert_eq!(refl.len(), 4, "{skipped:?}");
    let reasons: Vec<_> = skipped.iter().map(|(_, r)| *r).collect();
    assert_eq!(
        reasons,
        [
            "no country",
            "no IPv4/IPv6 address",
            // URF018 and URF991 list YSF, but no YSF record is at their address.
            "URF serves YSF; no YSF ID in DVRef",
            "URF serves YSF; no YSF ID in DVRef",
        ]
    );
    assert_eq!(skipped[2].0, "URF018");
    assert_eq!(skipped[3].0, "URF991");
    for r in refl {
        // Mirrors the typed reads in the pinned YSFReflectors.cpp.
        assert!(
            r["designator"].is_string() && r["name"].is_string() && r["country"].is_string(),
            "{r}"
        );
        assert!(r["use_xx_prefix"].is_boolean(), "{r}");
        assert!(
            r["user_count"].as_str().is_some_and(|c| c.len() == 3),
            "{r}"
        );
        assert!(
            r["port"].as_u64().is_some_and(|p| p > 0 && p <= 65_535),
            "{r}"
        );
        for k in ["description", "ipv4", "ipv6"] {
            assert!(r[k].is_null() || r[k].is_string(), "{k} in {r}");
        }
        assert!(r["ipv4"].is_string() || r["ipv6"].is_string(), "{r}");
    }
    assert!(doc["_attribution"].as_str().unwrap().contains("DVRef"));
}

#[test]
fn gates_catch_thin_or_shrinking_lists() {
    // Real floors: three entries per list is a broken response.
    let o = build(&fixtures(), None, &Gates::default(), "t");
    assert!(o.snapshot.is_none());
    assert!(
        o.failures
            .iter()
            .any(|f| f.starts_with("ysf: 6 entries, below the floor")),
        "{:?}",
        o.failures
    );
    assert!(
        o.failures
            .iter()
            .any(|f| f.contains("rejected (limit 5 %)")),
        "{:?}",
        o.failures
    );

    // A list that halves since the previous snapshot fails.
    let (mut prev, _) = ok_build(None);
    prev.lists.p25.as_mut().unwrap().count = 8;
    let o = build(&fixtures(), Some(&prev), &lenient(), "t");
    assert_eq!(
        o.failures,
        ["p25: dropped 50.0 % since the previous snapshot (limit 25 %)"]
    );
}

#[test]
fn content_hash_ignores_volatile_fields_only() {
    let (a, _) = ok_build(None);
    let mut b = a.clone();
    b.lists.ysf.as_mut().unwrap().entries[0].last_verified_at = Some("2030-01-01T00:00:00Z".into());
    b.lists.ysf.as_mut().unwrap().upstream_generated_at = "later".into();
    assert_eq!(a.lists.content_hash(), b.lists.content_hash());
    b.lists.ysf.as_mut().unwrap().entries[0].port = Some(42_001);
    assert_ne!(a.lists.content_hash(), b.lists.content_hash());
    // Rebuilding unchanged data says so.
    let (_, o) = ok_build(Some(&a));
    assert!(
        o.report.contains("unchanged since the previous snapshot"),
        "{}",
        o.report
    );
}

#[test]
fn committed_schema_is_current() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("reflectors.schema.json");
    let want = dvhostfiles::model::schema_json();
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &want).unwrap();
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "reflectors.schema.json is stale: run `UPDATE_GOLDEN=1 cargo test`"
    );
}

#[test]
fn p25_and_nxdn_hosts_satisfy_the_gateway_reads() {
    let (s, _) = ok_build(None);
    for (kind, name, want) in [
        (Numbered::P25, "P25Hosts.json", 3),
        (Numbered::Nxdn, "NXDNHosts.json", 3),
    ] {
        let r = render::p25_nxdn_hosts_json(&s, kind).unwrap();
        assert_eq!(r.name, name);
        let doc: Value = serde_json::from_str(&r.text).unwrap();
        let refl = doc["reflectors"].as_array().unwrap();
        assert_eq!(refl.len(), want, "{name}: {:?}", r.skipped);
        for e in refl {
            // Mirrors P25Gateway/NXDNGateway Reflectors.cpp: unsigned designator <= 0xFFFF,
            // numeric port, ipv4/ipv6 string or null with at least one present.
            assert!(
                e["designator"].as_u64().is_some_and(|tg| tg <= 0xFFFF),
                "{e}"
            );
            assert!(
                e["port"].as_u64().is_some_and(|p| p > 0 && p <= 65_535),
                "{e}"
            );
            for k in ["ipv4", "ipv6"] {
                assert!(e[k].is_null() || e[k].is_string(), "{k} in {e}");
            }
            assert!(e["ipv4"].is_string() || e["ipv6"].is_string(), "{e}");
        }
    }
    // URF992 lists P25 and NXDN at an address neither list has: reported, not
    // added. URF999 is at the address of P25 14 and NXDN 12: already listed.
    let p25 = render::p25_nxdn_hosts_json(&s, Numbered::P25).unwrap();
    assert_eq!(
        p25.skipped,
        [
            ("70000".to_owned(), "designator is not a 16-bit talkgroup"),
            (
                "URF992".to_owned(),
                "URF serves P25; no P25 talkgroup in DVRef"
            ),
        ]
    );
    let nxdn = render::p25_nxdn_hosts_json(&s, Numbered::Nxdn).unwrap();
    assert_eq!(
        nxdn.skipped,
        [(
            "URF992".to_owned(),
            "URF serves NXDN; no NXDN talkgroup in DVRef"
        )]
    );
}

#[test]
fn m17_hosts_parse_like_m17gateway() {
    let (s, _) = ok_build(None);
    let r = render::m17_hosts_txt(&s).unwrap();
    assert_eq!(r.kept, 7);
    assert_eq!(
        r.skipped,
        [
            ("ABCD".to_owned(), "designator not 1-3 letters/digits"),
            (
                "URF991".to_owned(),
                "address already listed (mrefd or an earlier URF)"
            ),
            (
                "URF995".to_owned(),
                "address already listed (mrefd or an earlier URF)"
            ),
            (
                "URF997".to_owned(),
                "address already listed (mrefd or an earlier URF)"
            ),
            ("URF998".to_owned(), "no IPv4/IPv6 address"),
            ("URF99".to_owned(), "URF designator not 3 letters/digits"),
        ]
    );
    // Mirrors M17Gateway's loop: fgets(100), '#' skips, strtok on whitespace,
    // name cut to 7 characters, atoi port.
    let mut lines = Vec::new();
    for line in r.text.lines() {
        assert!(line.len() < render::M17_MAX_LINE, "line too long: {line}");
        if line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(parts.len(), 3, "{line}");
        assert!(
            (parts[0].starts_with("M17-") || parts[0].starts_with("URF")) && parts[0].len() <= 7,
            "{line}"
        );
        assert!(parts[2].parse::<u16>().is_ok_and(|p| p > 0), "{line}");
        lines.push(line.to_owned());
    }
    // mrefd first, in list order, then the URFs that serve M17 on 17000.
    // URF018 also lists D-Star and YSF; URF993's only module is D-Star (the
    // file has no module column); URF994 doesn't list M17.
    assert_eq!(
        lines,
        [
            "M17-002 57.128.190.202 17000",
            "M17-003 192.227.141.209 17000",
            "M17-005 45.77.223.78 17000",
            "URF018 189.44.229.62 17000",
            "URF992 203.0.113.10 17000",
            "URF993 203.0.113.11 17000",
            "URF996 2001:db8::17 17000",
        ]
    );
    assert!(r.text.contains("# Reflector data provided by DVRef"));
    assert!(r.text.contains("# URF reflectors that serve M17 added"));
}

#[test]
fn urf_on_another_mrefd_port_is_still_added() {
    // mrefd only wins on 17000: an mrefd record on 17002 at a URF's address is
    // another reflector process, so the URF's M17 side (17000) is kept.
    let (mut s, _) = ok_build(None);
    let m17 = s.lists.m17.as_mut().unwrap();
    m17.entries[1].port = Some(17002); // M17-003, the address of URF991
    let r = render::m17_hosts_txt(&s).unwrap();
    assert!(r.text.contains("M17-003 192.227.141.209 17002\n"));
    assert!(r.text.contains("URF991 192.227.141.209 17000\n"));
}

#[test]
fn m17_hosts_without_urf_list_is_unchanged() {
    let (mut s, _) = ok_build(None);
    s.lists.urf = None;
    let r = render::m17_hosts_txt(&s).unwrap();
    assert_eq!(r.kept, 3);
    assert!(!r.text.lines().any(|l| l.starts_with("URF")));
}

#[test]
fn site_has_every_file_and_a_stable_hash() {
    let (s, _) = ok_build(None);
    let opts = site::Options {
        site_url: Some("https://hostfiles.example.org".into()),
        ..site::Options::default()
    };
    let a = site::build(&s, &opts);
    let names: Vec<&str> = a.files.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        names,
        [
            "ATTRIBUTION.txt",
            "GENERATED_AT",
            "M17Hosts.txt",
            "NXDNHosts.json",
            "P25Hosts.json",
            "YSFHosts.json",
            "_headers",
            "index.html",
            "manifest.json",
            "reflectors.json",
            "reflectors.schema.json",
            "robots.txt",
        ]
    );
    let file = |n: &str| {
        a.files
            .iter()
            .find(|(p, _)| p == n)
            .map(|(_, b)| b.clone())
            .unwrap()
    };
    let index = file("index.html");
    assert!(
        index.contains("Reflector data provided by DVRef"),
        "attribution on the page"
    );
    assert!(index.contains("Not affiliated with or endorsed by DVRef"));
    assert!(index.contains("https://hostfiles.example.org/YSFHosts.json"));
    let manifest: Value = serde_json::from_str(&file("manifest.json")).unwrap();
    assert_eq!(manifest["site_hash"], a.site_hash.as_str());
    // Everything except the manifest itself and the site plumbing.
    assert_eq!(manifest["files"].as_array().unwrap().len(), 8);
    assert!(file("_headers").contains("Cache-Control: public, max-age=3600"));

    // A rebuild an hour later with only volatile changes keeps the site hash.
    let mut later = s.clone();
    later.generated_at = "2026-12-17T13:00:00Z".into();
    later.lists.ysf.as_mut().unwrap().entries[0].last_verified_at =
        Some("2030-01-01T00:00:00Z".into());
    assert_eq!(site::build(&later, &opts).site_hash, a.site_hash);
    // A real data change moves it.
    later.lists.p25.as_mut().unwrap().entries[0].port = Some(41_001);
    assert_ne!(site::build(&later, &opts).site_hash, a.site_hash);
}
