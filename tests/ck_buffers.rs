use stkcraft_geocalc::{ck::CkKernel, daf::DafFile, GeoError};

// A single type 1 pointing with no AV. Array addresses are one-based.
// The padding after the array must not be interpreted as a second record.
fn sample() -> Vec<u8> {
    let mut b = vec![0; 4096];
    b[..8].copy_from_slice(b"DAF/CK  ");
    b[88..96].copy_from_slice(b"LTL-IEEE");
    for (at, v) in [(8, 2_i32), (12, 6), (76, 2), (80, 2), (84, 391)] {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    set(&mut b, 131, 1.);
    set(&mut b, 132, 42.);
    set(&mut b, 133, 42.);
    for (i, v) in [-1001_i32, 1, 1, 0, 385, 390].into_iter().enumerate() {
        let p = 1064 + i * 4;
        b[p..p + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (i, v) in [1., 0., 0., 0., 42., 1.].into_iter().enumerate() {
        set(&mut b, 385 + i, v);
    }
    b
}

fn set(bytes: &mut [u8], word: usize, value: f64) {
    bytes[(word - 1) * 8..word * 8].copy_from_slice(&value.to_le_bytes());
}

#[test]
fn ck_byte_order_must_agree_with_the_declared_dimensions() {
    for (name, wrong) in [
        ("tests/golden/ck4_big.bc", b"LTL-IEEE"),
        ("tests/golden/ck4.bc", b"BIG-IEEE"),
        ("tests/golden/ck4.bc", b"VAX-DFLT"),
    ] {
        let mut b = std::fs::read(name).unwrap();
        assert_eq!(
            CkKernel::from_bytes(b.clone()).unwrap().segments().len(),
            12
        );
        b[88..96].copy_from_slice(wrong);
        assert!(matches!(CkKernel::from_bytes(b), Err(GeoError::BadDaf(_))));
    }
}

#[test]
fn impossible_summary_links_are_errors_before_address_arithmetic() {
    for v in [f64::MAX, 4294967297.0, 2., 3.] {
        let mut b = sample();
        set(&mut b, 129, v);
        assert!(matches!(DafFile::from_bytes(b), Err(GeoError::BadDaf(_))));
    }
    for (word, value) in [(130, 1.), (130, f64::NAN), (131, 1.5)] {
        let mut b = sample();
        set(&mut b, word, value);
        assert!(matches!(DafFile::from_bytes(b), Err(GeoError::BadDaf(_))));
    }
}

#[test]
fn bad_sample_counts_do_not_cross_a_segment_or_panic() {
    for v in [f64::MAX, 1.25, 2., f64::NAN, 0., -1.] {
        let mut b = sample();
        set(&mut b, 390, v);
        let file = CkKernel::from_bytes(b);
        let answer = file.and_then(|k| k.ckgp(-1001, 42., 0., 1));
        assert!(
            matches!(answer, Err(GeoError::BadDaf(_))),
            "{v}: {answer:?}"
        );
    }
}

#[test]
fn discrete_pointing_has_no_synthetic_rate_or_extrapolation() {
    let k = CkKernel::from_bytes(sample())
        .unwrap()
        .with_checked_quaternions();
    let p = k.ckgp(-1001, 42., 0., 1).unwrap().unwrap();
    assert_eq!(p.clock, 42.);
    assert_eq!(p.rotation, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
    assert_eq!(p.angular_velocity, None);
    assert!(k.ckgpav(-1001, 42., 0., 1).unwrap().is_none());
    for t in [42_f64.to_bits() - 1, 42_f64.to_bits() + 1] {
        assert!(k.ckgp(-1001, f64::from_bits(t), 0., 1).unwrap().is_none());
    }
    for (offset, value) in [(1076, 2_i32), (1080, -1), (1084, 384), (1084, 513)] {
        let mut b = sample();
        b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(CkKernel::from_buffers(vec![sample(), b]).is_err());
    }
    let mut b = sample();
    set(&mut b, 132, f64::NAN);
    assert!(CkKernel::from_bytes(b).is_err());
    assert!(CkKernel::from_bytes(Vec::new()).is_err());
}

// Exercise the full call sequence including the per-kernel search cache.
// Preserve signed zero, optional rate, returned frame and errors.
fn compare(files: &[&str], rows: &str, order: Option<&str>) -> usize {
    let a = CkKernel::open_all(files).unwrap();
    let scaled = CkKernel::open_all(files)
        .unwrap()
        .with_rescaled_quaternions();
    let b =
        CkKernel::from_buffers(files.iter().map(|p| std::fs::read(p).unwrap()).collect()).unwrap();
    let mut count = 0;
    for row in rows.lines().skip(1) {
        let mut fields = row.split(',');
        if let Some(label) = order {
            if fields.next() != Some(label) {
                continue;
            }
        }
        let i = fields.next().unwrap().parse().unwrap();
        let t = fields.next().unwrap().parse().unwrap();
        let tol = fields.next().unwrap().parse().unwrap();
        let av = fields.next() == Some("1");
        let frame = fields.next().unwrap().parse().unwrap();
        let query = |k: &CkKernel| {
            let result = if av {
                k.ckgpav(i, t, tol, frame)
            } else {
                k.ckgp(i, t, tol, frame)
            };
            result.map_err(|e| e.to_string()).map(|hit| {
                hit.map(|p| {
                    (
                        p.reference_frame,
                        p.clock.to_bits(),
                        p.rotation.map(|r| r.map(f64::to_bits)),
                        p.angular_velocity.map(|r| r.map(f64::to_bits)),
                    )
                })
            })
        };
        let expected = query(&a);
        assert_eq!(expected, query(&b), "{i} {t} {tol} {av} {frame}");
        assert_eq!(
            expected,
            query(&scaled),
            "scaled {i} {t} {tol} {av} {frame}"
        );
        count += 1;
    }
    count
}

#[test]
fn signed_binary_powers_reach_the_public_reader_at_all_exponents() {
    let mut data = sample();
    for exponent in -1074..=1023 {
        let power = if exponent < -1022 {
            f64::from_bits(1u64 << (exponent + 1074))
        } else {
            2f64.powi(exponent)
        };
        for t in [power, -power] {
            for (index, x) in [t, -t, t, -t].into_iter().enumerate() {
                set(&mut data, 385 + index, x);
            }
            let hit = CkKernel::from_bytes(data.clone())
                .unwrap()
                .with_rescaled_quaternions()
                .ckgp(-1001, 42., 0., 1)
                .unwrap()
                .unwrap();
            assert_eq!(
                hit.rotation,
                [[0., 0., 1.], [-1., 0., 0.], [0., -1., 0.]],
                "e={exponent}"
            );
            assert_eq!(hit.clock, 42.);
            assert_eq!(hit.reference_frame, 1);
            assert!(hit.angular_velocity.is_none());
        }
    }
}

#[test]
fn basis_change_cannot_emit_infinite_rates_in_checked_modes() {
    let mut b = sample();
    b[84..88].copy_from_slice(&394_i32.to_le_bytes());
    b[1076..1080].copy_from_slice(&1_i32.to_le_bytes());
    b[1084..1088].copy_from_slice(&393_i32.to_le_bytes());
    for (index, x) in [f64::MAX, f64::MAX, f64::MAX, 42., 1.]
        .into_iter()
        .enumerate()
    {
        set(&mut b, 389 + index, x);
    }
    let reader = CkKernel::from_bytes(b).unwrap();
    let native = reader.ckgpav(-1001, 42., 0., 17).unwrap().unwrap();
    assert!(native
        .angular_velocity
        .unwrap()
        .iter()
        .any(|x| !x.is_finite()));
    for kernel in [
        reader.clone().with_checked_quaternions(),
        reader.with_rescaled_quaternions(),
    ] {
        assert_eq!(
            kernel
                .ckgpav(-1001, 42., 0., 1)
                .unwrap()
                .unwrap()
                .angular_velocity,
            Some([f64::MAX; 3])
        );
        assert!(kernel.ckgpav(-1001, 42., 0., 17).is_err());
        assert!(kernel
            .ckgp(-1001, 42., 0., 17)
            .unwrap()
            .unwrap()
            .angular_velocity
            .is_none());
    }
}

#[test]
fn all_six_types_match_file_order_queries_and_native_profiles() {
    let a = "tests/golden/ck_types_a.bc";
    let b = "tests/golden/ck_types_b.bc";
    let csv = include_str!("golden/ck_ticks.csv");
    let ab = compare(&[a, b], csv, Some("ab"));
    let ba = compare(&[b, a], csv, Some("ba"));
    assert!(ab > 0 && ba > 0);
    assert_eq!(ab + ba, 32622);
    for (file, rows, count) in [
        ("tests/golden/ck4.bc", include_str!("golden/ck4.csv"), 2072),
        ("tests/golden/ck5.bc", include_str!("golden/ck5.csv"), 19072),
        ("tests/golden/ck6.bc", include_str!("golden/ck6.csv"), 6432),
    ] {
        assert_eq!(compare(&[file], rows, None), count);
    }
}

#[test]
fn reject_bad_interpolation_controls_before_following_offsets() {
    for ty in [2_i32, 3, 4, 5, 6] {
        for value in [0., 1.25, f64::MAX, f64::INFINITY, f64::NAN] {
            let mut b = sample();
            b[1072..1076].copy_from_slice(&ty.to_le_bytes());
            set(&mut b, 390, value);
            let answer = CkKernel::from_bytes(b).and_then(|k| k.ckgp(-1001, 42., 0., 1));
            assert!(matches!(answer, Err(GeoError::BadDaf(_))), "{ty}: {value}");
        }
    }
    // First CK4 packet and its generic-segment pointer and count fields.
    for (word, v) in [
        (389, 6357249.25),
        (389, 6357249. + (1_u64 << 49) as f64),
        (3664, f64::MAX),
        (4084, -1.),
        (4088, 205.5),
        (4092, -1.),
    ] {
        let mut b = std::fs::read("tests/golden/ck4.bc").unwrap();
        set(&mut b, word, v);
        assert!(
            matches!(
                CkKernel::from_bytes(b).and_then(|k| k.ckgp(-740000, 0., 0., 1)),
                Err(GeoError::BadDaf(_))
            ),
            "{word} {v}"
        );
    }
    // Real CK6 one-interval descriptor. Corrupt the start or stop pointer
    // without changing the extent of the outer DAF segment.
    for (word, v) in [(544, 0.), (544, 1.5), (545, 4.), (545, 159.), (546, 2.)] {
        let mut b = std::fs::read("tests/golden/ck6.bc").unwrap();
        set(&mut b, word, v);
        assert!(matches!(
            CkKernel::from_bytes(b).and_then(|k| k.ckgp(-760000, 100., 0., 1)),
            Err(GeoError::BadDaf(_))
        ));
    }
}
