//! Regressions for standalone planetary constants and the legacy pool.
use stkcraft_geocalc::{GeoError, Pck, TextPck};

#[test]
fn from_text_requires_active_assignments() {
    for text in [
        "",
        "KPL/PCK\nBODY399_RADII = ( 4 3 2 )\n",
        "Notes mention \\begindata here\nBODY399_GM = 7\n",
        "\\begindata\n  \n\\begintext\nBODY399_GM=7\n",
        "\\begindata\nBODY399_GM = (\n",
        "\\begindata\nBODY399_GM = 1\nBODY399_RADII = (1 2\n",
    ] {
        assert!(matches!(Pck::from_text(text), Err(GeoError::FrameParse(_))));
    }
    let valid =
        Pck::from_text("KPL/PCK\n\\begintext\nBODY399_GM=1\n\\begindata\nBODY399_RADII=(4 3 2)\n")
            .unwrap();
    assert_eq!(valid.radii(399), Some([4., 3., 2.]));
    assert_eq!(valid.gm(399), None);
    // No radii or GM is required for orientation or catalogue kernels.
    assert!(Pck::from_text("\\begindata\nBODY301_PM=(0 1)\n").is_ok());
}

#[test]
fn existing_pool_keeps_its_own_conversion() {
    // Literal and integer ratios from the pinned gm_de440 file (REVIEW-041).
    let p = Pck::from_text("KPL/PCK\n\\begindata\nBODY3_GM=(4.0350323562548019E+05)\n").unwrap();
    let native = p.gm(3).unwrap();
    assert_eq!(native.to_bits(), 4690675745268682316);
    assert_ne!(native.to_bits(), 403503.2356254802_f64.to_bits());
}

#[test]
fn standalone_rounding_uses_exact_integer_controls() {
    // Independent controls for the largest observed discrepancies. These
    // positive normal values and both neighbors lie within each binade.
    for (raw, n, d) in [
        (
            "4.0350323562548019E+05",
            40_350_323_562_548_019u128,
            100_000_000_000u128,
        ),
        (
            "1.2671276409999998D+08",
            12_671_276_409_999_998,
            100_000_000,
        ),
        ("1.3271244004127942e+11", 13_271_244_004_127_942, 100_000),
    ] {
        let text = format!("KPL/PCK\n\\begindata\nBODY3_GM=({raw})\n");
        let result = TextPck::parse_standalone(&text)
            .unwrap()
            .checked_gm(3)
            .unwrap()
            .unwrap();
        assert!(result.is_normal() && result > 0.);
        let b = result.to_bits();
        let dist = |bits: u64| {
            let m = (1u128 << 52) + u128::from(bits & ((1 << 52) - 1));
            (n << (1075 - (bits >> 52))).abs_diff(m * d)
        };
        assert!(dist(b) < dist(b - 1) && dist(b) < dist(b + 1));
    }
    for (midpoint, expected) in [
        ("9007199254740993", 9007199254740992_f64),
        ("9007199254740995", 9007199254740996_f64),
        ("5d-324", f64::from_bits(1)),
        ("1.7976931348623157e308", f64::MAX),
    ] {
        let p = parse(&format!("BODY3_GM={midpoint}")).unwrap();
        assert_eq!(
            p.checked_gm(3).unwrap().unwrap().to_bits(),
            expected.to_bits()
        );
    }
}

fn parse(records: &str) -> Result<TextPck, GeoError> {
    TextPck::parse_standalone(&format!("\nKPL/PCK\n\\begindata\n{records}\n"))
}

#[test]
fn exact_names_and_last_replacement_keep_invalid_distinct_from_absent() {
    let data="BODY3_GM=7\nBODY3_GM='undefined'\nBODY-8_RADII=(4,\n3,2)\nBODY03_GM=1\nbody3_gm=2\nBODY5_GM=7\nBODY5_GM=8\nLABEL='a+=b'\n\\begintext\nBODY3_GM=9";
    let p = parse(data).unwrap();
    assert_eq!(p.checked_radii(-8).unwrap(), Some([4., 3., 2.]));
    assert_eq!(p.checked_gm(5).unwrap(), Some(8.));
    assert!(p.checked_gm(3).is_err());
    assert_eq!(p.checked_radii(3).unwrap(), None);
    assert_eq!(p.checked_gm(4).unwrap(), None);
    for raw in ["0", "-0", "-1", "1D-400", "(1 2)", "'7'"] {
        assert!(parse(&format!("BODY3_GM={raw}"))
            .unwrap()
            .checked_gm(3)
            .is_err());
    }
    for raw in ["(1 2)", "(1 2 3 4)", "(1 2 0)", "(-1 2 3)", "'bad'"] {
        assert!(parse(&format!("BODY3_RADII={raw}"))
            .unwrap()
            .checked_radii(3)
            .is_err());
    }
}

#[test]
fn reject_partial_or_ambiguous_records_without_changing_native_pool_updates() {
    for text in [
        "",
        "X=1\nX+=2",
        "X=(1 2",
        "X=1 2",
        "X=(1) X=2",
        "X=(1\n\\begintext\n\\begindata\n2)",
        "X=()",
        "X='bad",
        "X=1D+",
        "X=NaN",
        "X=inf",
        "X=1e309",
        "X=@2020-JAN-1",
        "X=(1 '2')",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
    assert!(TextPck::parse_standalone("KPL/FK\n\\begindata\nX=1").is_err());
    assert!(parse(&format!("{}X=2", " ".repeat(132))).is_err());
    assert!(parse(&format!("X=(\n{}1)", "1\n".repeat(2100))).is_err());
    assert!(parse(&"A".repeat(TextPck::MAX_BYTES)).is_err());
    let mut pool = Pck::from_text("\\begindata\nBODY3_RADII=(4 3)\n").unwrap();
    pool.furnsh("\\begindata\nBODY3_RADII += (2)\n").unwrap();
    pool.furnsh("inactive text").unwrap();
    assert_eq!(pool.radii(3), Some([4., 3., 2.]));
}

#[test]
fn loading_an_empty_file_fails_even_when_earlier_records_exist() {
    let path = std::env::temp_dir().join(format!("geocalc-{}-empty.tpc", std::process::id()));
    let mut pool = Pck::from_text("\\begindata\nBODY3_GM=2").unwrap();
    use std::io::Write;
    std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .unwrap()
        .write_all(b"KPL/PCK\nBODY3_GM=4\n")
        .unwrap();
    let open = Pck::open(&path);
    let load = pool.load(&path);
    std::fs::remove_file(path).unwrap();
    assert!(open.is_err() && load.is_err());
    assert_eq!(pool.gm(3), Some(2.));
}
