//! Read-only probes use the linked Rust library and explicit kernel paths.
use crate::{ck::CkKernel, DskKernel, Frames, Pck};
use serde_json::{json, Value};

const PROFILES: &str = "numerical_profiles";
const RAY: &str = "dsk_ray_probe";
const FRAME: &str = "frame_transform_probe";
const CK: &str = "ck_pointing_probe";
const PCK: &str = "pck_constants_probe";
const POLICY: &str = "quaternion_policy";

fn enabled() -> bool {
    std::env::var("STKCRAFT_WEB_FULL_OUTPUT").as_deref() != Ok("1")
}

fn schema(name: &str) -> Option<(&'static str, Value)> {
    let file = json!({"type":"string","minLength":1});
    let number = json!({"type":"number"});
    let vector = json!({"type":"array","items":number,"minItems":3,"maxItems":3});
    let spec = match name {
        PROFILES => (
            "Report active in-process math profiles and build version. No kernel or environment changes.",
            json!({}),
        ),
        RAY => (
            "Trace one DSK segment ray. Use a zero-based segment, origin in km and direction in the segment frame.",
            json!({"dsk":file,"segment":{"type":"integer","minimum":0},"origin_km":vector,"direction":vector}),
        ),
        FRAME => (
            "Evaluate PXFORM and SXFORM with one FK and one text PCK at ET seconds past J2000.",
            json!({"fk":file,"pck":file,"from":file,"to":file,"epoch_et":number}),
        ),
        PCK => (
            "Read one independently pinned text PCK using the project decimal profile. Return positive GM in km^3/s^2 and three positive axes in km when present. See geocalc://pck-constants.",
            json!({"pck":file,"body":{"type":"integer","minimum":i32::MIN,"maximum":i32::MAX},
                "expected_sha256":{"type":"string","minLength":64,"maxLength":64,"pattern":"^[0-9A-Fa-f]{64}$"}}),
        ),
        CK => (
            "Query CKGP or CKGPAV in J2000 using encoded ticks. Each call starts with independent search history. Checked quaternions by default. Explicit rescaled mode is a separate numerical policy. See geocalc://quaternion-scale and geocalc://ck-history.",
            json!({
                "ck":file,"instrument":{"type":"integer","minimum":i32::MIN,"maximum":i32::MAX},
                "ticks":number,"tolerance_ticks":{"type":"number","minimum":0},
                "angular_velocity":{"type":"boolean"},
                "quaternion_policy":{"type":"string","enum":["checked","rescaled"],"default":"checked"}
            }),
        ),
        _ => return None,
    };
    Some(spec)
}
pub(super) fn definitions() -> impl Iterator<Item = Value> {
    [PROFILES, RAY, FRAME, CK, PCK].into_iter().filter(|_| enabled()).filter_map(|name| {
        let (description, properties) = schema(name)?;
        let required: Vec<_> = properties.as_object()?.keys()
            .filter(|key| key.as_str() != POLICY).collect();
        Some(json!({
            "name":name,"description":description,
            "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false}
        }))
    })
}

