use stkcraft_geocalc::{elements_from_state, State};

#[test]
fn orbital_limits_n0067() {
    let mut differences = Vec::new();
    let mut count = 0;
    for line in include_str!("golden/orbit_edges.csv").lines() {
        let f: Vec<_> = line.split(',').collect();
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let state = State {
            position: [number(0), number(1), number(2)],
            velocity: [number(3), number(4), number(5)],
        };
        match elements_from_state(&state, number(6)) {
            Err(error) if f.len() == 8 && error.to_string() == f[7] => {}
            Ok(a) if f.len() == 19 => {
                for (i, x) in [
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
                ]
                .iter()
                .enumerate()
                {
                    if x.to_bits() != number(i + 7).to_bits() {
                        differences.push(format!(
                            "row {count} field {i}: {x:?} expected {}",
                            f[i + 7]
                        ));
                    }
                }
            }
            other => differences.push(format!("row {count}: {other:?} expected {}", f[7])),
        }
        count += 1;
    }
    assert_eq!(count, 378);
    assert!(
        differences.is_empty(),
        "{} differences: {differences:#?}",
        differences.len()
    );
}

#[test]
fn portable_periapsis_linux_n0067() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_wgc_geometry"))
        .args(["elements", "target/kernels/gm_de431.tpc"])
        .env("STKCRAFT_SPK", "target/kernels/de442.bsp")
        .env("STKCRAFT_ORBIT_ASIN", "portable")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut child = result;
    use std::io::Write;
    writeln!(child.stdin.take().unwrap(), "301,399,0,NONE").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        text.split(',')
            .nth(8)
            .unwrap()
            .parse::<f64>()
            .unwrap()
            .to_bits(),
        68.05335131996787_f64.to_bits()
    );
}
