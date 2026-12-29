use super::{evaluate_quaternion_packets, rescale_window, QuaternionPolicy};
use crate::frame::IDENTITY;

#[test]
fn powers_of_two_preserve_each_component_at_every_binary_exponent() {
    for e in -1074..=1023 {
        let a = if e < -1022 {
            f64::from_bits(1u64 << (e + 1074))
        } else {
            f64::from_bits(((e + 1023) as u64) << 52)
        };
        for x in [a, -a] {
            let q = [x, -x, 0., -0.];
            let (scaled, scale) = QuaternionPolicy::Rescaled.prepare(q).unwrap();
            assert_eq!(scaled.map(|v| (v * scale).to_bits()), q.map(f64::to_bits));
            if !(-511..=510).contains(&e) {
                assert_eq!(scaled[0].abs(), 1.);
            }
            for (i, component) in scaled.iter().enumerate() {
                assert!(component.is_finite(), "{i} {e}");
            }
        }
    }
    assert!(QuaternionPolicy::Rescaled
        .prepare([f64::MAX, 0., f64::from_bits(1), 0.])
        .is_err());
}

#[test]
fn hermite_and_lagrange_use_a_common_scale_including_the_derivative() {
    for x in [
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1.,
        2f64.powi(512),
        2f64.powi(1023),
    ] {
        // At the first epoch q = (x,0,0,0), dq/dt = (0,x,0,0).
        // QDQ2AV in the reference basis gives (-2,0,0) rad/s.
        for (subtype, packets) in [
            (0, vec![x, 0., 0., 0., 0., x, 0., 0.]),
            (1, vec![x, 0., 0., 0., x, x, 0., 0.]),
            (
                2,
                vec![x, 0., 0., 0., 0., x, 0., 0., -2., 0., 0., 0., 0., 0.],
            ),
            (3, vec![x, 0., 0., 0., -2., 0., 0.]),
        ] {
            let epochs = if subtype == 1 {
                &[0., 1.][..]
            } else {
                &[0.][..]
            };
            let (rot, av) = evaluate_quaternion_packets(
                subtype,
                1.,
                0.,
                epochs,
                packets,
                true,
                QuaternionPolicy::Rescaled,
            )
            .unwrap();
            assert_eq!(rot, IDENTITY);
            assert_eq!(av, Some([-2., 0., 0.]), "subtype={subtype} x={x}");
        }
    }
}

#[test]
fn polynomial_weights_survive_mixed_magnitudes_and_conflicting_signs_fail() {
    for x in [f64::MIN_POSITIVE, 1., 2f64.powi(1022)] {
        let (_, av) = evaluate_quaternion_packets(
            1,
            1.,
            0.,
            &[0., 1.],
            vec![x, 0., 0., 0., x, 2. * x, 0., 0.],
            true,
            QuaternionPolicy::Rescaled,
        )
        .unwrap();
        assert_eq!(av, Some([-4., 0., 0.]));
        assert!(evaluate_quaternion_packets(
            0,
            1.,
            0.,
            &[0., 1.],
            vec![x, 0., 0., 0., 0., 0., 0., 0., -x, 0., 0., 0., 0., 0., 0., 0.],
            false,
            QuaternionPolicy::Rescaled
        )
        .is_err());
    }
    let mut bad = [f64::MAX, 0., 0., 0., f64::from_bits(1), 0., 0., 0.];
    assert!(rescale_window(&mut bad, 4, 1).is_err());
    let mut zero = [0.; 4];
    assert!(rescale_window(&mut zero, 4, 1).is_err());
    assert!(rescale_window(&mut [], 4, 1).is_err());
}