pub(super) fn validate(name: &str, args: &Value) -> Option<Result<(), String>> {
    if !enabled() {
        return None;
    }
    let (_, fields) = schema(name)?;
    let fields = fields.as_object().unwrap();
    let Some(object) = args.as_object() else {
        return Some(Err("arguments must be an object".into()));
    };
    if object.keys().any(|key| !fields.contains_key(key)) {
        return Some(Err("supply exactly the advertised arguments".into()));
    }
    let finite = |v: &Value| v.as_f64().is_some_and(f64::is_finite);
    for (key, field) in fields {
        if key == POLICY && !object.contains_key(key) {
            continue;
        }
        let value = &args[key];
        let valid = match field["type"].as_str().unwrap() {
            "number" => {
                finite(value) && (key != "tolerance_ticks" || value.as_f64().unwrap() >= 0.)
            }
            "integer" if key == "segment" => value
                .as_u64()
                .and_then(|x| usize::try_from(x).ok())
                .is_some(),
            "integer" => value.as_i64().and_then(|x| i32::try_from(x).ok()).is_some(),
            "boolean" => value.is_boolean(),
            "string" if key == "expected_sha256" => value
                .as_str()
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())),
            "string" if key == POLICY => {
                field["enum"].as_array().is_some_and(|v| v.contains(value))
            }
            "string" => value
                .as_str()
                .is_some_and(|s| !s.trim().is_empty() && !s.contains(['\0', '\n', '\r'])),
            "array" => value
                .as_array()
                .is_some_and(|v| v.len() == 3 && v.iter().all(finite)),
            _ => false,
        };
        if !valid {
            return Some(Err(format!("missing or invalid {key}")));
        }
    }
    Some(Ok(()))
}
fn profiles() -> Value {
    json!({"version":env!("CARGO_PKG_VERSION"),"rotation":crate::rotation_math_profile(),"frame":crate::frame::frame_math_profile(),"ck":crate::ck::ck_math_profile(),"orbit":crate::orbit::orbit_math_profile(),"orbit_asin":crate::orbit::orbit_asin_profile()})
}
fn bits(value: &Value) -> Result<Value, String> {
    match value {
        Value::Number(n) if n.is_f64() => {
            Ok(json!(format!("{:016x}", n.as_f64().unwrap().to_bits())))
        }
        Value::Array(a) => a
            .iter()
            .map(bits)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Value::Object(m) => m
            .iter()
            .map(|(k, v)| Ok((k.clone(), bits(v)?)))
            .collect::<Result<_, _>>()
            .map(Value::Object),
        Value::Null => Err("non-finite probe result".into()),
        _ => Ok(value.clone()),
    }
}
fn constants(args: &Value) -> Result<Value, String> {
    use crate::TextPck;
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let path = args["pck"].as_str().ok_or("missing pck")?;
    let body = args["body"]
        .as_i64()
        .and_then(|v| i32::try_from(v).ok())
        .ok_or("invalid body")?;
    let pin = args["expected_sha256"].as_str().ok_or("missing digest")?;
    let unreadable = "expected a readable regular PCK file";
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= TextPck::MAX_BYTES as u64) {
        return Err(unreadable.into());
    }
    let file = std::fs::File::open(path).map_err(|_| unreadable)?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(unreadable.into());
    }
    let mut bytes = Vec::new();
    file.take(TextPck::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| unreadable)?;
    if bytes.len() > TextPck::MAX_BYTES {
        return Err("PCK exceeds size limit".into());
    }
    let sha = format!("{:x}", Sha256::digest(&bytes));
    if !sha.eq_ignore_ascii_case(pin) {
        return Err("PCK digest mismatch".into());
    }
    let source = std::str::from_utf8(&bytes).map_err(|_| "PCK requires UTF-8")?;
    let kernel = TextPck::parse_standalone(source).map_err(|e| e.to_string())?;
    let gm = kernel.checked_gm(body).map_err(|e| e.to_string())?;
    let radii = kernel.checked_radii(body).map_err(|e| e.to_string())?;
    let mut data = json!({"gm_found":gm.is_some(),"radii_found":radii.is_some()});
    let mut token_sha256 = json!({});
    // Hash only the already selected numeric components. Neither decimal
    // source strings nor file paths belong in the MCP response.
    for (field, result) in [
        ("gm_km3_s2", kernel.gm_record(body)),
        ("radii_km", kernel.radii_record(body)),
    ] {
        if let Some(record) = result.map_err(|e| e.to_string())? {
            let hashes: Vec<_> = record
                .tokens
                .iter()
                .map(|token| format!("{:x}", Sha256::digest(token.as_bytes())))
                .collect();
            token_sha256[field] = json!(hashes);
        }
    }
    if let Some(value) = gm {
        data["gm_km3_s2"] = json!(value);
    }
    if let Some(value) = radii {
        data["radii_km"] = json!(value);
    }
    Ok(
        json!({"profiles":profiles(),"values":data,"binary64":bits(&data)?,
        "source_sha256":sha,"body":body,"decimal_conversion":"binary64NearestTiesEven",
        "token_sha256":token_sha256,
        "evidence":{"resource":"geocalc://pck-constants","review":"REVIEW-041","certified":false,
        "token_review":"REVIEW-042","lean_checked":false,
        "decimal64_sha256":"08e1433f1f92c9f0b9923fc3cf3a1375e0797a70a3ab208e57d09d23885b1f43"}}),
    )
}
pub(super) fn call(name: &str, args: &Value) -> Result<Value, String> {
    let string = |key: &str| args[key].as_str().unwrap();
    let num = |key: &str| args[key].as_f64().unwrap();
    let vec3 = |key: &str| std::array::from_fn(|i| args[key][i].as_f64().unwrap());
    let error = |e: crate::GeoError| e.to_string();
    let data = match name {
        PROFILES => return Ok(profiles()),
        PCK => return constants(args),
        RAY => {
            let kernel = DskKernel::open(string("dsk")).map_err(error)?;
            let segment = kernel
                .segments()
                .get(args["segment"].as_u64().unwrap() as usize)
                .ok_or("segment out of range")?;
            match segment
                .ray_intercept(vec3("origin_km"), vec3("direction"))
                .map_err(error)?
            {
                Some((id, p)) => {
                    json!({"found":true,"plate_id":id,"point_km":p,"normal":segment.plate_normal(id).map_err(error)?})
                }
                None => json!({"found":false}),
            }
        }
        FRAME => {
            let frames = Frames::open(string("fk")).map_err(error)?;
            let pck = Pck::open(string("pck")).map_err(error)?;
            let (from, to, et) = (string("from"), string("to"), num("epoch_et"));
            let px = frames.pxform_in(from, to, et, Some(&pck)).map_err(error)?;
            let x = frames
                .pxform_with_derivative(from, to, et, Some(&pck))
                .map_err(error)?;
            let mut sx = [[0.; 6]; 6];
            for i in 0..3 {
                sx[i][..3].copy_from_slice(&x.rotation[i]);
                sx[i + 3][..3].copy_from_slice(&x.rotation_dot[i]);
                sx[i + 3][3..].copy_from_slice(&x.rotation[i]);
            }
            json!({"pxform":px,"sxform":sx})
        }
        CK => {
            let kernel = CkKernel::open(string("ck"))
                .map_err(error)?
                .with_independent_queries();
            let k = match args.get(POLICY) {
                None => kernel.with_checked_quaternions(),
                Some(p) if p == "checked" => kernel.with_checked_quaternions(),
                Some(p) if p == "rescaled" => kernel.with_rescaled_quaternions(),
                _ => return Err("invalid quaternion policy".into()),
            };
            let id = args["instrument"].as_i64().unwrap() as i32;
            let (tick, tol) = (num("ticks"), num("tolerance_ticks"));
            let av = args["angular_velocity"].as_bool().unwrap();
            let hit = if av {
                k.ckgpav(id, tick, tol, 1)
            } else {
                k.ckgp(id, tick, tol, 1)
            }
            .map_err(error)?;
            match hit {
                Some(p) => {
                    let mut v = json!({"found":true,"clock":p.clock,"rotation":p.rotation});
                    if av {
                        v["angular_velocity_rad_s"] =
                            json!(p.angular_velocity.ok_or("missing angular velocity")?)
                    }
                    v
                }
                None => json!({"found":false}),
            }
        }
        _ => return Err("unknown probe".into()),
    };
    let mut response = json!({"profiles":profiles(),"values":data,"binary64":bits(&data)?});
    if name == CK {
        response["query_history"] = json!("independent");
    }
    if name == CK && args.get(POLICY).is_some() {
        response[POLICY] = args[POLICY].clone();
        response["evidence"] = json!({"resource":"geocalc://quaternion-scale",
            "operation":"SCI-025","certified":false});
    }
    Ok(response)
}
