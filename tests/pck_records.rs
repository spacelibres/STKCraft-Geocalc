//! Synthetic contract probes. A record describes a conversion, not physical acceptance.
use stkcraft_geocalc::TextPck;

fn source(data: &str) -> TextPck {
    TextPck::parse_standalone(&format!("KPL/PCK\n\\begindata\n{data}")).unwrap()
}

#[test]
fn tokens_share_the_last_numeric_assignment_and_exact_word() {
    let p=source("BODY9_GM=(1 2)\nBODY9_GM='private'\nBODY9_GM=+1.250D0\nBODY-8_RADII=(5,\n4.,.03d+2)\nOTHER=(2,3)\nbody9_GM=1\n\\begintext\nBODY9_GM=9");
    let records = p.constant_records().unwrap();
    assert_eq!(records.len(), 2);
    let axes = &records[0];
    assert_eq!(
        (axes.name, axes.body, axes.field, axes.unit),
        ("BODY-8_RADII", -8, "RADII", "km")
    );
    assert_eq!(axes.tokens, ["5", "4.", ".03d+2"]);
    assert_eq!(axes.values, [5., 4., 3.]);
    assert_eq!(p.checked_radii(-8).unwrap().unwrap(), axes.values);
    let gm = &records[1];
    assert_eq!(
        (gm.name, gm.body, gm.field, gm.unit),
        ("BODY9_GM", 9, "GM", "km**3/s**2")
    );
    assert_eq!(gm.tokens, ["+1.250D0"]);
    assert_eq!(gm.values[0].to_bits(), 0x3ff4000000000000);
    assert!(std::ptr::eq(gm.values, p.array("BODY9_GM").unwrap()));
    assert_eq!(Some(gm.values[0]), p.checked_gm(9).unwrap());
    assert_eq!(p.array("OTHER"), Some([2., 3.].as_slice()));
    assert!(p.gm_record(8).unwrap().is_none());
    assert!(p.radii_record(9).unwrap().is_none());
}

#[test]
fn full_inventory_rejects_invalid_winners_without_losing_other_queries() {
    for data in [
        "BODY1_GM=5\nBODY1_GM='hidden'",
        "BODY1_GM=(1 2)",
        "BODY1_RADII=(1 2)",
        "BODY03_GM=7",
        "BODY+3_GM=7",
        "BODY-0_GM=7",
        "BODY2147483648_RADII=(1 2 3)",
        "BODY_BAD_GM=7",
    ] {
        let p = source(&format!("BODY2_GM=4\n{data}"));
        assert!(p.constant_records().is_err(), "{data}");
        assert_eq!(p.checked_gm(2).unwrap(), Some(4.));
    }
    let p = source("BODY3_GM=2\nBODY3_GM='hidden'");
    assert!(p.array("BODY3_GM").is_none());
    assert!(p.gm_record(3).is_err());
    assert!(p.checked_gm(3).is_err());
    assert!(source("OTHER=1").constant_records().unwrap().is_empty());
}

#[test]
fn audit_preserves_zero_and_signs_but_physical_queries_reject_them() {
    let p = source("BODY-2147483648_GM=-0\nBODY2147483647_RADII=(1 0 -3)\nBODY2_GM=1d-400");
    assert_eq!(p.constant_records().unwrap().len(), 3);
    let gm = p.gm_record(i32::MIN).unwrap().unwrap();
    assert_eq!(gm.values[0].to_bits(), (-0.0f64).to_bits());
    assert_eq!(gm.tokens, ["-0"]);
    assert!(p.checked_gm(i32::MIN).is_err());
    assert_eq!(
        p.radii_record(i32::MAX).unwrap().unwrap().tokens,
        ["1", "0", "-3"]
    );
    assert!(p.checked_radii(i32::MAX).is_err());
    assert_eq!(p.gm_record(2).unwrap().unwrap().tokens, ["1d-400"]);
    assert!(p.checked_gm(2).is_err());
}
