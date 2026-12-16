use super::*;

fn manifest(kind: &str, remote: &str) -> Vec<u8> {
    format!(
        r#"{{"schemaVersion":2,"id":"r.test","version":"1.0.0","kind":"{kind}",
        "displayName":"Test","entryPoints":["bin/r"],"files":[]{remote}}}"#
    )
    .into_bytes()
}

#[test]
fn the_instance_schema_and_limits_are_read() {
    let json = manifest(
        "Remote",
        r#","remote":{"protocol":1,"instanceSchema":{"type":"object","properties":{"backend":{"enum":["fs"]}}},
        "datasets":["saves"],"maxInstances":2}"#,
    );
    let schema = parse(&json).ok();
    let schema = schema.as_ref();
    assert_eq!(schema.map(|s| s.max_instances), Some(Some(2)));
    assert_eq!(
        schema.and_then(|s| s.datasets.clone()),
        Some(vec![Dataset::Saves])
    );
    assert_eq!(
        schema.map(|s| s.instance_schema["properties"]["backend"]["enum"][0].clone()),
        Some(Value::String("fs".to_owned()))
    );
}

#[test]
fn datasets_and_limit_are_left_out_when_the_manifest_has_none() {
    let json = manifest(
        "Remote",
        r#","remote":{"protocol":1,"instanceSchema":{"type":"object"}}"#,
    );
    let wire = parse(&json)
        .ok()
        .and_then(|s| serde_json::to_value(s).ok())
        .unwrap_or(Value::Null);
    assert_eq!(wire["instanceSchema"]["type"], "object");
    assert!(wire.get("datasets").is_none());
    assert!(wire.get("maxInstances").is_none());
}

#[test]
fn a_manifest_without_a_remote_section_is_refused() {
    let json = manifest("Overlay", "");
    assert_eq!(
        parse(&json).err().map(|e| e.code),
        Some("extension.notRemote")
    );
}

#[test]
fn garbage_is_an_invalid_manifest() {
    assert_eq!(
        parse(b"nope").err().map(|e| e.code),
        Some("extension.invalidManifest")
    );
}
