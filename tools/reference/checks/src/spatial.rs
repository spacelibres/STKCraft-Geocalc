//! Recompute the frozen requests using a local, hash-pinned N0067 library.
use libloading::Library;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    ffi::{c_char, CString},
    path::Path,
};

type S = *const c_char;
type D = *mut f64;
type I = *mut i32;
fn text(s: &str) -> CString {
    CString::new(s).unwrap()
}

pub fn verify(path: &Path) {
    let path = path.canonicalize().unwrap();
    let key = match std::env::consts::OS {
        "windows" => "windows_library_sha256",
        "linux" => "linux_library_sha256",
        other => panic!("no reference for {other}"),
    };
    let hash = format!("{:x}", Sha256::digest(std::fs::read(&path).unwrap()));
    let metadata = include_str!("../../../../docs/reference/native-cross-platform/metadata.json");
    assert!(
        metadata.contains(&format!("\"{key}\": \"{hash}\"")),
        "unexpected CSPICE binary"
    );
    let mut delta = HashMap::new();
    if cfg!(target_os = "linux") {
        for line in include_str!("../../../../tests/golden/spatial_linux_delta.csv").lines() {
            let (n, data) = line.split_once(',').unwrap();
            assert!(delta.insert(n.parse::<usize>().unwrap(), data).is_none());
        }
        assert_eq!(delta.len(), 220);
    }
    // SAFETY: use the N0067 SpiceInt and SpiceBoolean i32 ABI. All arrays
    // are contiguous with the dimensions required by CSPICE. The library
    // outlives its symbols and all calls run serially on this thread.
    unsafe {
        let lib = Library::new(path).unwrap();
        macro_rules! call {
            ($f:ident, ($($ty:ty),*) $(,$v:expr)*) => {
                (lib.get::<unsafe extern "C" fn($($ty),*)>(
                    stringify!($f).as_bytes()
                ).unwrap())($($v),*)
            };
        }
        let failed = lib
            .get::<unsafe extern "C" fn() -> i32>(b"failed_c")
            .unwrap();
        call!(
            erract_c,
            (S, i32, S),
            text("SET").as_ptr(),
            0,
            text("RETURN").as_ptr()
        );
        let load = |p: &str| call!(furnsh_c, (S), text(p).as_ptr());
        load("target/kernels/pck00011.tpc");
        load("tests/golden/dynamic_euler.tf");
        assert_eq!(failed(), 0);
        let mut loaded = "";
        let mut counts = [0; 4];
        for (index, line) in include_str!("../../../../tests/golden/spatial_edges.csv")
            .lines()
            .enumerate()
        {
            let row: Vec<_> = line.split(',').collect();
            let num = |n: usize| row[n].parse::<f64>().unwrap();
            let mut values = Vec::new();
            let mut found = 0;
            let offset = match row[0] {
                "dsk" => {
                    counts[0] += 1;
                    let mut h = 0;
                    let mut seg = [0; 8];
                    let file = text(&format!("tests/golden/dsk/{}.bds", row[1]));
                    call!(dasopr_c, (S, I), file.as_ptr(), &mut h);
                    call!(dlabfs_c, (i32, I, I), h, seg.as_mut_ptr(), &mut found);
                    assert_eq!(found, 1);
                    for _ in 0..num(2) as usize {
                        let mut next = [0; 8];
                        call!(
                            dlafns_c,
                            (i32, I, I, I),
                            h,
                            seg.as_mut_ptr(),
                            next.as_mut_ptr(),
                            &mut found
                        );
                        assert_eq!(found, 1);
                        seg = next;
                    }
                    let mut origin = [num(3), num(4), num(5)];
                    let mut ray = [num(6), num(7), num(8)];
                    let mut plate = 0;
                    let mut point = [0.; 3];
                    call!(
                        dskx02_c,
                        (i32, I, D, D, I, D, I),
                        h,
                        seg.as_mut_ptr(),
                        origin.as_mut_ptr(),
                        ray.as_mut_ptr(),
                        &mut plate,
                        point.as_mut_ptr(),
                        &mut found
                    );
                    if found != 0 {
                        let mut normal = [0.; 3];
                        call!(
                            dskn02_c,
                            (i32, I, i32, D),
                            h,
                            seg.as_mut_ptr(),
                            plate,
                            normal.as_mut_ptr()
                        );
                        values.push(f64::from(plate));
                        values.extend(point);
                        values.extend(normal);
                    }
                    call!(dascls_c, (i32), h);
                    9
                }
                "ck" => {
                    counts[1] += 1;
                    if loaded != row[1] {
                        call!(kclear_c, ());
                        loaded = row[1];
                        if loaded == "cassini" {
                            load("target/kernels/cassini/12289_12294ra.bc")
                        } else {
                            load(&format!("tests/golden/{loaded}.bc"))
                        }
                    }
                    let mut m = [0.; 9];
                    let mut w = [0.; 3];
                    let mut t = 0.;
                    let frame = text("J2000");
                    let av = num(5) == 1.;
                    if av {
                        call!(
                            ckgpav_c,
                            (i32, f64, f64, S, D, D, D, I),
                            num(2) as i32,
                            num(3),
                            num(4),
                            frame.as_ptr(),
                            m.as_mut_ptr(),
                            w.as_mut_ptr(),
                            &mut t,
                            &mut found
                        );
                    } else {
                        call!(
                            ckgp_c,
                            (i32, f64, f64, S, D, D, I),
                            num(2) as i32,
                            num(3),
                            num(4),
                            frame.as_ptr(),
                            m.as_mut_ptr(),
                            &mut t,
                            &mut found
                        );
                    }
                    if found != 0 {
                        values.push(t);
                        values.extend(m);
                        if av {
                            values.extend(w);
                        }
                    }
                    6
                }
                "px" | "sx" => {
                    let a = text(row[1]);
                    let b = text(row[2]);
                    if row[0] == "px" {
                        counts[2] += 1;
                        values.resize(9, 0.);
                        call!(
                            pxform_c,
                            (S, S, f64, D),
                            a.as_ptr(),
                            b.as_ptr(),
                            num(3),
                            values.as_mut_ptr()
                        );
                    } else {
                        counts[3] += 1;
                        values.resize(36, 0.);
                        call!(
                            sxform_c,
                            (S, S, f64, D),
                            a.as_ptr(),
                            b.as_ptr(),
                            num(3),
                            values.as_mut_ptr()
                        );
                    }
                    4
                }
                _ => panic!("unknown case"),
            };
            assert_eq!(failed(), 0, "CSPICE error at {index}");
            let expected: Vec<_> = if let Some(data) = delta.remove(&index) {
                data.split(',').map(|x| x.parse::<f64>().unwrap()).collect()
            } else {
                (offset..row.len()).map(num).collect()
            };
            assert_eq!(values.len(), expected.len(), "row {index}");
            for (j, (a, b)) in values.iter().zip(expected).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "row {index} field {j}");
            }
        }
        assert!(delta.is_empty());
        assert_eq!(counts, [672, 588, 432, 432]);
        call!(kclear_c, ());
        println!("2124 spatial controls passed against {hash}");
    }
}
