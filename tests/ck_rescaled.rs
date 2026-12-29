//! Exact stress families for the scale-aware CK reader. Source bytes are
//! copied in memory. The baseline N0067 fields stay in ck_scale.rs.
use stkcraft_geocalc::ck::CkKernel;

const CASES: [(&str, i32, usize, f64); 6] = [
    ("ck_types_a", -100011, 11296, 100.25),
    ("ck_types_a", -200011, 51848, 100.25),
    ("ck_types_a", -300011, 116200, 100.25),
    ("ck4", -740000, 3112, 0.),
    ("ck5", -750000, 3072, 100.),
    ("ck6", -760000, 3072, 100.),
];
const ROT: [[f64; 3]; 3] = [[0., 0., 1.], [-1., 0., 0.], [0., -1., 0.]];

fn image(case: usize, q: [f64; 4]) -> Vec<u8> {
    let (file, _, mut start, _) = CASES[case];
    let mut data = std::fs::read(format!("tests/golden/{file}.bc")).unwrap();
    for (x, words) in q
        .into_iter()
        .zip(if case == 3 { [1, 2, 4, 3] } else { [1; 4] })
    {
        data[start..start + 8 * words].fill(0);
        data[start..start + 8].copy_from_slice(&x.to_le_bytes());
        start += 8 * words;
    }
    data
}

fn signed(a: f64) -> [f64; 4] {
    [a, -a, a, -a]
}

#[test]
fn extreme_magnitudes_keep_sign_invariance_without_automatic_fallback() {
    let (_, id, _, tick) = CASES[0];
    for t in [f64::MAX, -f64::MAX, f64::from_bits(1), -f64::from_bits(1)] {
        let checked = CkKernel::from_bytes(image(0, signed(t)))
            .unwrap()
            .with_checked_quaternions();
        assert!(checked.ckgp(id, tick, 0., 1).is_err());
        let scaled = checked.with_rescaled_quaternions();
        assert_eq!(scaled.ckgp(id, tick, 0., 1).unwrap().unwrap().rotation, ROT);
        assert!(scaled.ckgp(id, 0., 0., 1).unwrap().is_none());
        assert!(scaled
            .with_checked_quaternions()
            .ckgp(id, tick, 0., 1)
            .is_err());
    }
}

#[cfg(feature = "mcp")]
#[test]
fn local_probe_names_its_policy_and_keeps_the_conservative_default() {
    use serde_json::{json, Value};
    let (_, id, _, tick) = CASES[0];
    let root = std::env::temp_dir().join(format!("geocalc-proof-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("extreme.bc");
    std::fs::write(&path, image(0, signed(f64::MAX))).unwrap();
    let mut server = stkcraft_geocalc::mcp::Server::default();
    let mut probe = |policy: Option<Value>, t: f64| {
        let mut args = json!({"ck":path,"instrument":id,"ticks":t,"tolerance_ticks":0,"angular_velocity":false});
        if let Some(value) = policy {
            args["quaternion_policy"] = value;
        }
        let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
            "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}},
            "name":"ck_pointing_probe","arguments":args}});
        serde_json::from_str::<Value>(&server.handle_message(&request.to_string()).unwrap())
            .unwrap()
    };
    for mode in [None, Some(json!("checked"))] {
        assert_eq!(probe(mode, tick)["result"]["isError"], true);
    }
    for invalid in [json!("native"), json!(""), Value::Null, json!(true)] {
        assert_eq!(probe(Some(invalid), tick)["error"]["code"], -32602);
    }
    let good = probe(Some(json!("rescaled")), tick);
    let result = &good["result"]["structuredContent"];
    assert_eq!(result["quaternion_policy"], "rescaled");
    assert_eq!(result["query_history"], "independent");
    assert_eq!(result["evidence"]["certified"], false);
    assert_eq!(result["values"]["rotation"], json!(ROT));
    assert_eq!(result["binary64"]["rotation"][0][2], "3ff0000000000000");
    let miss = probe(Some(json!("rescaled")), 0.);
    assert_eq!(
        miss["result"]["structuredContent"]["values"],
        json!({"found":false})
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn scale_recovery_matches_the_exact_signed_family() {
    let mut failed = Vec::new();
    for (k, (_, id, _, tick)) in CASES.into_iter().enumerate() {
        for e in [
            -1074, -1022, -540, -538, -537, -520, -511, 0, 510, 511, 512, 1023,
        ] {
            let a = if e == -1074 {
                f64::from_bits(1)
            } else {
                2f64.powi(e)
            };
            let reader = CkKernel::from_bytes(image(k, signed(a)))
                .unwrap()
                .with_rescaled_quaternions();
            let result = reader.ckgp(id, tick, 0., 1);
            if !matches!(&result,Ok(Some(p)) if p.clock==tick && p.reference_frame==1 &&
                 p.angular_velocity.is_none() && p.rotation==ROT)
            {
                failed.push((k + 1, e));
                eprintln!("type={} e={e} {result:?}", k + 1);
            }
        }
    }
    assert!(failed.is_empty(), "{} failures {failed:?}", failed.len());
}

#[test]
fn invalid_pointing_never_becomes_a_rotation_or_a_miss() {
    for (k, (_, id, _, tick)) in CASES.into_iter().enumerate() {
        for q in [
            [0.; 4],
            [-0.; 4],
            [1., f64::NAN, 0., 0.],
            [1., 0., f64::INFINITY, 0.],
        ] {
            let reader = CkKernel::from_bytes(image(k, q))
                .unwrap()
                .with_rescaled_quaternions();
            assert!(
                reader.ckgp(id, tick, 0., 1).is_err(),
                "type={} q={q:?}",
                k + 1
            );
        }
    }
}
