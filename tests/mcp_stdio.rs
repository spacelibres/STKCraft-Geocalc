#![cfg(feature = "mcp")]
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
fn run(lines: &[String]) -> Vec<Value> {
    run_in_mode(lines, false)
}
fn run_in_mode(lines: &[String], web: bool) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_stkcraft-geocalc-mcp"))
        .env("STKCRAFT_WEB_FULL_OUTPUT", if web { "1" } else { "0" })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for line in lines {
        writeln!(input, "{line}").unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn init() -> String {
    json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"native-test","version":"1"}}}).to_string()
}
#[test]
fn mcp_stdio_initialize_discovery_and_notification_silence() {
    let response = run(&[
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}).to_string(),
        json!({"jsonrpc":"2.0","id":3,"method":"ping"}).to_string(),
    ]);
    assert_eq!(response.len(), 3);
    assert_eq!(response[0]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(response[1]["result"]["tools"].as_array().unwrap().len(), 30);
    let probe = response[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "ck_pointing_probe")
        .unwrap();
    let schema = &probe["inputSchema"];
    let policy = &schema["properties"]["quaternion_policy"];
    assert_eq!(policy["enum"], json!(["checked", "rescaled"]));
    assert_eq!(policy["default"], "checked");
    let required = schema["required"].as_array().unwrap();
    assert_eq!(required.len(), 5);
    assert!(!required.iter().any(|k| k == "quaternion_policy"));
    assert_eq!(schema["additionalProperties"], false);
    assert!(response[2].get("result").is_some());
}
#[test]
fn mcp_stdio_rejects_bad_requests_and_unknown_tools() {
    let response=run(&["not-json".into(),init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"run_shell","arguments":{}}}).to_string()]);
    assert_eq!(response[0]["error"]["code"], -32700);
    assert_eq!(response[2]["error"]["code"], -32602);
}
fn kernels() -> Value {
    json!({"spk":[format!("{}/target/kernels/de442s.bsp",env!("CARGO_MANIFEST_DIR"))],"pck":[format!("{}/target/kernels/pck00011.tpc",env!("CARGO_MANIFEST_DIR"))]})
}

#[test]
fn mcp_ray_stellar_windows_match_native() {
    let root = env!("CARGO_MANIFEST_DIR");
    let context = json!({"spk":[format!("{root}/target/kernels/cassini/200128RU_SCPSE_12280_12328.bsp"),format!("{root}/target/kernels/de442.bsp")],
        "pck":[format!("{root}/target/kernels/cassini/pck00010.tpc"),format!("{root}/target/kernels/cassini/enceladus_ssd_250728_v2.tpc")],
        "fk":[format!("{root}/target/kernels/cassini/cas_v44.tf")],"ck":[format!("{root}/target/kernels/cassini/12289_12294ra.bc")],
        "lsk":format!("{root}/target/kernels/naif0012.tls"),"sclk":[{"spacecraft_id":-82,"path":format!("{root}/target/kernels/cassini/cas00172.tsc")}],
        "ik":format!("{root}/target/kernels/cassini/cas_iss_v10.ti"),"instrument_id":-82360});
    let requests: Vec<_> = ["S", "XS", "LT", "", " "].iter().enumerate().map(|(i, correction)|
        json!({"jsonrpc":"2.0","id":i+2,"method":"tools/call","params":{"name":"gf_ray_in_fov_search","arguments":{
            "kernels":context,"observer":-82,"correction":correction,"reference_frame":"J2000",
            "x":-0.8695336349509377,"y":-0.4623392348503029,"z":-0.17364817766693033,
            "confinement":[{"start":403902000.0,"end":403906000.0}],"step_seconds":60.0}}}).to_string()).collect();
    let result = run(&[
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        requests[0].clone(),
        requests[1].clone(),
        requests[2].clone(),
        requests[3].clone(),
        requests[4].clone(),
    ]);
    let expected = [
        [403905461.83247435_f64, 403905725.3333049, 263.5008305311203],
        [403905462.5044329_f64, 403905718.7920408, 256.2876079082489],
    ];
    for (result, expected) in result[1..3].iter().zip(expected) {
        assert_eq!(result["result"]["isError"], false, "{result}");
        let rows = result["result"]["structuredContent"]["rows"]
            .as_array()
            .unwrap();
        assert_eq!(rows.len(), 1, "{result}");
        for (actual, expected) in rows[0].as_array().unwrap().iter().zip(expected) {
            assert_eq!(actual.as_f64().unwrap().to_bits(), expected.to_bits());
        }
    }
    assert_eq!(result[3]["result"]["isError"], true, "{}", result[3]);
    assert!(result[3].to_string().contains("SPICE(INVALIDOPTION)"));
    assert_eq!(result[4]["result"]["isError"], true, "{}", result[4]);
    assert!(result[4].to_string().contains("SPICE(EMPTYSTRING)"));
    assert_eq!(result[5]["result"]["isError"], true, "{}", result[5]);
    assert!(result[5].to_string().contains("SPICE(INVALIDOPTION)"));
}

