//! Process-wide scalar operations for OSCLTX. Keep native calls intact.

/// Select portable OSCLTX math by setting STKCRAFT_ORBIT_MATH=portable
/// before the first profile query or orbital evaluation.
pub fn orbit_math_profile() -> &'static str {
    static PROFILE: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
    PROFILE.get_or_init(|| {
        if std::env::var("STKCRAFT_ORBIT_MATH").as_deref() == Ok("portable") {
            "portable"
        } else {
            "native"
        }
    })
}

macro_rules! scalar {
    ($name:ident) => {
        pub(crate) fn $name(x: f64) -> f64 {
            if orbit_math_profile() == "portable" {
                libm::$name(x)
            } else {
                x.$name()
            }
        }
    };
}
use crate::orbit_pair::Pair;
use std::f64::consts::PI;

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    if orbit_math_profile() == "portable" {
        portable_atan2(y, x)
    } else {
        y.atan2(x)
    }
}

// Reduce the first octant about zero or pi/4. Retain the quotient
// residual before evaluating the alternating arctangent series.
pub(crate) fn portable_atan2(y: f64, x: f64) -> f64 {
    if !x.is_finite() || !y.is_finite() || x == 0. || y == 0. {
        return libm::atan2(y, x);
    }
    let pi = Pair(PI, 1.2246467991473532e-16);
    let swap = y.abs() > x.abs();
    let (a, b) = if swap {
        (x.abs(), y.abs())
    } else {
        (y.abs(), x.abs())
    };
    let ratio = a / b;
    let mut angle = if ratio < 1.0 / 268435456.0 {
        Pair(ratio, 0.)
    } else {
        // Exact power-of-two scaling keeps the sum and residual normal.
        let shift = -libm::ilogb(b);
        let a = libm::scalbn(a, shift);
        let b = libm::scalbn(b, shift);
        let reduce = ratio > 0.5;
        let r = if reduce {
            let denom = Pair::normalize(b, a);
            let q = (b - a) / denom.0;
            let rest = (-q).mul_add(denom.0, b - a) - q * denom.1;
            Pair::normalize(q, rest / denom.0)
        } else {
            Pair(a, 0.).div(b)
        };
        let mut power = r;
        let mut sum = r;
        for k in 1..=56 {
            for factor in [r, r] {
                let p = power.mul(factor.0);
                power = Pair::normalize(p.0, p.1 + power.0 * factor.1);
            }
            let denom = if k % 2 == 1 { -(2 * k + 1) } else { 2 * k + 1 };
            sum = sum.add_term(power.div(f64::from(denom)));
        }
        if reduce {
            pi.mul(0.25).add_term(sum.mul(-1.))
        } else {
            sum
        }
    };
    if swap {
        angle = pi.mul(0.5).add_term(angle.mul(-1.));
    }
    if x < 0. {
        angle = pi.add_term(angle.mul(-1.));
    }
    (angle.0 + angle.1).copysign(y)
}

scalar!(sin);
scalar!(cos);
scalar!(tan);

// Store ln(2) as two non-overlapping components for range reduction.
const LN2: Pair = Pair(std::f64::consts::LN_2, 2.3190468138462996e-17);

impl Pair {
    fn plus(self, other: Self) -> Self {
        if self.0.abs() >= other.0.abs() {
            self.add_term(other)
        } else {
            other.add_term(self)
        }
    }
    fn times(self, rhs: Self) -> Self {
        let p = self.mul(rhs.0);
        Self::normalize(p.0, p.1 + self.0 * rhs.1)
    }
    fn value(self) -> f64 {
        self.0 + self.1
    }
}

