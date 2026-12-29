use stkcraft_geocalc::ck::CkKernel;

#[derive(Debug, PartialEq, Eq)]
struct Packed {
    frame: i32,
    clock: u64,
    rotation: [[u64; 3]; 3],
    rate: Option<[u64; 3]>,
}

type Reply = Result<Option<Packed>, String>;

fn read(kernel: &CkKernel, instrument: i32, tick: f64, tol: f64, av: bool, frame: i32) -> Reply {
    let result = if av {
        kernel.ckgpav(instrument, tick, tol, frame)
    } else {
        kernel.ckgp(instrument, tick, tol, frame)
    };
    result.map_err(|e| e.to_string()).map(|hit| {
        hit.map(|p| Packed {
            frame: p.reference_frame,
            clock: p.clock.to_bits(),
            rotation: p.rotation.map(|r| r.map(f64::to_bits)),
            rate: p.angular_velocity.map(|r| r.map(f64::to_bits)),
        })
    })
}

#[test]
fn gap_crossing_cannot_leak_a_rounded_rate_into_an_independent_query() {
    let new = || {
        CkKernel::open("tests/golden/ck6.bc")
            .unwrap()
            .with_checked_quaternions()
    };
    let at = |k: &CkKernel| read(k, -760015, 201., 0., true, 1).unwrap().unwrap();
    let gap = |k: &CkKernel| {
        read(k, -760015, 199.99999999, 0.1, true, 1)
            .unwrap()
            .unwrap()
    };
    let cold = at(&new());
    let native = new();
    let crossed = gap(&native);
    assert_eq!(crossed.clock, 200_f64.to_bits());
    let warm = at(&native);
    assert_eq!(warm.clock, cold.clock);
    assert_eq!(warm.rotation, cold.rotation);
    assert_ne!(warm.rate, cold.rate);
    // Conversion must detach from an already warm sibling. A query in
    // the gap still takes the original in-call path before the next reset.
    let independent = native.clone().with_independent_queries();
    assert_eq!(at(&independent), cold);
    assert_eq!(gap(&independent), crossed);
    assert_eq!(at(&independent), cold);
    assert_eq!(at(&native), warm);
}

// Two synthetic type 1 segments sharing the same instrument and interval.
// The later segment has priority for attitude alone but has no rate.
fn discrete(av: bool) -> Vec<u8> {
    let mut b = vec![0_u8; 4096];
    b[..8].copy_from_slice(b"DAF/CK  ");
    b[88..96].copy_from_slice(b"LTL-IEEE");
    let mut records = Vec::<f64>::new();
    for _ in 0..3 {
        if av {
            records.extend([0., 1., 0., 0., 0., 1., 0.]);
        } else {
            records.extend([1., 0., 0., 0.]);
        }
    }
    records.extend([4., 6., 8., 3.]);
    let last = 384 + records.len() as i32;
    for (p, x) in [
        (8, 2),
        (12, 6),
        (76, 2),
        (80, 2),
        (84, last + 1),
        (1064, -901),
        (1068, 1),
        (1072, 1),
        (1076, i32::from(av)),
        (1080, 385),
        (1084, last),
    ] {
        b[p..p + 4].copy_from_slice(&x.to_le_bytes());
    }
    for (p, v) in [(1040, 1.), (1048, 4.), (1056, 8.)].into_iter().chain(
        records
            .into_iter()
            .enumerate()
            .map(|(i, v)| (3072 + 8 * i, v)),
    ) {
        b[p..p + 8].copy_from_slice(&v.to_le_bytes());
    }
    b
}

