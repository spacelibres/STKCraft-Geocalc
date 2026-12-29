//! Exact dyadic controls for SCI-027. Independent distances at t = ±1 s.
use stkcraft_geocalc::{
    state_columns, state_columns_with_axial_derivatives, Aberration, State,
    StateRepresentation as Rep,
};

#[test]
fn axial_distance_and_signed_height_follow_the_displacement() {
    for z in [-8.0_f64, 8.0] {
        for vz in [-2.0, 0.0, 2.0] {
            let state = State {
                position: [0.0, -0.0, z],
                velocity: [-0.0, 0.0, vz],
            };
            let distance = |dt: f64| (z + dt * vz).abs();
            let dr = (distance(1.0) - distance(-1.0)) / 2.0;
            for rep in [
                Rep::RightAscensionDeclination,
                Rep::Latitudinal,
                Rep::Spherical,
                Rep::Planetodetic,
                Rep::Planetographic,
                Rep::Cylindrical,
                Rep::Rectangular,
            ] {
                let c = state_columns_with_axial_derivatives(
                    0.0,
                    state,
                    rep,
                    0.0,
                    Aberration::None,
                    Some([4., 4., 2.]),
                    399,
                )
                .unwrap();
                let expected = match rep {
                    Rep::Cylindrical => [0., vz, 0.],
                    Rep::Rectangular => [0., 0., vz],
                    _ => [0., 0., dr],
                };
                assert_eq!(c.rates, expected, "{rep:?} z={z} vz={vz}");
                assert_eq!(c.distance, 8.);
                assert_eq!(c.speed, vz.abs());
                if matches!(rep, Rep::Planetodetic | Rep::Planetographic) {
                    assert_eq!(c.coordinates[2], 6.);
                }
            }
        }
    }
}

#[test]
fn compatibility_and_derivative_conventions_are_explicit() {
    for vz in [
        -2.,
        2.,
        -0.,
        0.,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MAX,
    ] {
        let s = State {
            position: [0., 0., -1000.],
            velocity: [0., 0., vz],
        };
        let rep = Rep::RightAscensionDeclination;
        let raw = state_columns(12.3, s, rep, 4.5, Aberration::None, None, 399).unwrap();
        let got =
            state_columns_with_axial_derivatives(12.3, s, rep, 4.5, Aberration::None, None, 399)
                .unwrap();
        assert_eq!(raw.rates[2].to_bits(), vz.to_bits());
        assert_eq!(got.rates[2].to_bits(), (-vz).to_bits());
        assert_eq!(
            got,
            stkcraft_geocalc::StateColumns {
                rates: [0., 0., -vz],
                ..raw
            }
        );
    }
    let state = State {
        position: [3., 4., -12.],
        velocity: [1., -2., 0.],
    };
    let rep = Rep::Latitudinal;
    let a = state_columns(0., state, rep, 0., Aberration::None, None, 399).unwrap();
    let b = state_columns_with_axial_derivatives(0., state, rep, 0., Aberration::None, None, 399)
        .unwrap();
    assert_eq!(
        a.numeric_row()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        b.numeric_row()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>()
    );
    for x in [f64::NAN, f64::INFINITY] {
        let bad = State {
            velocity: [x, 0., 0.],
            ..state
        };
        assert!(state_columns_with_axial_derivatives(
            0.,
            bad,
            rep,
            0.,
            Aberration::None,
            None,
            399
        )
        .is_err());
    }
    let overflow = State {
        position: [f64::MAX; 3],
        ..state
    };
    assert!(state_columns_with_axial_derivatives(
        0.,
        overflow,
        Rep::Rectangular,
        0.,
        Aberration::None,
        None,
        399
    )
    .is_err());
}

#[test]
fn axial_altitude_requires_a_surface_or_exterior_point() {
    for shape in [[2.0, 2.0, 4.0], [4.0, 4.0, 2.0], [4.0; 3]] {
        let c = shape[2];
        for sign in [-1.0, 1.0] {
            for rep in [Rep::Planetodetic, Rep::Planetographic] {
                let state = |radius| State {
                    position: [0., -0., sign * radius],
                    velocity: [0., 0., 1.],
                };
                let columns = |r, choice| {
                    state_columns_with_axial_derivatives(
                        0.,
                        state(r),
                        choice,
                        0.,
                        Aberration::None,
                        Some(shape),
                        399,
                    )
                };
                let raw = state_columns(0., state(1.), rep, 0., Aberration::None, Some(shape), 399)
                    .unwrap();
                assert!(raw.coordinates[2] < 0.);
                assert_eq!(raw.rates[2], 1.);
                let interior = columns(1., rep);
                assert!(
                    matches!(interior, Err(stkcraft_geocalc::GeoError::BadSearch(_))),
                    "{rep:?} shape={shape:?} sign={sign} returned {interior:?}"
                );
                // The radius of a nonzero vector has no ellipsoid restriction.
                assert_eq!(columns(1., Rep::Spherical).unwrap().rates[2], sign);
                for radius in [c, c + 1.] {
                    let got = columns(radius, rep).unwrap();
                    assert_eq!(got.coordinates[2], radius - c);
                    assert_eq!(got.rates[2], sign);
                }
            }
        }
    }
}

#[test]
fn transverse_motion_still_has_no_axial_longitude_rate() {
    for z in [-8.0, 0., 8.] {
        let state = State {
            position: [0., 0., z],
            velocity: [1., 0., 2.],
        };
        assert!(state_columns_with_axial_derivatives(
            0.,
            state,
            Rep::RightAscensionDeclination,
            0.,
            Aberration::None,
            None,
            399
        )
        .is_err());
    }
}
