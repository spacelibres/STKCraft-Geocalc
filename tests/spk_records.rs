//! Independent checks of caller-selected records. No external kernel download.
use stkcraft_geocalc::{
    daf::DafFile,
    spk::records::{chebyshev_record, sampled_window, MAX_RECORD_WORDS},
    GeoError, SpkKernel,
};

#[test]
fn position_rates_and_independent_rate_series() {
    // x = 3 + 2t + t^2, y = -x, z = 2x. t=(et-4)/2.
    let mut record = vec![4., 2., 3.5, 2., 0.5, -3.5, -2., -0.5, 7., 4., 1.];
    for et in [2., 4., 5., 6.] {
        let t = (et - 4.) / 2.;
        let x = 3. + 2. * t + t * t;
        let dx = 1. + t;
        let v = chebyshev_record(2, &record, et).unwrap();
        assert_eq!(v.values, [x, -x, 2. * x]);
        assert_eq!(v.rates, [dx, -dx, 2. * dx]);
    }
    record.extend([10., 2., 0., 20., 4., 0., 30., 6., 0.]);
    let v = chebyshev_record(3, &record, 5.).unwrap();
    assert_eq!(v.values, [4.25, -4.25, 8.5]);
    assert_eq!(v.rates, [11., 22., 33.]);
}

#[test]
fn rounded_et_endpoints_are_closed_without_extrapolation() {
    let outside = f64::from_bits(1.1_f64.to_bits() + 1);
    for sign in [-1., 1.] {
        let mut record = vec![sign, 0.1, 0., 1., 0., 0., 0., 0.];
        for kind in [2, 3] {
            if kind == 3 {
                record.extend([0., 2., 0., 0., 0., 0.]);
            }
            let value = chebyshev_record(kind, &record, sign * 1.1).unwrap();
            // T1 at (1.1 - 1) / 0.1 in binary64 is four ULP above 1.
            // The original kernel evaluates that argument without snapping it.
            let expected = sign * f64::from_bits(0x3ff0_0000_0000_0004);
            assert_eq!(value.values, [expected, 0., 0.]);
            assert_eq!(value.rates[0], if kind == 2 { 10. } else { 2. * expected });
            assert!(chebyshev_record(kind, &record, sign * outside).is_err());
        }
    }
    assert!(chebyshev_record(2, &[f64::MAX, f64::MAX, 0., 0., 0.], 0.).is_err());
}