#[test]
fn angular_velocity_search_cannot_change_independent_segment_priority() {
    let new = || CkKernel::from_buffers(vec![discrete(true), discrete(false)]).unwrap();
    let at = |k: &CkKernel, av| read(k, -901, 6., 0., av, 1).unwrap().unwrap();
    let native = new();
    let first = at(&new(), false);
    let rate = at(&native, true);
    assert_eq!(at(&native, false).rotation, rate.rotation);
    assert_ne!(first.rotation, rate.rotation);
    let independent = new().with_independent_queries();
    assert_eq!(at(&independent, true), rate);
    assert_eq!(at(&independent, false), first);
    assert_eq!(at(&independent, true), rate);
    assert!(read(&independent, -901, 5., 0., false, 1)
        .unwrap()
        .is_none());
    assert!(read(&independent, -901, f64::NAN, 0., true, 1).is_err());
    assert_eq!(at(&independent, false), first);
}

#[test]
fn independent_reads_match_when_all_six_types_are_reversed() {
    let a = "tests/golden/ck_types_a.bc";
    let b = "tests/golden/ck_types_b.bc";
    let types = include_str!("golden/ck_ticks.csv");
    let mut total = 0;
    let mut changed = Vec::new();
    for (paths, label, csv) in [
        (vec![a, b], Some("ab"), types),
        (vec![b, a], Some("ba"), types),
        (
            vec!["tests/golden/ck4.bc"],
            None,
            include_str!("golden/ck4.csv"),
        ),
        (
            vec!["tests/golden/ck5.bc"],
            None,
            include_str!("golden/ck5.csv"),
        ),
        (
            vec!["tests/golden/ck6.bc"],
            None,
            include_str!("golden/ck6.csv"),
        ),
    ] {
        let native = CkKernel::open_all(&paths).unwrap();
        let first = native.clone().with_independent_queries();
        let mut differences = 0;
        let other =
            CkKernel::from_buffers(paths.iter().map(|p| std::fs::read(p).unwrap()).collect())
                .unwrap()
                .with_rescaled_quaternions()
                .with_independent_queries();
        let mut replies = Vec::new();
        for row in csv.lines().skip(1) {
            let mut fields = row.split(',');
            if let Some(tag) = label {
                if fields.next() != Some(tag) {
                    continue;
                }
            }
            let i = fields.next().unwrap().parse().unwrap();
            let t = fields.next().unwrap().parse().unwrap();
            let tol = fields.next().unwrap().parse().unwrap();
            let av = fields.next() == Some("1");
            let frame = fields.next().unwrap().parse().unwrap();
            let reply = read(&first, i, t, tol, av, frame);
            let previous = read(&native, i, t, tol, av, frame);
            if previous != reply {
                differences += 1;
                // Independently re-open every disagreement. Preserve the
                // native expectations in their original ordered tests.
                let cold = CkKernel::open_all(&paths).unwrap();
                assert_eq!(read(&cold, i, t, tol, av, frame), reply);
            }
            replies.push(((i, t, tol, av, frame), reply));
        }
        total += replies.len();
        changed.push(differences);
        for ((i, t, tol, av, frame), expected) in replies.into_iter().rev() {
            assert_eq!(
                read(&other, i, t, tol, av, frame),
                expected,
                "{i} {t} {tol} {av} {frame}"
            );
        }
    }
    assert_eq!(total, 60_198);
    assert_eq!(changed, [7, 76, 0, 0, 192]);
}

#[test]
fn multiple_threads_can_reuse_an_independent_reader() {
    let new = || {
        CkKernel::open("tests/golden/ck6.bc")
            .unwrap()
            .with_checked_quaternions()
    };
    let independent = new().with_independent_queries();
    let cases = [(199.99999999, 0.1), (201., 0.), (190., 0.), (201., 1000.)];
    let expected = cases.map(|(t, tol)| read(&new(), -760015, t, tol, true, 1));
    std::thread::scope(|scope| {
        for offset in 0..cases.len() {
            let kernel = &independent;
            let reference = &expected;
            scope.spawn(move || {
                for j in 0..32 {
                    let i = (j + offset) % cases.len();
                    let (t, tol) = cases[i];
                    assert_eq!(read(kernel, -760015, t, tol, true, 1), reference[i]);
                }
            });
        }
    });
}