#[test]
fn mcp_angular_size_limb_reports_both_extents_in_requested_frame() {
    let root = env!("CARGO_MANIFEST_DIR");
    let context = json!({"spk":[format!("{root}/target/kernels/de442.bsp")],"pck":[format!("{root}/target/kernels/pck00011.tpc"),format!("{root}/target/kernels/earth_1962_260806_2126_combined.bpc")]});
    let result=run(&[init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"angular_size","arguments":{"kernels":context,"target":399,"observer":301,"epoch_et":0.0,"correction":"NONE","method":"LIMB_EXTENTS","target_frame":"ITRF93"}}}).to_string(),json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":context,"calculator":"size","queries":["301,399,0,NONE,LIMB_EXTENTS,ITRF93"]}}}).to_string(),json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"angular_size","arguments":{"kernels":context,"target":399,"observer":301,"epoch_et":0.0}}}).to_string()]);
    let data = &result[1]["result"]["structuredContent"];
    assert_eq!(
        data["columns"],
        json!([
            "observer",
            "target",
            "epoch_et",
            "correction",
            "min_angular_size_rad",
            "min_angular_size_deg",
            "max_angular_size_deg"
        ]),
        "{:?}",
        result[1]
    );
    let row = data["rows"][0].as_array().unwrap();
    assert_eq!(format!("{:.8}", row[5].as_f64().unwrap()), "1.81029134");
    assert_eq!(format!("{:.8}", row[6].as_f64().unwrap()), "1.81616018");
    let raw = &result[2]["result"]["structuredContent"];
    assert_eq!(raw["columns"], data["columns"]);
    assert_eq!(raw["rows"], data["rows"]);
    assert_eq!(
        result[3]["result"]["structuredContent"]["columns"],
        json!([
            "observer",
            "target",
            "epoch_et",
            "correction",
            "angular_size_rad",
            "angular_size_deg"
        ])
    );
}
#[test]
fn mcp_state_and_gf_preserve_native_backend_bits() {
    let state=json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"state_vector","arguments":{"kernels":kernels(),"target":301,"observer":399,"epoch_et":0.0,"correction":"CN+S"}}}).to_string();
    let gf=json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gf_distance_search","arguments":{"kernels":kernels(),"target":301,"observer":399,"confinement":[{"start":0.0,"end":4000000.0}],"step_seconds":3600.0,"relation":"RANGE","reference":380000.0,"upper":400000.0}}}).to_string();
    let result = run(&[
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        state,
        gf,
    ]);
    assert_eq!(result[1]["result"]["isError"], false, "{}", result[1]);
    assert_eq!(result[2]["result"]["isError"], false, "{}", result[2]);
    let dir = std::path::Path::new(env!("CARGO_BIN_EXE_wgc_geometry"))
        .parent()
        .unwrap();
    let mut command =
        Command::new(dir.join(format!("wgc_geometry{}", std::env::consts::EXE_SUFFIX)));
    command
        .arg("state")
        .env("STKCRAFT_SPK", kernels()["spk"][0].as_str().unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    writeln!(child.stdin.take().unwrap(), "301,399,0.0,CN+S").unwrap();
    let out = child.wait_with_output().unwrap();
    let raw = String::from_utf8(out.stdout).unwrap();
    assert_eq!(result[1]["result"]["structuredContent"]["rawCsv"], raw);
    let row = result[1]["result"]["structuredContent"]["rows"][0]
        .as_array()
        .unwrap();
    let tokens: Vec<_> = raw.trim().split(',').collect();
    for i in 4..tokens.len() {
        assert_eq!(
            row[i].as_f64().unwrap().to_bits(),
            tokens[i].parse::<f64>().unwrap().to_bits()
        );
    }
    let expected = include_str!("golden/gf_constraints_precision.csv")
        .lines()
        .nth(1)
        .unwrap()
        .split(',')
        .next_back()
        .unwrap();
    let windows: Vec<_> = expected
        .split(';')
        .map(|p| {
            p.split(':')
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    let rows = result[2]["result"]["structuredContent"]["rows"]
        .as_array()
        .unwrap();
    assert_eq!(rows.len(), windows.len());
    for (a, e) in rows.iter().zip(windows) {
        assert_eq!(a[0].as_f64().unwrap().to_bits(), e[0].to_bits());
        assert_eq!(a[1].as_f64().unwrap().to_bits(), e[1].to_bits());
    }
}
#[test]
fn mcp_modern_discovery_and_finite_validation() {
    let meta = json!({"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}});
    let result=run(&[json!({"jsonrpc":"2.0","id":"discover","method":"server/discover","params":{"_meta":meta}}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"_meta":meta,"name":"state_vector","arguments":{"kernels":kernels(),"target":301,"observer":399,"epoch_et":"NaN"}}}).to_string(),json!({"jsonrpc":"2.0","id":3,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"1900-01-01"}}}).to_string()]);
    assert_eq!(result[0]["result"]["resultType"], "complete");
    assert_eq!(result[0]["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(result[1]["error"]["code"], -32602);
    assert_eq!(result[2]["error"]["code"], -32022);
}
#[test]
fn mcp_csv_adapter_validation_and_exact_output() {
    let requests=vec![init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":kernels(),"calculator":"state","queries":["301,399,0.0,NONE"]}}}).to_string(),json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":kernels(),"calculator":"state","queries":["301,399,0.0,NONE","301,399,1.0,NONE"]}}}).to_string(),json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"state_vector","arguments":{"kernels":{"spk":[],"command":"cmd.exe"},"target":301,"observer":399,"epoch_et":0.0}}}).to_string(),json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":kernels(),"calculator":"state","queries":["301,399,NaN,NONE"]}}}).to_string()];
    let result = run(&requests);
    assert_eq!(result[1]["result"]["isError"], false);
    assert_eq!(
        result[1]["result"]["structuredContent"]["rows"][0]
            .as_array()
            .unwrap()
            .len(),
        14
    );
    for r in &result[2..] {
        assert_eq!(r["error"]["code"], -32602, "{r}");
    }
}
#[test]
fn mcp_protocol_recovery_and_backend_error_isolation() {
    let result=run(&["[]".into(),json!({"jsonrpc":"2.0","id":null,"method":"ping"}).to_string(),init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"state_vector","arguments":{"kernels":{"spk":["missing-kernel.bsp"]},"target":301,"observer":399,"epoch_et":0.0}}}).to_string(),json!({"jsonrpc":"2.0","id":3,"method":"ping"}).to_string(),json!({"jsonrpc":"2.0","id":4,"method":"resources/list"}).to_string(),json!({"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"geocalc://manual"}}).to_string()]);
    assert_eq!(result.len(), 7);
    assert_eq!(result[0]["error"]["code"], -32600);
    assert_eq!(result[1]["error"]["code"], -32600);
    assert_eq!(result[3]["result"]["isError"], true);
    assert!(result[4].get("result").is_some());
    assert_eq!(
        result[5]["result"]["resources"][0]["uri"],
        "geocalc://manual"
    );
    assert!(result[6]["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .contains("MCP Server"));
}
#[test]
fn mcp_ray_tools_require_an_explicit_direction() {
    let result=run(&[init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gf_surface_intercept_point_search","arguments":{"kernels":kernels(),"target":301,"observer":399,"confinement":[{"start":0.0,"end":1000.0}],"step_seconds":100.0}}}).to_string()]);
    assert_eq!(result[1]["error"]["code"], -32602, "{}", result[1]);
}
#[test]
fn mcp_preserves_custom_frame_names_containing_locus_words() {
    let path = std::env::temp_dir().join(format!("geocalc-mcp-frame-{}.tf", std::process::id()));
    std::fs::write(&path,"KPL/FK\n\\begindata\nFRAME_TANGENT_POINT=1999998\nFRAME_1999998_NAME='TANGENT_POINT'\nFRAME_1999998_CLASS=4\nFRAME_1999998_CLASS_ID=1999998\nFRAME_1999998_CENTER=0\nTKFRAME_1999998_RELATIVE='J2000'\nTKFRAME_1999998_SPEC='MATRIX'\nTKFRAME_1999998_MATRIX=(1 0 0 0 1 0 0 0 1)\n\\begintext").unwrap();
    let mut context = kernels();
    context["fk"] = json!([path]);
    let result=run(&[init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"frame_transformation","arguments":{"kernels":context,"frame1":"TANGENT_POINT","frame2":"J2000","epoch_et":0.0,"orientation":"MATRIX_ALL_ONE_ROW"}}}).to_string()]);
    std::fs::remove_file(path).unwrap();
    assert_eq!(result[1]["result"]["isError"], false, "{}", result[1]);
    let row = result[1]["result"]["structuredContent"]["rows"][0]
        .as_array()
        .unwrap();
    assert_eq!(row.len(), 9);
    for (i, value) in row.iter().enumerate() {
        assert_eq!(value.as_f64().unwrap(), if i % 4 == 0 { 1.0 } else { 0.0 });
    }
}
#[test]
fn mcp_frame_tool_default_orientation_is_supported() {
    let result=run(&[init(),json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"frame_transformation","arguments":{"kernels":kernels(),"frame1":"J2000","frame2":"ECLIPJ2000","epoch_et":0.0}}}).to_string()]);
    assert_eq!(result[1]["result"]["isError"], false, "{}", result[1]);
}