// log(m) = 2 atanh((m-1)/(m+1)). Centering at one keeps the
// magnitude of the series argument below 0.172.
fn log_pair(x: f64) -> Pair {
    let mut k = libm::ilogb(x);
    let mut m = libm::scalbn(x, -k);
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        k += 1;
    }
    let denominator = Pair(m, 0.).plus(Pair(1., 0.));
    let t = (m - 1.) / denominator.0;
    let tail = ((-t).mul_add(denominator.0, m - 1.) - t * denominator.1) / denominator.0;
    let r = Pair::normalize(t, tail);
    let r2 = r.times(r);
    let mut term = r;
    let mut sum = r;
    for i in 1..=24 {
        term = term.times(r2);
        sum = sum.plus(term.div(f64::from(2 * i + 1)));
    }
    LN2.mul(f64::from(k)).plus(sum.mul(2.))
}

fn exp_pair(x: Pair, scale: i32) -> Pair {
    let k = (x.0 / std::f64::consts::LN_2).round() as i32;
    let r = x.plus(LN2.mul(-f64::from(k)));
    let mut term = Pair(1., 0.);
    let mut sum = term;
    for i in 1..=28 {
        term = term.times(r).div(f64::from(i));
        sum = sum.plus(term);
    }
    Pair(
        libm::scalbn(sum.0, k + scale),
        libm::scalbn(sum.1, k + scale),
    )
}

fn portable_pow(x: f64, y: f64) -> f64 {
    if !(x > 0. && x.is_finite()) {
        return libm::pow(x, y);
    }
    // Around one, 1 + 3d/2 can be an exact rounding midpoint.
    // The positive quadratic term resolves it. For |d| <= 2^-28,
    // the remaining correction is strictly below a quarter ULP.
    let d = x - 1.;
    if y == 1.5 && d.abs() <= 1. / 268435456. {
        let linear = 1.5 * d;
        let rounded = 1. + linear;
        let residual = linear - (rounded - 1.);
        let next = f64::from_bits(rounded.to_bits() + 1);
        if residual == (next - rounded) * 0.5 {
            return next;
        }
        return rounded;
    }
    let z = log_pair(x).mul(y);
    if z.0.abs() > 700. {
        return libm::pow(x, y);
    }
    exp_pair(z, 0).value()
}
fn portable_sinh(x: f64) -> f64 {
    let a = x.abs();
    if a < 1.0 / 134217728.0 {
        return x;
    }
    if !a.is_finite() || a > 710. {
        return libm::sinh(x);
    }
    let positive = exp_pair(Pair(a, 0.), -1);
    let result = if a > 40. {
        positive
    } else {
        positive.plus(exp_pair(Pair(-a, 0.), -1).mul(-1.))
    };
    result.value().copysign(x)
}
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    if orbit_math_profile() == "portable" {
        portable_pow(x, y)
    } else {
        x.powf(y)
    }
}
pub(crate) fn ln(x: f64) -> f64 {
    if orbit_math_profile() == "native" {
        x.ln()
    } else if x > 0. && x.is_finite() {
        log_pair(x).value()
    } else {
        libm::log(x)
    }
}
pub(crate) fn sinh(x: f64) -> f64 {
    if orbit_math_profile() == "portable" {
        portable_sinh(x)
    } else {
        x.sinh()
    }
}

#[test]
fn scalar_rounding_controls() {
    let mut diff = Vec::new();
    let controls = include_str!("../../tests/golden/orbit_math.txt");
    assert_eq!(controls.lines().count(), 705);
    for line in controls.lines() {
        let (name, bits) = line.split_once(',').unwrap();
        let read = |i: usize| f64::from_bits(u64::from_str_radix(&bits[i..i + 16], 16).unwrap());
        let (a, b, expected) = (read(0), read(16), read(32));
        let actual = match name {
            "atan2" => portable_atan2(a, b),
            "pow" => portable_pow(a, b),
            "log" => log_pair(a).value(),
            "sinh" => portable_sinh(a),
            _ => panic!("bad fixture"),
        };
        if actual.to_bits() != expected.to_bits() {
            diff.push(format!(
                "{name} {a:?} {b:?}: {actual:?} expected {expected:?}"
            ));
        }
    }
    assert!(
        diff.is_empty(),
        "{} differences\n{}",
        diff.len(),
        diff.join("\n")
    );
}
