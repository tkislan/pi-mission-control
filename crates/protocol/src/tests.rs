use schemars::generate::SchemaSettings;

use super::*;

#[test]
fn the_committed_schemas_match_the_types() {
    let generator = || SchemaSettings::default().for_serialize().into_generator();

    for (committed, generated) in [
        (
            include_str!("../host-notification.schema.json"),
            generator().into_root_schema_for::<HostNotification>(),
        ),
        (
            include_str!("../server-notification.schema.json"),
            generator().into_root_schema_for::<ServerNotification>(),
        ),
        (
            include_str!("../server-request.schema.json"),
            generator().into_root_schema_for::<ServerRequest>(),
        ),
        (
            include_str!("../host-response.schema.json"),
            generator().into_root_schema_for::<HostResponse>(),
        ),
    ] {
        let committed: serde_json::Value = serde_json::from_str(committed).unwrap();

        assert_eq!(
            committed,
            generated.to_value(),
            "the command in AGENTS.md updates the schemas"
        );
    }
}

#[test]
fn refuses_a_git_status_message_without_a_status() {
    let message = r#"{"jsonrpc": "2.0", "method": "gitStatus", "params": {}}"#;

    let error = serde_json::from_str::<HostNotification>(message).unwrap_err();

    assert!(
        error.to_string().contains("missing field `status`"),
        "{error}"
    );
}

#[test]
fn reads_a_response_with_a_result_and_an_error_as_a_failure() {
    let message = r#"{"jsonrpc": "2.0", "id": 7, "result": null,
        "error": {"code": 1, "message": "no such file", "data": "notFound"}}"#;

    let response = serde_json::from_str::<HostResponse>(message).unwrap();

    assert!(
        matches!(response, HostResponse::Error { id: 7, .. }),
        "{response:?}"
    );
}

#[test]
fn hides_the_password_in_the_debug_output_of_credentials() {
    let credentials = Credentials {
        username: "someone".to_owned(),
        password: "a secret".to_owned(),
    };

    let output = format!("{credentials:?}");

    assert!(!output.contains("a secret"), "got {output}");
}
