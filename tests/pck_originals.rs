//! Exact controls restricted to the two REVIEW-041 originals.
#![cfg(feature = "mcp")]
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs};
use stkcraft_geocalc::{Pck, TextPck};

// Check n/d against the candidate and both adjacent numbers without
// using decimal-to-float conversion for the reference. Use a common
// binary scale even across a binade boundary. Cancel shared factors of
// two before integer products. All controls fit in u128 on these inputs.
fn verify_nearest(token: &str, value: f64) {
    let (digits, exp) = token
        .split_once(['e', 'E', 'D', 'd'])
        .unwrap_or((token, "0"));
    let places = digits
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len() as i32);
    let power = exp.parse::<i32>().unwrap() - places;
    let n = digits
        .replace('.', "")
        .parse::<u128>()
        .unwrap()
        .checked_mul(10u128.checked_pow(power.max(0) as u32).unwrap())
        .unwrap();
    let d = 10u128.checked_pow((-power).max(0) as u32).unwrap();
    let b = value.to_bits();
    let exponent = |bits: u64| u32::try_from(bits >> 52).unwrap();
    let first = exponent(b - 1);
    let shift = 1075u32.checked_sub(first).unwrap();
    let cancel = shift.min(d.trailing_zeros());
    let ref_scaled = n
        .checked_mul(1u128.checked_shl(shift - cancel).unwrap())
        .unwrap();
    let distance = |bits: u64| {
        assert!(f64::from_bits(bits).is_normal() && f64::from_bits(bits) > 0.);
        let significand = (1_u128 << 52) + u128::from(bits & ((1 << 52) - 1));
        let scaled = significand
            .checked_mul(1u128.checked_shl(exponent(bits) - first).unwrap())
            .unwrap();
        ref_scaled.abs_diff(scaled.checked_mul(d >> cancel).unwrap())
    };
    for adjacent in [b - 1, b + 1] {
        let (candidate, other) = (distance(b), distance(adjacent));
        assert!(
            candidate < other || (candidate == other && b % 2 == 0),
            "{token} -> {value}"
        );
    }
}

#[test]
fn original_decimal_distance_and_native_discrepancies() {
    let mut pool = Pck::default();
    let mut sources = Vec::new();
    let mut originals = BTreeMap::new();
    for (file, digest) in [
        (
            "gm_de440.tpc",
            "924ddf4fb9ead9fe8a1aa55780bcabde40b09d00065d58226e24b68d8092f140",
        ),
        (
            "pck00011.tpc",
            "3dff7b1dbeceaa01f25467767d3fa25816051c85d162d1edf04acb310ee28bb1",
        ),
    ] {
        let data = fs::read_to_string(format!("target/kernels/{file}")).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(data.as_bytes())), digest);
        pool.furnsh(&data).unwrap();
        sources.push(TextPck::parse_standalone(&data).unwrap());
        // The pinned GM and axis records occupy one line.
        let mut active = false;
        for line in data.lines().map(str::trim) {
            match line {
                r"\begindata" => active = true,
                r"\begintext" => active = false,
                _ if active && line.starts_with("BODY") => {
                    let Some((key, raw)) = line.split_once('=') else {
                        continue;
                    };
                    if key.trim().ends_with("_GM") || key.trim().ends_with("_RADII") {
                        let values = raw
                            .split(['(', ')', ',', ' ', '\t'])
                            .filter(|s| !s.is_empty())
                            .map(str::to_owned)
                            .collect::<Vec<_>>();
                        originals.insert(key.trim().to_owned(), values);
                    }
                }
                _ => {}
            }
        }
    }
    let mut inventory = BTreeMap::new();
    for source in &sources {
        let records = source.constant_records().unwrap();
        assert!(records.windows(2).all(|w| w[0].name < w[1].name));
        for record in records {
            assert_eq!(record.tokens.len(), record.values.len());
            assert!(inventory
                .insert(record.name.to_owned(), record.tokens.to_vec())
                .is_none());
        }
    }
    assert_eq!(inventory, originals);
    assert_eq!(inventory.values().map(Vec::len).sum::<usize>(), 399);
    let mut gaps = BTreeMap::new();
    let mut ids: std::collections::BTreeSet<i32> = (0..=1000).collect();
    for key in originals.keys() {
        let (prefix, _) = key.split_once('_').unwrap();
        ids.insert(prefix.strip_prefix("BODY").unwrap().parse().unwrap());
    }
    assert_eq!(ids.len(), 1064);
    let zero_ids = [
        905, 120120347, 120136199, 120469705, 120612095, 120612687, 153031823, 153092511,
    ];
    for id in ids {
        let gm = sources
            .iter()
            .rev()
            .find_map(|p| p.checked_gm(id).transpose());
        let radii = sources
            .iter()
            .rev()
            .find_map(|p| p.checked_radii(id).transpose());
        if zero_ids.contains(&id) {
            let tokens = &originals[&format!("BODY{id}_GM")];
            assert_eq!(tokens.len(), 1);
            assert!(tokens[0]
                .split(['D', 'd', 'E', 'e'])
                .next()
                .unwrap()
                .bytes()
                .all(|b| matches!(b, b'0' | b'.')));
            assert!(gm.unwrap().is_err());
            assert_eq!(pool.gm(id), Some(0.));
            assert!(radii.is_none() && pool.radii(id).is_none());
            continue;
        }
        for (kind, host, native) in [
            (
                "GM",
                gm.map(|v| vec![v.unwrap()]),
                pool.gm(id).map(|v| vec![v]),
            ),
            (
                "RADII",
                radii.map(|v| Vec::from(v.unwrap())),
                pool.radii(id).map(Vec::from),
            ),
        ] {
            let key = format!("BODY{id}_{kind}");
            let raw = originals.get(&key);
            assert_eq!(raw.map(Vec::len), host.as_ref().map(Vec::len), "{key}");
            assert_eq!(raw.map(Vec::len), native.as_ref().map(Vec::len), "{key}");
            if let (Some(values), Some(h), Some(n)) = (raw, host, native) {
                for ((token, value), other) in values.iter().zip(h).zip(n) {
                    verify_nearest(token, value);
                    let gap = value.to_bits().abs_diff(other.to_bits());
                    *gaps.entry((kind, gap)).or_insert(0) += 1;
                }
            }
        }
    }
    // Observed distribution, never a tolerance.
    assert_eq!(
        gaps,
        BTreeMap::from([
            (("GM", 0), 70),
            (("GM", 1), 29),
            (("GM", 2), 3),
            (("GM", 3), 1),
            (("GM", 4), 2),
            (("GM", 5), 1),
            (("RADII", 0), 285)
        ])
    );
}
