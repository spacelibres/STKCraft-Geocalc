//! Deterministic inverse sine for OSCLTX half chords only.
//! VSEP selects a sum or difference so the argument is at most sqrt(1/2)
//! in exact arithmetic. No host transcendental functions are used here.

#[derive(Clone, Copy)]
struct Pair(f64, f64);

impl Pair {
    // FastTwoSum. All callers supply a leading term larger than the tail.
    fn normalize(head: f64, tail: f64) -> Self {
        let sum = head + tail;
        Self(sum, tail - (sum - head))
    }

    fn mul(self, factor: f64) -> Self {
        let product = self.0 * factor;
        Self::normalize(product, self.0.mul_add(factor, -product) + self.1 * factor)
    }

    fn div(self, divisor: f64) -> Self {
        let quotient = self.0 / divisor;
        let remainder = (-quotient).mul_add(divisor, self.0) + self.1;
        Self::normalize(quotient, remainder / divisor)
    }

    fn add_term(self, term: Self) -> Self {
        let sum = self.0 + term.0;
        let error = term.0 - (sum - self.0);
        Self::normalize(sum, error + (self.1 + term.1))
    }
}

pub(crate) fn evaluate(x: f64) -> f64 {
    if !(0.0..=0.71).contains(&x) {
        return f64::NAN;
    }
    // Below 2^-27 the correction is smaller than half a binary64 ULP.
    if x < 1.0 / 134217728.0 {
        return x;
    }
    let mut term = Pair(x, 0.0);
    let mut sum = term;
    // t_n / t_(n-1) = x^2 (2n-1)^2 / (2n (2n+1)).
    // The ratio is below 0.505, so after 112 steps the remaining
    // series is below 2^-109 times x. This bound concerns truncation only.
    for n in 1..=112 {
        let k = 2 * n;
        term = term
            .mul(x)
            .mul(x)
            .mul(f64::from((k - 1) * (k - 1)))
            .div(f64::from(k * (k + 1)));
        sum = sum.add_term(term);
    }
    sum.0 + sum.1
}

#[test]
fn inverse_sine_midpoint_checks() {
    let cases = include_str!("../../tests/golden/orbit_half_chords.txt");
    assert_eq!(cases.lines().count(), 1045);
    for line in cases.lines() {
        let (x, y) = line.split_at(16);
        let value = f64::from_bits(u64::from_str_radix(x, 16).unwrap());
        assert_eq!(
            evaluate(value).to_bits(),
            u64::from_str_radix(y, 16).unwrap(),
            "{x}"
        );
    }
}
