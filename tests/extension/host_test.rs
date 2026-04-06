use ued::extension::protocol::{ExtensionRequest, ExtensionResponse};

#[test]
fn request_serializes_to_json() {
    let req = ExtensionRequest {
        command: "test-cmd".to_string(),
        source: "x = 1\n".to_string(),
        selection_start: 4,
        selection_end: 5,
        node_kind: "nat".to_string(),
        node_text: "1".to_string(),
    };
    let json = serde_json::to_string(&req).unwrap();
    assert!(json.contains("test-cmd"));
    assert!(json.contains("selection_start"));
}

#[test]
fn response_deserializes_replace() {
    let json = r#"{"type":"replace","source":"x = 42\n"}"#;
    let resp: ExtensionResponse = serde_json::from_str(json).unwrap();
    assert!(matches!(resp, ExtensionResponse::Replace { .. }));
}

#[test]
fn response_deserializes_message() {
    let json = r#"{"type":"message","text":"hello"}"#;
    let resp: ExtensionResponse = serde_json::from_str(json).unwrap();
    assert!(matches!(resp, ExtensionResponse::Message { .. }));
}

#[test]
fn response_deserializes_error() {
    let json = r#"{"type":"error","message":"broke"}"#;
    let resp: ExtensionResponse = serde_json::from_str(json).unwrap();
    assert!(matches!(resp, ExtensionResponse::Error { .. }));
}

#[test]
fn response_deserializes_noop() {
    let json = r#"{"type":"noop"}"#;
    let resp: ExtensionResponse = serde_json::from_str(json).unwrap();
    assert!(matches!(resp, ExtensionResponse::Noop));
}
