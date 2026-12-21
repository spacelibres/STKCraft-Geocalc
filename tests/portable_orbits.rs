use stkcraft_geocalc::{elements_from_state, State};
#[test]
fn portable_orbit_reproducibility() {
    if std::env::var("STKCRAFT_ORBIT_MATH").as_deref() != Ok("portable") {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .env("STKCRAFT_ORBIT_MATH", "portable")
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{} {}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
        return;
    }
    assert_eq!(stkcraft_geocalc::orbit::orbit_math_profile(), "portable");
    let mut controls = include_str!("golden/portable_orbits.txt").lines();
    let mut different = [0; 12];
    let mut count = 0;
    for line in include_str!("golden/orbit_precision.csv").lines() {
        let v: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let state = State {
            position: [v[0], v[1], v[2]],
            velocity: [v[3], v[4], v[5]],
        };
        let a = elements_from_state(&state, v[6]).unwrap();
        let actual = [
            a.perifocal_distance,
            a.eccentricity,
            a.inclination,
            a.ascending_node,
            a.argument_of_periapsis,
            a.mean_anomaly,
            a.true_anomaly,
            a.semi_major_axis,
            a.period,
            a.range,
            a.speed,
            a.gm,
        ];
        let row = controls.next().unwrap();
        assert_eq!(row.len(), 192);
        for (i, x) in actual.iter().enumerate() {
            if x.to_bits() != v[i + 7].to_bits() {
                different[i] += 1;
            }
            assert_eq!(
                x.to_bits(),
                u64::from_str_radix(&row[16 * i..16 * i + 16], 16).unwrap(),
                "row {count} column {i}"
            );
        }

        count += 1;
    }
    eprintln!("Native N0067 differences by column {different:?}");
    assert_eq!(count, 163);
    assert!(controls.next().is_none());
    assert_eq!(different, [0, 0, 6, 0, 12, 8, 0, 0, 0, 0, 0, 0]);
}
