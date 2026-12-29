//! Shared scalar-first NAIF Q2M operation order. CK and TKFRAME have
//! different normalization steps before the same product expansion.
use super::frame::Mat3;

pub(crate) fn norm4(q: [f64; 4]) -> f64 {
    let maximum = q.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    if maximum == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for value in q {
        let scaled = value / maximum;
        sum += scaled * scaled;
    }
    maximum * sum.sqrt()
}

// Keep even the zero and nonfinite branches of the original N0067
// comparison path. The checked CK policies validate before entry.
pub(crate) fn q2m(q: [f64; 4]) -> Mat3 {
    let (mut a, mut b, mut c) = (q[0] * q[1], q[0] * q[2], q[0] * q[3]);
    let (mut d, mut e, mut f) = (q[1] * q[2], q[1] * q[3], q[2] * q[3]);
    let (mut x, mut y, mut z) = (q[1] * q[1], q[2] * q[2], q[3] * q[3]);
    let sum = q[0] * q[0] + x + y + z;
    if sum != 1.0 && sum != 0.0 {
        let scale = 1.0 / sum;
        a *= scale;
        b *= scale;
        c *= scale;
        d *= scale;
        e *= scale;
        f *= scale;
        x *= scale;
        y *= scale;
        z *= scale;
    }
    [
        [1.0 - (y + z) * 2.0, (d - c) * 2.0, (e + b) * 2.0],
        [(d + c) * 2.0, 1.0 - (x + z) * 2.0, (f - a) * 2.0],
        [(e - b) * 2.0, (f + a) * 2.0, 1.0 - (x + y) * 2.0],
    ]
}
