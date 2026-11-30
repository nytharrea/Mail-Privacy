#![cfg(feature = "network")]

use nythe_application::controller::execute_controller_action;
use nythe_network::client::{
    HttpRequest, HttpResponse, NytheClient, NytheError, Transport, TransportError,
};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

struct ScriptedTransport {
    responses: Mutex<VecDeque<Result<HttpResponse, TransportError>>>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl ScriptedTransport {
    fn new(responses: Vec<Result<HttpResponse, TransportError>>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into()),
            requests: Mutex::new(Vec::new()),
        })
    }

    fn requests(&self) -> Vec<HttpRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Transport for ScriptedTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        self.requests.lock().unwrap().push(request.clone());
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err(TransportError("unexpected extra request".into())))
    }
}

fn json_ok(status: u16, body: &Value) -> Result<HttpResponse, TransportError> {
    Ok(HttpResponse {
        status,
        headers: vec![("Content-Type".into(), "application/json".into())],
        body: body.to_string(),
    })
}

fn web_client(transport: Arc<ScriptedTransport>) -> NytheClient {
    let client = NytheClient::with_transport("https://api.mailx.net", false, transport).unwrap();
    client.set_credentials(None, Some("cookie:web_ctrl_sess".into()));
    client
}

fn lite_client(transport: Arc<ScriptedTransport>) -> NytheClient {
    let client = NytheClient::with_transport("https://api.mailx.net", false, transport).unwrap();
    client.set_credentials(
        Some(
            "550e8400-e29b-41d4-a716-446655440000.a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6"
                .into(),
        ),
        Some("jwt_lite_ctrl".into()),
    );
    client
}

fn request_json(req: &HttpRequest) -> Value {
    let bytes = req.body.as_deref().unwrap_or_default();
    serde_json::from_slice(bytes).expect("request body should be valid JSON")
}

#[test]
fn change_email_with_stepup_performs_password_step_up_then_updates_email() {
    let transport = ScriptedTransport::new(vec![
        json_ok(200, &json!({ "elevated": true })),
        json_ok(200, &json!({ "message": "Verification email sent" })),
    ]);
    let client = web_client(Arc::clone(&transport));

    let res = execute_controller_action(
        &client,
        "change_email_with_stepup",
        r#"{"current_password":"top-secret","email":"  next@example.com  "}"#,
    )
    .unwrap();
    assert_eq!(res["message"], "Verification email sent");

    let reqs = transport.requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].method, "POST");
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/user/stepup/password");
    assert_eq!(reqs[0].header("cookie"), Some("authn=web_ctrl_sess"));
    assert_eq!(request_json(&reqs[0])["password"], "top-secret");

    assert_eq!(reqs[1].method, "PUT");
    assert_eq!(reqs[1].url, "https://api.mailx.net/v1/user/changeemail");
    assert_eq!(reqs[1].header("cookie"), Some("authn=web_ctrl_sess"));
    assert_eq!(request_json(&reqs[1])["email"], "next@example.com");
}

#[test]
fn change_email_with_stepup_aborts_before_email_put_if_step_up_fails() {
    let transport =
        ScriptedTransport::new(vec![json_ok(401, &json!({ "error": "Wrong password" }))]);
    let client = web_client(Arc::clone(&transport));

    let err = execute_controller_action(
        &client,
        "change_email_with_stepup",
        r#"{"current_password":"bad-password","email":"next@example.com"}"#,
    )
    .unwrap_err();
    assert!(matches!(err, NytheError::Unauthorized(_)));
    assert_eq!(err.error_code(), Some(401));

    // Must stop immediately after step-up failure without sending PUT /v1/user/changeemail
    let reqs = transport.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/user/stepup/password");
}

#[test]
fn change_email_without_password_surfaces_step_up_80001_challenge() {
    let transport = ScriptedTransport::new(vec![json_ok(
        403,
        &json!({ "code": 80001, "error": "Step-up required" }),
    )]);
    let client = web_client(Arc::clone(&transport));

    let err = execute_controller_action(
        &client,
        "change_email_with_stepup",
        r#"{"email":"next@example.com"}"#,
    )
    .unwrap_err();
    assert!(matches!(err, NytheError::StepUpRequired(_)));
    assert_eq!(err.error_code(), Some(80001));

    let reqs = transport.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/user/changeemail");
}

#[test]
fn request_delete_account_with_stepup_executes_step_up_and_returns_otp() {
    let transport = ScriptedTransport::new(vec![
        json_ok(200, &json!({ "ok": true })),
        json_ok(200, &json!({ "otp": "998877" })),
    ]);
    let client = web_client(Arc::clone(&transport));

    let res = execute_controller_action(
        &client,
        "request_delete_account_with_stepup",
        r#"{"current_password":"confirm-pass"}"#,
    )
    .unwrap();
    assert_eq!(res["otp"], "998877");

    let reqs = transport.requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/user/stepup/password");
    assert_eq!(reqs[1].method, "POST");
    assert_eq!(reqs[1].url, "https://api.mailx.net/v1/user/delete/request");
    assert!(reqs[1].body.is_none());
}

