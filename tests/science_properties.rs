use stkcraft_geocalc::{normalize_windows, Interval};

#[test]
fn closed_windows_match_exhaustive_half_step_membership() {
    let mut grid = Vec::new();
    for a in -3..=3 {
        for b in a..=3 {
            grid.push(Interval {
                start: a as f64,
                end: b as f64,
            });
        }
    }
    let mut cases = 0;
    for a in &grid {
        for b in &grid {
            for c in &grid {
                let original = [*a, *b, *c];
                let merged = normalize_windows(&original).unwrap();
                assert!(merged.windows(2).all(|w| w[0].end < w[1].start));
                for t in -7..=7 {
                    let x = t as f64 / 2.;
                    let contains = |w: &Interval| w.start <= x && x <= w.end;
                    assert_eq!(
                        original.iter().any(contains),
                        merged.iter().any(contains),
                        "{original:?} at {x}"
                    );
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 21952);
}

#[test]
fn orbital_difference_register_is_complete() {
    let mut entries = include_str!("../docs/science/orbit-differences.csv")
        .lines()
        .skip(1);
    let mut controls = include_str!("golden/portable_orbits.txt").lines();
    let mut total = 0;
    for (i, line) in include_str!("golden/orbit_precision.csv")
        .lines()
        .enumerate()
    {
        let portable = controls.next().unwrap();
        for (j, s) in line.split(',').skip(7).enumerate() {
            let native = format!("{:016x}", s.parse::<f64>().unwrap().to_bits());
            let output = &portable[j * 16..(j + 1) * 16];
            if output != native {
                let name = match j {
                    2 => "inclination",
                    4 => "argument_of_periapsis",
                    5 => "mean_anomaly",
                    _ => panic!("unexpected column {j}"),
                };
                let row = format!("{},{name},{native},{output}", i + 1);
                assert_eq!(entries.next(), Some(row.as_str()));
                total += 1;
            }
        }
    }
    assert_eq!(total, 26);
    assert!(controls.next().is_none() && entries.next().is_none());
}