#[test]
fn kernel_uses_segment_coverage_at_rounded_record_boundaries(
) -> Result<(), Box<dyn std::error::Error>> {
    // Three degree-one records in a synthetic little-endian DAF. No kernel fixture edits.
    let stop = 3.0_f64 * 0.2;
    let exterior = f64::from_bits(stop.to_bits() + 1);
    for kind in [2_i32, 3] {
        let mut data = Vec::<f64>::new();
        for mid in [0.1, 0.3, 0.5] {
            data.extend([mid, 0.1, 0., 1., 0., 0., 0., 0.]);
            if kind == 3 {
                data.extend([0., 2., 0., 0., 0., 0.]);
            }
        }
        let width = data.len() / 3;
        assert!(chebyshev_record(kind, &data[2 * width..], stop).is_err());
        data.extend([0., 0.2, width as f64, 3.]);
        let mut bytes = vec![0_u8; 4096];
        bytes[..8].copy_from_slice(b"DAF/SPK ");
        bytes[88..96].copy_from_slice(b"LTL-IEEE");
        let end_word = 384 + data.len() as i32;
        for (offset, value) in [(8, 2_i32), (12, 6), (76, 2), (80, 2), (84, end_word + 1)] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[1040..1048].copy_from_slice(&1_f64.to_le_bytes());
        bytes[1056..1064].copy_from_slice(&stop.to_le_bytes());
        for (chunk, value) in bytes[1064..1088]
            .chunks_exact_mut(4)
            .zip([101, 0, 1, kind, 385, end_word])
        {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        for (chunk, value) in bytes[3072..].chunks_exact_mut(8).zip(data) {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        let path =
            std::env::temp_dir().join(format!("geo-closed-{}-{kind}.bsp", std::process::id()));
        std::fs::write(&path, bytes)?;
        let kernel = SpkKernel::open(&path);
        std::fs::remove_file(&path)?;
        let kernel = kernel?;
        for (et, mid) in [(0., 0.1), (0.2, 0.3), (0.4, 0.5), (stop, 0.5)] {
            let state = kernel.state_inertial(101, 0, et, 1)?;
            let t = (et - mid) / 0.1;
            assert_eq!(state.position[0].to_bits(), t.to_bits());
            assert_eq!(state.velocity[0], if kind == 2 { 10. } else { 2. * t });
        }
        assert!(kernel.state_inertial(101, 0, exterior, 1).is_err());
    }
    Ok(())
}

#[test]
fn directory_selection_keeps_descriptor_strict_and_rejects_mismatches() {
    use stkcraft_geocalc::spk::records::ChebyshevSelection;
    let beyond = f64::from_bits(1_f64.to_bits() + 1);
    for et in [-beyond, beyond] {
        assert!(ChebyshevSelection::new(-1., 1., 2, et, -1. ..=1.).is_err());
        let slot = ChebyshevSelection::new(-1., 1., 2, et, -beyond..=beyond).unwrap();
        assert_eq!(slot.index(), usize::from(et > 0.));
        let mid = et.signum() * 0.5;
        let result = slot
            .evaluate(2, &[mid, 0.5, 0., 1., 0., 0., 0., 0.])
            .unwrap();
        assert_eq!(result.values[0], (et - mid) / 0.5);
        for bad in [[-mid, 0.5], [mid, 0.25], [mid * 0.75, 0.5]] {
            assert!(slot.evaluate(2, &[bad[0], bad[1], 1., 2., 3.]).is_err());
        }
    }
    for n in [0, usize::MAX] {
        assert!(ChebyshevSelection::new(-1., 1., n, 0., -1. ..=1.).is_err());
    }
    for bad in [f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(ChebyshevSelection::new(-1., bad, 2, 0., -1. ..=1.).is_err());
        assert!(ChebyshevSelection::new(-1., 1., 2, bad, -1. ..=1.).is_err());
        assert!(ChebyshevSelection::new(-1., 1., 2, 0., -1. ..=bad).is_err());
    }
    assert!(ChebyshevSelection::new(-1., 1., 2, 0., -1. ..=1.1).is_err());
    assert!(ChebyshevSelection::new(-1., 1., 2, 0., -1.1..=1.).is_err());
}

#[test]
fn irregular_states_and_derivatives() {
    let times = [-2., 0., 1., 3.];
    let states: Vec<f64> = times
        .iter()
        .copied()
        .flat_map(|x| [x * x * x, x * x, x, 3. * x * x, 2. * x, 1.])
        .collect();
    for ty in [9, 13] {
        let value = sampled_window(ty, &times, &states, 0.5).unwrap();
        assert_eq!(value.values, [0.125, 0.25, 0.5]);
        assert_eq!(value.rates, [0.75, 1., 1.]);
    }
    let pair = [1., 2., 3., 0., 0., 0., 3., 4., 5., 0., 0., 0.];
    assert_eq!(
        sampled_window(9, &[0., 1.], &pair, 0.5).unwrap().rates,
        [0.; 3]
    );
    assert_eq!(
        sampled_window(13, &[0., 1.], &pair, 0.5).unwrap().rates,
        [3.; 3]
    );
}

#[test]
fn independent_golden_endpoints_match_bits() -> Result<(), Box<dyn std::error::Error>> {
    // Read the endpoint windows directly, independently of the kernel selector.
    let path = "tests/golden/spk_interpolated.bsp";
    let daf = DafFile::open(path)?;
    let kernel = SpkKernel::open(path)?;
    // 900001 has a higher-priority overlapping segment at the right endpoint.
    let mut checked = [0; 2];
    for s in kernel
        .segments()
        .iter()
        .filter(|s| matches!(s.target, 900001 | 1300001) && s.start_et == -10_000_000.)
    {
        assert_eq!((s.center, s.frame), (0, 1));
        let tail = daf.read_doubles(s.end_word - 1, 2)?;
        let size = tail[0] as usize + 1;
        let n = tail[1] as usize;
        for (et, offset) in [(s.start_et, 0), (s.end_et, n - size)] {
            let epochs = daf.read_doubles(s.start_word + 6 * n + offset, size)?;
            let records = daf.read_doubles(s.start_word + 6 * offset, 6 * size)?;
            let v = sampled_window(s.data_type, &epochs, &records, et)?;
            let full = kernel.state_inertial(s.target, 0, et, 1)?;
            let row = include_str!("golden/spk_interpolated_geometric.csv")
                .lines()
                .skip(1)
                .find(|line| {
                    let mut cols = line.split(',');
                    cols.next().and_then(|x| x.parse().ok()) == Some(s.target)
                        && cols.next().and_then(|x| x.parse().ok()) == Some(et)
                        && cols.next() == Some("1")
                })
                .ok_or("missing reference row")?;
            let expected: Vec<f64> = row
                .split(',')
                .skip(3)
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            assert_eq!(expected.len(), 6);
            for (actual, reference) in full
                .position
                .into_iter()
                .chain(full.velocity)
                .zip(&expected)
            {
                assert_eq!(actual.to_bits(), reference.to_bits());
            }
            if s.target == 900001 && et == s.end_et {
                // The earlier segment's own endpoint must differ from the selected one.
                assert_ne!(v.values[0].to_bits(), expected[0].to_bits());
                continue;
            }
            for (actual, reference) in v.values.into_iter().chain(v.rates).zip(expected) {
                assert_eq!(
                    actual.to_bits(),
                    reference.to_bits(),
                    "type {} ET {et}",
                    s.data_type
                );
            }
            checked[usize::from(s.data_type == 13)] += 1;
        }
    }
    assert_eq!(checked, [1, 2]);
    Ok(())
}

#[test]
fn single_hermite_node_needs_explicit_segment_coverage() {
    use stkcraft_geocalc::spk::records::sampled_window_in_segment;
    let row = [1., 2., 3., 4., 5., 6.];
    assert!(sampled_window(13, &[1.], &row, 2.).is_err());
    let sample = |t| sampled_window_in_segment(13, &[1.], &row, t, 0.0..=2.0);
    assert_eq!(sample(0.).unwrap().values, [-3., -3., -3.]);
    assert_eq!(sample(2.).unwrap().values, [5., 7., 9.]);
    assert_eq!(sample(2.).unwrap().rates, [4., 5., 6.]);
    assert!(sample(2.1).is_err());
    assert!(sampled_window_in_segment(13, &[1.], &row, 2., 0.0..=f64::INFINITY).is_err());
    assert!(sampled_window_in_segment(9, &[1.], &row, 2., 0.0..=2.0).is_err());
    assert!(sampled_window_in_segment(13, &[0., 1.], &[0.; 12], 2., 0.0..=2.0).is_err());
    assert!(sampled_window_in_segment(13, &[0., 1.], &[0.; 12], 0.75, 0.0..=0.5).is_err());
}

#[test]
fn hostile_interpolation_controls_are_errors() -> Result<(), Box<dyn std::error::Error>> {
    let path = "tests/golden/spk_interpolated.bsp";
    let mut bytes = std::fs::read(path)?;
    assert_eq!(&bytes[88..96], b"LTL-IEEE");
    let kernel = SpkKernel::open(path)?;
    let s = kernel
        .segments()
        .iter()
        .find(|s| s.target == 1300001)
        .ok_or("missing segment")?;
    let offset = (s.end_word - 2) * 8;
    let file = std::env::temp_dir().join(format!("geo-control-{}.bsp", std::process::id()));
    for invalid in [f64::MAX, 1.25, f64::NAN] {
        bytes[offset..offset + 8].copy_from_slice(&invalid.to_le_bytes());
        std::fs::write(&file, &bytes)?;
        let damaged = SpkKernel::open(&file)?;
        std::fs::remove_file(&file)?;
        assert!(matches!(
            damaged.state_inertial(s.target, 0, 0., 1),
            Err(GeoError::BadDaf(_))
        ));
    }
    Ok(())
}

#[test]
fn shared_window_conventions_and_limits() {
    use stkcraft_geocalc::spk::records::window_start;
    let t = [0., 1., 3., 4., 10., 11.];
    assert_eq!(window_start(&t, 2, 3.).unwrap(), 1);
    assert_eq!(window_start(&t, 4, 3.).unwrap(), 0);
    assert_eq!(window_start(&t, 3, 2.).unwrap(), 1);
    assert_eq!(window_start(&t, 1, 2.).unwrap(), 2);
    assert_eq!(window_start(&t, 1, 1.9).unwrap(), 1);
    assert_eq!(window_start(&t, 3, 0.).unwrap(), 0);
    assert_eq!(window_start(&t, 3, 11.).unwrap(), 3);
    assert_eq!(window_start(&[0.], 1, 0.).unwrap(), 0);
    assert!(window_start(&t, 0, 1.).is_err());
    assert!(window_start(&t, 7, 1.).is_err());
    assert!(window_start(&t, 3, 11.1).is_err());
    assert!(window_start(&t, 3, f64::NAN).is_err());
    assert!(window_start(&[1., 1.], 1, 1.).is_err());
    assert!(window_start(&[], 1, 1.).is_err());
    assert!(window_start(&[0., f64::INFINITY], 2, 1.).is_err());
    assert!(window_start(&[0.; 65], 65, 0.).is_err());
}

#[test]
fn invalid_records_fail_closed() {
    let good = [0., 1., 1., 2., 3.];
    assert!(matches!(
        chebyshev_record(9, &good, 0.),
        Err(GeoError::UnsupportedType(9))
    ));
    for et in [f64::NAN, f64::INFINITY, 1.5] {
        assert!(chebyshev_record(2, &good, et).is_err());
        assert!(sampled_window(9, &[0., 1.], &[0.; 12], et).is_err());
    }
    for bad in [
        vec![],
        vec![0., 1.],
        vec![0., -1., 1., 2., 3.],
        vec![0., 1., 1., 2., f64::NAN],
        vec![0.; MAX_RECORD_WORDS + 3],
        vec![0., 1., f64::MAX, f64::MAX, 0., 0., 0., 0.],
    ] {
        assert!(chebyshev_record(2, &bad, 1.).is_err());
    }
    assert!(chebyshev_record(3, &good, 0.).is_err());
    assert!(matches!(
        sampled_window(8, &[0., 1.], &[0.; 12], 1.),
        Err(GeoError::UnsupportedType(8))
    ));
    for ty in [9, 13] {
        for times in [
            vec![],
            vec![0., 0.],
            vec![1., 0.],
            vec![0., f64::INFINITY],
            (0..65).map(f64::from).collect(),
        ] {
            assert!(sampled_window(ty, &times, &vec![0.; 6 * times.len()], 0.).is_err());
        }
        assert!(sampled_window(ty, &[0., 1.], &[0.; 11], 1.).is_err());
        assert!(sampled_window(ty, &[0., 1.], &[f64::NAN; 12], 1.).is_err());
        assert!(sampled_window(ty, &[0., 4.], &[f64::MAX; 12], 2.).is_err());
    }
}