#[test]
fn import_aliases_csv_resolves_custom_domain_ids_and_counts_partial_failures() {
    let alias_ok = |id: &str, name: &str| {
        json_ok(
            200,
            &json!({
                "alias": {
                    "id": id,
                    "name": name,
                    "description": "",
                    "recipients": "op@example.com",
                    "from_name": "",
                    "enabled": true,
                    "pinned": false,
                    "wildcard": false,
                    "origin": 0,
                    "stats": { "forwards": 0, "blocks": 0, "replies": 0, "sends": 0 }
                }
            }),
        )
    };
    let transport = ScriptedTransport::new(vec![
        alias_ok("a1", "shop@mailx.net"),
        // Second valid CSV row fails server-side with 429 -> counted in skipped_count
        json_ok(429, &json!({ "error": "rate limited" })),
        alias_ok("a3", "vault@custom.example"),
    ]);
    let client = web_client(Arc::clone(&transport));

    let params = json!({
        "csv_text": concat!(
            "alias,description,enabled,recipients\n",
            "shop@mailx.net,Shopping,true,op@example.com\n",
            "bad-row-without-columns\n",
            "rate@mailx.net,WillFail,true,\n",
            "vault@custom.example,Custom,false,op@example.com\n"
        ),
        "default_recipient": "fallback@example.com",
        "custom_domains": [
            { "id": "cd_42", "name": "custom.example" }
        ]
    })
    .to_string();

    let res = execute_controller_action(&client, "import_aliases_csv", &params).unwrap();
    assert_eq!(res["imported_count"], 2);
    // 1 malformed CSV row + 1 HTTP 429 server rejection
    assert_eq!(res["skipped_count"], 2);

    let reqs = transport.requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/alias");
    assert_eq!(request_json(&reqs[0])["domain"], "mailx.net");
    assert_eq!(request_json(&reqs[0])["local_part"], "shop");

    assert_eq!(request_json(&reqs[1])["recipients"], "fallback@example.com");

    // Custom domain name mapped to its server domain ID
    assert_eq!(request_json(&reqs[2])["domain"], "cd_42");
    assert_eq!(request_json(&reqs[2])["local_part"], "vault");
    assert_eq!(request_json(&reqs[2])["enabled"], false);
}

#[test]
fn controller_actions_clamp_pause_values_and_strip_credentials_on_public_reset() {
    let transport = ScriptedTransport::new(vec![
        json_ok(200, &json!({ "paused": true })),
        json_ok(200, &json!({ "sent": true })),
        json_ok(200, &json!({ "reset": true })),
    ]);
    let client = web_client(Arc::clone(&transport));

    let _ = execute_controller_action(
        &client,
        "pause_alias",
        r#"{"alias_id":"id/1","value":99,"unit":"days"}"#,
    )
    .unwrap();
    let _ = execute_controller_action(
        &client,
        "initiate_password_reset",
        r#"{"email":"op@example.com"}"#,
    )
    .unwrap();
    let _ = execute_controller_action(
        &client,
        "confirm_password_reset",
        r#"{"otp":"123456","password":"new-strong-password"}"#,
    )
    .unwrap();

    let reqs = transport.requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[0].method, "PUT");
    assert_eq!(reqs[0].url, "https://api.mailx.net/v1/alias/id%2F1/pause");
    assert_eq!(request_json(&reqs[0])["value"], 10);

    // Public password-reset endpoints must never carry Cookie or Authorization headers
    assert_eq!(
        reqs[1].url,
        "https://api.mailx.net/v1/initiatepasswordreset"
    );
    assert!(reqs[1].header("cookie").is_none());
    assert!(reqs[1].header("authorization").is_none());

    assert_eq!(reqs[2].method, "PUT");
    assert_eq!(reqs[2].url, "https://api.mailx.net/v1/resetpassword");
    assert!(reqs[2].header("cookie").is_none());
    assert!(reqs[2].header("authorization").is_none());
}

#[test]
fn invalid_inputs_and_access_key_web_only_actions_fail_without_transport_calls() {
    let transport = ScriptedTransport::new(Vec::new());
    let client = lite_client(Arc::clone(&transport));

    // Invalid JSON params
    let bad_json =
        execute_controller_action(&client, "set_default_domain", "{not-json").unwrap_err();
    assert!(matches!(bad_json, NytheError::SerializationError(_)));

    // Unsupported action
    let unknown = execute_controller_action(&client, "drop_database", "{}").unwrap_err();
    assert!(matches!(unknown, NytheError::SerializationError(_)));

    // Web-only controller actions blocked in Access Key Lite mode before any HTTP call
    for (action, params) in [
        ("set_block_trackers", r#"{"block_trackers":true}"#),
        ("add_recipient", r#"{"email":"x@example.com"}"#),
        ("delete_rule", r#"{"rule_id":"r1"}"#),
        ("change_email_with_stepup", r#"{"email":"x@example.com"}"#),
        (
            "request_delete_account_with_stepup",
            r#"{"current_password":"pw"}"#,
        ),
    ] {
        let err = execute_controller_action(&client, action, params).unwrap_err();
        assert!(
            matches!(
                err,
                NytheError::WebSessionRequired(_) | NytheError::Unauthorized(_)
            ),
            "expected auth/session error for {action}, got {err:?}"
        );
    }

    assert!(transport.requests().is_empty());
}
