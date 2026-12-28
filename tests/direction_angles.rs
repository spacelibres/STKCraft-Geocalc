//! Analytic controls independent of the half-chord algorithm.
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use stkcraft_geocalc::fov::{separation, Fov};
use stkcraft_geocalc::separation::{checked_separation, unit_direction};

#[test]
fn explicit_error_policy_and_unit_directions() {
    for bad in [
        [-0., 0., 0.],
        [0., f64::NAN, 0.],
        [f64::INFINITY, 1., 0.],
        [0., -f64::INFINITY, 1.],
    ] {
        assert_eq!(unit_direction(bad), None);
        assert_eq!(checked_separation(X, bad), None);
        assert_eq!(checked_separation(bad, X), None);
        if bad != [0.; 3] {
            assert!(separation(X, bad).is_nan());
        }
    }
    for s in [f64::from_bits(1), 1., f64::MAX] {
        let u = unit_direction([s, -s, -0.]).unwrap();
        assert!((u[0] - std::f64::consts::FRAC_1_SQRT_2).abs() <= f64::EPSILON);
        assert_eq!(u[0], -u[1]);
        assert!(u[2].is_sign_negative());
        assert_eq!(
            checked_separation(X, [s, s, 0.]),
            Some(separation(X, [s, s, 0.]))
        );
    }
}

#[test]
fn circular_visibility_is_independent_of_ray_scale() {
    let fov = Fov::from_text(
        r"\begindata
INS-17_FOV_SHAPE = 'CIRCLE'
INS-17_FOV_FRAME = 'J2000'
INS-17_BORESIGHT = ( 1 0 0 )
INS-17_FOV_BOUNDARY = ( 2 3 0 )
\begintext",
        -17,
    )
    .unwrap();
    for scale in [f64::from_bits(1), 1., f64::MAX] {
        assert!(fov.contains_direction([scale, scale, 0.]));
        assert!(!fov.contains_direction([0., scale, 0.]));
        assert!(!fov.contains_direction([-scale, -scale, 0.]));
    }
    assert!(!fov.contains_direction([0.; 3]));
    assert!(!fov.contains_direction([1., f64::NAN, 0.]));
}

const X: [f64; 3] = [1., 0., 0.];

#[test]
fn finite_nonzero_directions_survive_extreme_magnitudes() {
    for scale in [
        f64::from_bits(1),
        f64::from_bits(17),
        f64::MIN_POSITIVE,
        1.,
        f64::MAX,
    ] {
        let diagonal = [scale, scale, 0.];
        for (v, expected) in [
            (X, FRAC_PI_4),
            ([-1., 0., 0.], PI - FRAC_PI_4),
            ([-scale, scale, 0.], FRAC_PI_2),
            (diagonal, 0.),
            ([-scale, -scale, 0.], PI),
        ] {
            let angle = separation(v, diagonal);
            assert!(
                (angle - expected).abs() <= 2. * f64::EPSILON,
                "{v:?} vs {diagonal:?} got {angle}"
            );
            assert_eq!(angle, separation(diagonal, v));
        }
    }
    let tiny = f64::from_bits(1);
    assert!((separation(X, [tiny, 2. * tiny, 0.]) - 2_f64.atan()).abs() < 4. * f64::EPSILON);
}

#[test]
fn a_representable_chord_must_not_be_lost_by_halving() {
    for bits in [
        1,
        3,
        5,
        (1_u64 << 52) - 1,
        (1_u64 << 52) + 1,
        (1_u64 << 53) - 1,
    ] {
        let delta = f64::from_bits(bits);
        // atan(delta) rounds to delta. An odd significand is lost if
        // division by two rounds the chord to a subnormal first.
        assert_eq!(separation(X, [1., delta, 0.]).to_bits(), bits);
    }
    for sign in [1., -1.] {
        let expected = 1e-12_f64.atan2(sign);
        assert_eq!(separation(X, [sign, 1e-12, 0.]), expected);
    }
    assert_eq!(separation(X, [0., -0., 0.]), 0.);
}
