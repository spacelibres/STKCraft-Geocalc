//! Offline independent checks. Never linked into the GeoCalc library.
use astro_float_num::{BigFloat as Float, Consts, Radix, RoundingMode::ToEven};

fn scalars(precision: usize) {
    let p = precision;
    let mut cache = Consts::new().unwrap();
    let pi = cache.pi(p, ToEven);
    // Normalize subnormals before conversion and undo the exact binary shift.
    let big = |v: f64| {
        if v.is_subnormal() {
            Float::from_f64(v * 2f64.powi(64), p).div(&Float::from_f64(2f64.powi(64), p), p, ToEven)
        } else {
            Float::from_f64(v, p)
        }
    };
    let controls = include_str!("../../../../tests/golden/orbit_math.txt");
    assert_eq!(controls.lines().count(), 705);
    for (i, line) in controls.lines().enumerate() {
        let (name, hex) = line.split_once(',').unwrap();
        let value = |n: usize| f64::from_bits(u64::from_str_radix(&hex[n..n + 16], 16).unwrap());
        let (a, b) = (value(0), value(16));
        let result = match name {
            "atan2" => {
                let angle = if a == 0. {
                    big(0.)
                } else if b == 0. {
                    pi.div(&big(2.), p, ToEven)
                } else {
                    big(a.abs())
                        .div(&big(b.abs()), p, ToEven)
                        .atan(p, ToEven, &mut cache)
                };
                if b.is_sign_negative() {
                    pi.sub(&angle, p, ToEven)
                } else {
                    angle
                }
            }
            "log" => big(a).ln(p, ToEven, &mut cache),
            "pow" => big(a).pow(&big(b), p, ToEven, &mut cache),
            "sinh" => big(a).sinh(p, ToEven, &mut cache),
            _ => panic!("unknown scalar"),
        };
        let rounded = result
            .format(Radix::Dec, ToEven, &mut cache)
            .unwrap()
            .parse::<f64>()
            .unwrap();
        let rounded = if name == "atan2" {
            rounded.copysign(a)
        } else {
            rounded
        };
        assert_eq!(
            rounded.to_bits(),
            value(32).to_bits(),
            "row {i} {name}({a},{b}) got {rounded} expected {}",
            value(32)
        );
    }
    println!("705 scalar controls passed at {precision} bits");
}
mod spatial;
fn main() {
    if let Some(path) = std::env::args_os().nth(1) {
        spatial::verify(std::path::Path::new(&path));
    }
    for p in [384, 512] {
        scalars(p);
    }
}
