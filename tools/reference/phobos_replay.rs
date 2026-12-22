//! Run with rustc against a built GeoCalc rlib. See REVIEW-035.md.
use stkcraft_geocalc::DskKernel;
fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("supply the pinned Phobos DSK");
    let k = DskKernel::open(path).unwrap();
    let seg = &k.segments()[0];
    let mut hits = 0;
    let mut rows = include_str!("../../docs/science/phobos-n0067.csv").lines();
    for axis in 0..3 {
        for sign in [-1., 1.] {
            for j in -16..=16 {
                let mut o = [0.; 3];
                o[axis] = sign * 40.;
                o[(axis + 1) % 3] = f64::from(j);
                let mut d = [0.; 3];
                d[axis] = -sign;
                let (found, plate, p, n) = match seg.ray_intercept(o, d).unwrap() {
                    Some((id, x)) => {
                        hits += 1;
                        (1, id, x, seg.plate_normal(id).unwrap())
                    }
                    None => (0, 0, [0.; 3], [0.; 3]),
                };
                let actual = format!(
                    "{axis},{sign},{j},{found},{plate},{},{}",
                    p.map(|x| format!("{:016x}", x.to_bits())).join(","),
                    n.map(|x| format!("{:016x}", x.to_bits())).join(",")
                );
                assert_eq!(rows.next(), Some(actual.as_str()));
            }
        }
    }
    assert!(rows.next().is_none());
    assert_eq!(hits, 136);
    println!("198 Phobos cases passed including 62 misses");
}
