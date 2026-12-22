//! Stress copies of frozen CK fixtures. Never alter the original kernels.
use std::fs;
use stkcraft_geocalc::ck::CkKernel;

#[test]
fn ck_scale_public_boundaries() {
    let root = std::env::temp_dir().join(format!("geocalc-scale-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("scale.bc");
    let mut counts = [0; 3];
    let mut controls = include_str!("../docs/science/ck-scale-before.csv").lines();
    for (k, (file, id, offset, tick)) in [
        ("ck_types_a", -100011, 11296, 100.25),
        ("ck_types_a", -200011, 51848, 100.25),
        ("ck_types_a", -300011, 116200, 100.25),
        ("ck4", -740000, 3112, 0.),
        ("ck5", -750000, 3072, 100.),
        ("ck6", -760000, 3072, 100.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut buf = fs::read(format!("tests/golden/{file}.bc")).unwrap();
        for e in [
            -1074, -1022, -540, -538, -537, -520, -511, 0, 510, 511, 512, 1023,
        ] {
            let a = if e == -1074 {
                f64::from_bits(1)
            } else {
                2f64.powi(e)
            };
            let mut pos = offset;
            for (val, n) in
                [a, -a, a, -a]
                    .into_iter()
                    .zip(if k == 3 { [1, 2, 4, 3] } else { [1; 4] })
            {
                buf[pos..pos + n * 8].fill(0);
                buf[pos..pos + 8].copy_from_slice(&val.to_le_bytes());
                pos += n * 8;
            }
            fs::write(&path, &buf).unwrap();
            let kernel = CkKernel::open(&path).unwrap();
            let native = kernel.ckgp(id, tick, 0., 1);
            let row: Vec<_> = controls.next().unwrap().split(',').collect();
            assert_eq!(row.len(), 15);
            assert_eq!(row[0], (k + 1).to_string());
            assert_eq!(row[1], e.to_string());
            if row[4] == "1" {
                assert!(native.is_err());
            } else {
                assert_eq!(row[5], "1");
                let p = native.as_ref().unwrap().as_ref().unwrap();
                for (x, bits) in p.rotation.iter().flatten().zip(&row[6..]) {
                    let expected = u64::from_str_radix(bits, 16).unwrap();
                    assert_eq!(x.to_bits(), expected, "type {} exponent {e}", k + 1);
                }
            }
            if k == 2 && matches!(e, -537 | -520 | 512 | 1023) {
                assert!(
                    matches!(
                        native,
                        Err(stkcraft_geocalc::GeoError::BadSearch("SPICE(NOTAROTATION)"))
                    ),
                    "{e}: {native:?}"
                );
            }
            if k >= 4 && e == 1023 {
                assert!(matches!(
                    native,
                    Err(stkcraft_geocalc::GeoError::BadSearch("SPICE(DIVIDEBYZERO)"))
                ));
            }
            let expected = [[0., 0., 1.], [-1., 0., 0.], [0., -1., 0.]];
            let ok = match k {
                0..=2 => matches!(e, -511 | 0 | 510),
                3 => e != 1023,
                _ => !matches!(e, -1074 | 1023),
            };
            if ok {
                assert_eq!(
                    native.as_ref().unwrap().as_ref().unwrap().rotation,
                    expected
                );
            }
            #[cfg(feature = "mcp")]
            check_probe(&path, id, tick, matches!(e, -511 | 0 | 510));
            let safe = kernel.with_checked_quaternions().ckgp(id, tick, 0., 1);
            if matches!(e, -511 | 0 | 510) {
                assert_eq!(safe.unwrap().unwrap().rotation, expected);
            } else {
                assert!(safe.is_err(), "type={} e={e} {safe:?}", k + 1);
            }
            match native {
                Err(_) => counts[0] += 1,
                Ok(Some(p)) if !p.rotation.iter().flatten().all(|x| x.is_finite()) => {
                    counts[1] += 1
                }
                Ok(Some(p)) if p.rotation != expected => counts[2] += 1,
                Ok(Some(_)) => {}
                _ => panic!("unexpected miss"),
            }
        }
    }
    assert!(controls.next().is_none());
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
    assert_eq!(counts, [6, 10, 16]);
}
#[cfg(feature = "mcp")]
fn check_probe(path: &std::path::Path, id: i32, tick: f64, accepted: bool) {
    use serde_json::{json, Value};
    let mut server = stkcraft_geocalc::mcp::Server::default();
    let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
 "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}},
 "name":"ck_pointing_probe","arguments":{"ck":path,"instrument":id,"ticks":tick,"tolerance_ticks":0,"angular_velocity":false}}});
    let result: Value =
        serde_json::from_str(&server.handle_message(&request.to_string()).unwrap()).unwrap();
    assert_eq!(result["result"]["isError"], !accepted, "{result}");
    if accepted {
        assert_eq!(
            result["result"]["structuredContent"]["values"]["found"],
            true
        );
    } else {
        assert!(result["result"].get("structuredContent").is_none());
    }
}