#[test]
fn mcp_location_rejects_invalid_values_and_recovers() {
    let base = "OBJECT,301,0,J2000,0,0,0,0,0,0,0,OBJECT,399,0,J2000,0,0,0,0,0,0,0,J2000";
    let inputs = [
        format!("{base},invalid,CENTER,NONE,RECTANGULAR,1,1,0"),
        format!("{base},SPICE_FRAME,invalid,NONE,RECTANGULAR,1,1,0"),
        format!("{base},SPICE_FRAME,CENTER,NONE,RECTANGULAR,invalid,1,0"),
        format!("{},SPICE_FRAME,CENTER,NONE,RECTANGULAR,1,1,0", base.replacen("OBJECT", "invalid", 1)),
        "FIXED_POINT,0,301,J2000,1,0,0,1,0,0,10,OBJECT,399,0,J2000,0,0,0,0,0,0,0,J2000,SPICE_FRAME,CENTER,NONE,RECTANGULAR,1,1,100".to_string(),
        format!("{base},SPICE_FRAME,CENTER,NONE,RECTANGULAR,1,1,0"),
    ];
    let mut requests = vec![
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
    ];
    for (index, input) in inputs.iter().enumerate() {
        requests.push(json!({"jsonrpc":"2.0","id":index+2,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":kernels(),"calculator":"location","queries":[input]}}}).to_string());
    }
    let result = run(&requests);
    assert_eq!(result.len(), 7);
    let expected = [
        "ERROR,unknown frame type invalid",
        "ERROR,unknown frame locus invalid",
        "ERROR,azccw must be 0 or 1",
        "ERROR,unknown target location type invalid",
        "ERROR,fixed target point must have zero velocity",
    ];
    for (response, message) in result[1..6].iter().zip(expected) {
        assert_eq!(response["result"]["isError"], true, "{response}");
        assert_eq!(
            response["result"]["content"][0]["text"], message,
            "{response}"
        );
    }
    assert_eq!(result[6]["result"]["isError"], false);
    assert_eq!(
        result[6]["result"]["structuredContent"]["rows"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn mcp_location_preserves_native_moving_point_bits() {
    let cases: Vec<_> = include_str!("../docs/review-2026-11-12/location-cli-native/matrix.csv")
        .lines()
        .skip(1)
        .collect();
    assert_eq!(cases.len(), 18);
    let mut context = kernels();
    context["spk"] = json!([format!(
        "{}/target/kernels/de440s.bsp",
        env!("CARGO_MANIFEST_DIR")
    )]);
    let mut requests = vec![
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
    ];
    for (index, case) in cases.iter().enumerate() {
        let f: Vec<_> = case.split(',').collect();
        assert_eq!(f.len(), 9);
        let point_target = "CONSTANT_VELOCITY_POINT,0,301,J2000,1,0,0,1,0,0,10";
        let object_target = "OBJECT,301,0,J2000,0,0,0,0,0,0,0";
        let point_observer = "CONSTANT_VELOCITY_POINT,0,399,J2000,1,0,0,1,0,0,10";
        let object_observer = "OBJECT,399,0,J2000,0,0,0,0,0,0,0";
        let (target, observer) = match f[0] {
            "target" => (point_target, object_observer),
            "observer" => (object_target, point_observer),
            other => panic!("unexpected endpoint {other}"),
        };
        let query = format!(
            "{target},{observer},J2000,SPICE_FRAME,CENTER,{},RECTANGULAR,1,1,100",
            f[1]
        );
        requests.push(json!({"jsonrpc":"2.0","id":index+2,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":context,"calculator":"location","queries":[query]}}}).to_string());
    }
    let responses = run(&requests);
    assert_eq!(responses.len(), cases.len() + 1);
    for (case, response) in cases.iter().zip(responses.iter().skip(1)) {
        let f: Vec<_> = case.split(',').collect();
        assert_eq!(response["result"]["isError"], false, "{response}");
        let rows = response["result"]["structuredContent"]["rows"]
            .as_array()
            .unwrap();
        assert_eq!(rows.len(), 1, "{response}");
        let row = rows[0].as_array().unwrap();
        assert_eq!(row.len(), 10);
        let actual: Vec<_> = row[2..8]
            .iter()
            .chain(std::iter::once(&row[9]))
            .map(|value| value.as_f64().unwrap().to_bits())
            .collect();
        let expected: Vec<_> = f[2..]
            .iter()
            .map(|value| u64::from_str_radix(value, 16).unwrap())
            .collect();
        assert_eq!(actual, expected, "{} {}", f[0], f[1]);
    }
}

#[test]
fn mcp_location_preserves_native_frame_matrix_bits() {
    let matrices = [
        (
            include_str!("../docs/review-2026-11-12/location-cli-native/rotating.csv"),
            true,
            108,
        ),
        (
            include_str!("../docs/review-2026-11-12/location-cli-native/fixed.csv"),
            false,
            162,
        ),
    ];
    let mut context = kernels();
    context["spk"] = json!([format!(
        "{}/target/kernels/de440s.bsp",
        env!("CARGO_MANIFEST_DIR")
    )]);
    for (matrix, moving, expected_count) in matrices {
        let cases: Vec<_> = matrix.lines().skip(1).collect();
        assert_eq!(cases.len(), expected_count);
        for batch in cases.chunks(9) {
            let mut requests = vec![
                init(),
                json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
            ];
            for (index, case) in batch.iter().enumerate() {
                let f: Vec<_> = case.split(',').collect();
                assert_eq!(f.len(), 11);
                let target_point = if moving {
                    "CONSTANT_VELOCITY_POINT,0,301,J2000,1,0,0,1,0,0,10"
                } else {
                    "FIXED_POINT,0,301,J2000,1,0,0,0,0,0,10"
                };
                let observer_point = if moving {
                    "CONSTANT_VELOCITY_POINT,0,399,J2000,1,0,0,1,0,0,10"
                } else {
                    "FIXED_POINT,0,399,J2000,1,0,0,0,0,0,10"
                };
                let object_target = "OBJECT,301,0,J2000,0,0,0,0,0,0,0";
                let object_observer = "OBJECT,399,0,J2000,0,0,0,0,0,0,0";
                let (target, observer) = match f[2] {
                    "target" => (target_point, object_observer),
                    "observer" => (object_target, observer_point),
                    other => panic!("unexpected endpoint {other}"),
                };
                let query = format!(
                    "{target},{observer},{},SPICE_FRAME,{},{},RECTANGULAR,1,1,100",
                    f[0], f[1], f[3]
                );
                requests.push(json!({"jsonrpc":"2.0","id":index+2,"method":"tools/call","params":{"name":"calculate_csv","arguments":{"kernels":context,"calculator":"location","queries":[query]}}}).to_string());
            }
            let responses = run(&requests);
            assert_eq!(responses.len(), batch.len() + 1);
            for (case, response) in batch.iter().zip(responses.iter().skip(1)) {
                let f: Vec<_> = case.split(',').collect();
                assert_eq!(response["result"]["isError"], false, "{response}");
                let rows = response["result"]["structuredContent"]["rows"]
                    .as_array()
                    .unwrap();
                assert_eq!(rows.len(), 1);
                let row = rows[0].as_array().unwrap();
                assert_eq!(row.len(), 10);
                let actual: Vec<_> = row[2..8]
                    .iter()
                    .chain(std::iter::once(&row[9]))
                    .map(|value| value.as_f64().unwrap().to_bits())
                    .collect();
                let expected: Vec<_> = f[4..]
                    .iter()
                    .map(|value| u64::from_str_radix(value, 16).unwrap())
                    .collect();
                assert_eq!(actual, expected, "{} {} {} {}", f[0], f[1], f[2], f[3]);
            }
        }
    }
}
#[test]
fn mcp_spatial_probes_preserve_native_bits_and_misses() {
    let call = |name: &str, args: Value| {
        json!({"jsonrpc":"2.0","id":name,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string()
    };
    let ray = |origin: Value, direction: Value| {
        call(
            "dsk_ray_probe",
            json!({"dsk":"tests/golden/dsk/optimized.bds","segment":0,"origin_km":origin,"direction":direction}),
        )
    };
    let ck = |t: f64, tol: f64| {
        call(
            "ck_pointing_probe",
            json!({"ck":"target/kernels/cassini/12289_12294ra.bc","instrument":-82000,"ticks":t,"tolerance_ticks":tol,"angular_velocity":true}),
        )
    };
    let replies = run(&[
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        call("numerical_profiles", json!({})),
        ray(json!([20, 0, 0]), json!([-17, -5e-324, 0])),
        ray(json!([20, 20, 20]), json!([-1, 0, 0])),
        call(
            "frame_transform_probe",
            json!({"fk":"tests/golden/dynamic_euler.tf","pck":"target/kernels/pck00011.tpc","from":"DYN_EULER_0","to":"J2000","epoch_et":123.45599999999999}),
        ),
        ck(264890772383.99997, 0.),
        ck(264890772384., 0.),
        ck(1., -1.),
        call("numerical_profiles", json!({"profile":"portable"})),
        ray(json!([0, 0]), json!([1, 0, 0])),
    ]);
    assert_eq!(replies.len(), 10);
    let result = |i: usize| &replies[i]["result"]["structuredContent"];
    assert_eq!(result(1)["version"], env!("CARGO_PKG_VERSION"));
    let web: Value = serde_json::from_str(include_str!("../web/lib/release.json")).unwrap();
    assert_eq!(
        web["version"],
        result(1)["version"],
        "web and MCP engine versions must agree"
    );
    for (i, reply) in replies.iter().enumerate().take(7).skip(2) {
        assert_eq!(result(i)["profiles"], *result(1), "{reply:?}");
    }
    for i in [3, 5] {
        assert_eq!(result(i)["values"], json!({"found":false}));
    }
    for i in [5, 6] {
        assert_eq!(result(i)["query_history"], "independent");
    }
    assert!(result(3).get("query_history").is_none());
    for reply in &replies[7..] {
        assert_eq!(reply["error"]["code"], -32602);
    }
    let golden = |prefix: &str, n: usize| {
        include_str!("golden/spatial_edges.csv")
            .lines()
            .find(|l| l.starts_with(prefix))
            .unwrap()
            .split(',')
            .skip(n)
            .map(|x| json!(format!("{:016x}", x.parse::<f64>().unwrap().to_bits())))
            .collect::<Vec<_>>()
    };
    let dsk = &result(2)["binary64"];
    assert_eq!(dsk["plate_id"], 8);
    let expected = golden("dsk,optimized,0.0,20.0,0.0,0.0,-17.0,-5e-324,", 10);
    assert_eq!(dsk["point_km"], json!(expected[..3]));
    assert_eq!(dsk["normal"], json!(expected[3..]));
    let flat = |v: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .flat_map(|r| r.as_array().unwrap().clone())
            .collect::<Vec<_>>()
    };
    for (key, mode) in [("pxform", "px"), ("sxform", "sx")] {
        assert_eq!(
            flat(&result(4)["binary64"][key]),
            golden(&format!("{mode},DYN_EULER_0,J2000,123.45599999999999,"), 4)
        );
    }
    let hit = &result(6)["binary64"];
    let expected = golden("ck,cassini,-82000.0,264890772384.0,0.0,1.0,", 6);
    assert_eq!(hit["clock"], expected[0]);
    assert_eq!(flat(&hit["rotation"]), expected[1..10]);
    assert_eq!(hit["angular_velocity_rad_s"], json!(expected[10..]));
}

#[test]
fn mcp_pck_constants_are_pinned_profiled_and_path_free() {
    let gm = "924ddf4fb9ead9fe8a1aa55780bcabde40b09d00065d58226e24b68d8092f140";
    let axes = "3dff7b1dbeceaa01f25467767d3fa25816051c85d162d1edf04acb310ee28bb1";
    let query = |source: &str, pin: &str, body: i64| {
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"pck_constants_probe","arguments":{"body":body,"pck":format!("target/kernels/{source}"),"expected_sha256":pin}}}).to_string()
    };
    let rows=run(&[
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        query("gm_de440.tpc",gm,3),
        query("pck00011.tpc",&axes.to_uppercase(),499),
        query("gm_de440.tpc",gm,-1),
        query("gm_de440.tpc",axes,3),
        query("gm_de440.tpc",gm,905),
        query("private-absent.tpc",gm,3),
        query("gm_de440.tpc","wrong",3),
        query("gm_de440.tpc",gm,i64::MAX),
        json!({"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"geocalc://pck-constants"}}).to_string(),
    ]);
    assert_eq!(rows.len(), 10);
    let result = |i: usize| &rows[i]["result"]["structuredContent"];
    for (i, row) in rows.iter().enumerate().take(4).skip(1) {
        assert_eq!(result(i)["evidence"]["certified"], false);
        assert_eq!(result(i)["decimal_conversion"], "binary64NearestTiesEven");
        let text: Value =
            serde_json::from_str(row["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(&text, result(i));
    }
    assert_eq!(result(1)["source_sha256"], gm);
    assert_eq!(
        result(1)["token_sha256"]["gm_km3_s2"],
        json!(["fb9222654102c20203b029e0ea2f11e90d248bd94cee82bba17da46d5a210aef"])
    );
    assert_eq!(
        result(2)["token_sha256"]["radii_km"],
        json!([
            "81640718b078b7f82f1b844c34dc10b6e5f9e87bd7424d9a5beb4e28f31b9855",
            "81640718b078b7f82f1b844c34dc10b6e5f9e87bd7424d9a5beb4e28f31b9855",
            "a640bb1a0ad0428a0dc5312ea8845292b60fe4df5ca80b96ac9f85746fe3d6a1"
        ])
    );
    assert_eq!(result(3)["token_sha256"], json!({}));
    assert_eq!(result(1)["evidence"]["token_review"], "REVIEW-042");
    assert_eq!(
        result(1)["evidence"]["decimal64_sha256"],
        "08e1433f1f92c9f0b9923fc3cf3a1375e0797a70a3ab208e57d09d23885b1f43"
    );
    assert_eq!(result(1)["evidence"]["lean_checked"], false);
    assert!(!rows[1].to_string().contains("4.0350323562548019E+05"));
    assert_eq!(result(1)["values"]["gm_km3_s2"], 403503.2356254802);
    assert_eq!(
        result(1)["binary64"]["gm_km3_s2"],
        format!("{:016x}", 403503.2356254802_f64.to_bits())
    );
    assert_eq!(result(2)["source_sha256"], axes);
    assert_eq!(
        result(2)["values"]["radii_km"],
        json!([3396.19, 3396.19, 3376.2])
    );
    assert_eq!(
        result(3)["values"],
        json!({"gm_found":false,"radii_found":false})
    );
    for row in &rows[4..=6] {
        assert_eq!(row["result"]["isError"], true);
        assert!(row["result"].get("structuredContent").is_none());
    }
    for row in &rows[7..=8] {
        assert_eq!(row["error"]["code"], -32602);
    }
    assert!(rows[9]["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .contains("REVIEW-041"));
    assert!(rows[9]["result"]["contents"][0]["text"]
        .as_str()
        .unwrap()
        .contains("REVIEW-042"));
    for row in &rows[1..=8] {
        assert!(!row.to_string().contains("target/kernels/"));
    }
}

#[test]
fn mcp_web_catalog_excludes_local_probes_and_rejects_direct_calls() {
    let names = [
        "numerical_profiles",
        "dsk_ray_probe",
        "frame_transform_probe",
        "ck_pointing_probe",
        "pck_constants_probe",
    ];
    let mut requests = vec![
        init(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}).to_string(),
    ];
    for name in names {
        let arguments = if name == "pck_constants_probe" {
            json!({"body":3,"pck":"target/kernels/gm_de440.tpc","expected_sha256":"924ddf4fb9ead9fe8a1aa55780bcabde40b09d00065d58226e24b68d8092f140"})
        } else {
            json!({})
        };
        requests.push(json!({"jsonrpc":"2.0","id":name,"method":"tools/call","params":{"name":name,"arguments":arguments}}).to_string());
    }
    let web = run_in_mode(&requests, true);
    let local = run(&requests[..3]);
    let tools = web[1]["result"]["tools"].as_array().unwrap();
    let all = local[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(all.len(), 30);
    for name in names {
        assert!(all.iter().any(|t| t["name"] == name));
        assert!(!tools.iter().any(|t| t["name"] == name));
    }
    let families: Vec<_> = tools
        .iter()
        .filter(|t| t["name"] != "calculate_csv")
        .collect();
    assert_eq!(tools.len(), 25);
    assert_eq!(families.len(), 24);
    assert_eq!(
        families
            .iter()
            .filter(|t| t["name"].as_str().unwrap().starts_with("gf_"))
            .count(),
        11
    );
    assert_eq!(web.len(), 2 + names.len());
    for response in &web[2..] {
        assert_eq!(response["error"]["code"], -32602);
        assert_eq!(response["error"]["message"], "unknown tool");
    }
}
