//! Native N0067 ray, frame and encoded clock boundary regressions.
use std::collections::HashMap;
use stkcraft_geocalc::{ck::CkKernel, DskKernel, Frames, Pck};

#[test]
fn spatial_edges_n0067() {
    if std::env::var("STKCRAFT_EDGE_CHILD").as_deref() == Ok("portable") {
        assert_eq!(stkcraft_geocalc::ck::ck_math_profile(), "portable");
        assert_eq!(stkcraft_geocalc::frame::frame_math_profile(), "portable");
        replay(true);
        return;
    }
    if cfg!(windows) {
        assert_eq!(stkcraft_geocalc::ck::ck_math_profile(), "native");
        replay(false);
    }
    #[cfg(feature = "wgc-glibc-rotation")]
    {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "spatial_edges_n0067"])
            .env("STKCRAFT_EDGE_CHILD", "portable")
            .env("STKCRAFT_CK_MATH", "portable")
            .env("STKCRAFT_FRAME_MATH", "portable")
            .env("STKCRAFT_WGC_GLIBC_ROT3", "1")
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{} {}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
    }
    #[cfg(all(not(windows), not(feature = "wgc-glibc-rotation")))]
    replay(true);
}

fn replay(linux: bool) {
    let delta: HashMap<usize, Vec<f64>> = include_str!("golden/spatial_linux_delta.csv")
        .lines()
        .map(|line| {
            let (i, data) = line.split_once(',').unwrap();
            (
                i.parse().unwrap(),
                data.split(',').map(|x| x.parse().unwrap()).collect(),
            )
        })
        .collect();
    assert_eq!(delta.len(), 220);
    let frames = Frames::open("tests/golden/dynamic_euler.tf").unwrap();
    let pck = Pck::open("target/kernels/pck00011.tpc").unwrap();
    let mut dsks = HashMap::new();
    let mut cks = HashMap::new();
    let mut failures = Vec::new();
    let mut counts = [0; 4];
    for (index, line) in include_str!("golden/spatial_edges.csv").lines().enumerate() {
        let f: Vec<_> = line.split(',').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let (offset, actual) = match f[0] {
            "dsk" => {
                counts[0] += 1;
                let kernel = dsks.entry(f[1]).or_insert_with(|| {
                    DskKernel::open(format!("tests/golden/dsk/{}.bds", f[1])).unwrap()
                });
                let seg = &kernel.segments()[n(2) as usize];
                let hit = seg
                    .ray_intercept([n(3), n(4), n(5)], [n(6), n(7), n(8)])
                    .unwrap();
                (
                    9,
                    hit.map(|(id, p)| {
                        [
                            vec![id as f64],
                            p.to_vec(),
                            seg.plate_normal(id).unwrap().to_vec(),
                        ]
                        .concat()
                    })
                    .unwrap_or_default(),
                )
            }
            "ck" => {
                counts[1] += 1;
                let ck = cks.entry(f[1]).or_insert_with(|| {
                    CkKernel::open(if f[1] == "cassini" {
                        "target/kernels/cassini/12289_12294ra.bc".to_owned()
                    } else {
                        format!("tests/golden/{}.bc", f[1])
                    })
                    .unwrap()
                });
                let av = n(5) == 1.;
                let hit = if av {
                    ck.ckgpav(n(2) as i32, n(3), n(4), 1)
                } else {
                    ck.ckgp(n(2) as i32, n(3), n(4), 1)
                }
                .unwrap();
                (
                    6,
                    hit.map(|p| {
                        let mut v = vec![p.clock];
                        v.extend(p.rotation.concat());
                        if av {
                            v.extend(p.angular_velocity.unwrap());
                        }
                        v
                    })
                    .unwrap_or_default(),
                )
            }
            "px" => {
                counts[2] += 1;
                (
                    4,
                    frames
                        .pxform_in(f[1], f[2], n(3), Some(&pck))
                        .unwrap()
                        .concat(),
                )
            }
            "sx" => {
                counts[3] += 1;
                let x = frames
                    .pxform_with_derivative(f[1], f[2], n(3), Some(&pck))
                    .unwrap();
                let mut v = vec![0.; 36];
                for i in 0..3 {
                    for j in 0..3 {
                        v[i * 6 + j] = x.rotation[i][j];
                        v[(i + 3) * 6 + j] = x.rotation_dot[i][j];
                        v[(i + 3) * 6 + j + 3] = x.rotation[i][j];
                    }
                }
                (4, v)
            }
            _ => panic!("bad fixture"),
        };
        let mut expected: Vec<_> = (offset..f.len()).map(n).collect();
        if linux {
            if let Some(values) = delta.get(&index) {
                expected.clone_from(values);
            }
        }
        if actual.len() != expected.len()
            || actual
                .iter()
                .zip(&expected)
                .any(|(a, b)| a.to_bits() != b.to_bits())
        {
            failures.push(format!(
                "{} {index} {:?} got {actual:?} expected {expected:?}",
                f[0],
                &f[1..offset]
            ));
        }
    }
    assert_eq!(counts, [672, 588, 432, 432]);
    assert!(
        failures.is_empty(),
        "{} differences\n{}",
        failures.len(),
        failures.join("\n")
    );
}
