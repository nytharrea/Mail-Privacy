use super::transport::read_bounded_body;
use super::url_policy::*;
use super::*;
use std::collections::VecDeque;
use std::sync::Mutex;

const VALID_KEY: &str =
    "550e8400-e29b-41d4-a716-446655440000.a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6";
const BASE: &str = "https://api.example.org";

type Scripted = Result<HttpResponse, TransportError>;

struct MockTransport {
    responses: Mutex<VecDeque<Scripted>>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl MockTransport {
    fn new(responses: Vec<Scripted>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into()),
            requests: Mutex::new(Vec::new()),
        })
    }

    fn requests(&self) -> Vec<HttpRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Transport for MockTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        self.requests.lock().unwrap().push(request.clone());
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err(TransportError("no scripted response left".to_string())))
    }
}

fn reply(status: u16, body: &str) -> Scripted {
    reply_with(status, &[], body)
}

fn reply_with(status: u16, headers: &[(&str, &str)], body: &str) -> Scripted {
    Ok(HttpResponse {
        status,
        headers: headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        body: body.to_string(),
    })
}

fn unreachable_host() -> Scripted {
    Err(TransportError("connection refused".to_string()))
}

fn client_with(responses: Vec<Scripted>) -> (NytheClient, Arc<MockTransport>) {
    let transport = MockTransport::new(responses);
    let client = NytheClient::with_transport(BASE, false, transport.clone()).unwrap();
    (client, transport)
}

fn body_json(request: &HttpRequest) -> Value {
    serde_json::from_slice(request.body.as_deref().unwrap()).unwrap()
}

#[test]
fn test_https_enforcement_and_api_normalization() {
    let client = NytheClient::new("https://mailx.net", false).unwrap();
    assert_eq!(client.base_url(), "https://api.mailx.net");

    let client_with_path = NytheClient::new("https://mailx.net/v1/api/", false).unwrap();
    assert_eq!(client_with_path.base_url(), "https://api.mailx.net");

    assert!(NytheClient::new("http://mailx.net", false).is_err());
    assert!(NytheClient::new("http://localhost:3000", true).is_ok());
}

#[test]
fn plain_http_is_limited_to_exact_loopback_hosts() {
    for allowed in [
        "http://localhost:3000",
        "http://LOCALHOST",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
    ] {
        assert!(NytheClient::new(allowed, true).is_ok(), "{allowed}");
        assert!(NytheClient::new(allowed, false).is_err(), "{allowed}");
    }
    for rejected in [
        "http://localhost.evil.example",
        "http://127.0.0.1.evil.example",
        "http://10.0.2.2:8080",
        "http://10.0.2.2.evil.example",
        "http://192.168.1.10:8080",
        "http://evil.example",
        "http://localhost@evil.example",
        "ftp://localhost",
        "localhost:3000",
        "mailx.net",
    ] {
        assert!(NytheClient::new(rejected, true).is_err(), "{rejected}");
    }
}

#[test]
fn malformed_urls_are_rejected() {
    for rejected in [
        "https://",
        "https:///v1",
        "https://user:secret@api.example.org",
        "https://api.example.org/with space",
        "https://api.exa\nmple.org",
        "https://evil.example\\.api.mailx.net",
        "https://api.example.org\\@evil.example",
        "https://api.example.org\\evil.example",
        "https://api.example.org:",
        "https://api.example.org:0",
        "https://api.example.org:99999",
        "https://api.example.org:80a",
        "https://api..example.org",
        "https://.example.org",
        "https://münchen.example",
        "https://%65vil.example",
        "https://[::1",
        "https://[evil]:443",
        "https://::1",
        "https://api.example.org?next=/v1",
        "https://api.example.org#/v1",
        "",
    ] {
        assert!(NytheClient::new(rejected, true).is_err(), "{rejected:?}");
    }
    let upper = NytheClient::new("HTTPS://API.Example.org/", false).unwrap();
    assert_eq!(upper.base_url(), "https://API.Example.org");
}

#[test]
fn well_formed_authorities_are_accepted() {
    for accepted in [
        "https://api.example.org:8443",
        "https://xn--mnchen-3ya.example",
        "https://mail-1.example.org",
        "https://[2001:db8::1]:8443",
        "https://192.0.2.10:8080",
    ] {
        assert!(NytheClient::new(accepted, false).is_ok(), "{accepted}");
    }
}

#[test]
fn suffix_stripping_never_eats_the_host() {
    for url in [
        "https://api",
        "https://v1",
        "https://login/",
        "https://api/",
    ] {
        let normalized = NytheClient::normalize_base_url(url);
        assert!(normalized.starts_with("https://"), "{url} -> {normalized}");
    }
    assert_eq!(
        NytheClient::normalize_base_url("https://mail.example.org/api/v1"),
        "https://mail.example.org"
    );
}

#[test]
fn test_scoped_path_resolution() {
    assert_eq!(
        NytheClient::resolve_scoped_path("/v1/api/aliases?page=1", true),
        "/v1/aliases?page=1"
    );
    assert_eq!(
        NytheClient::resolve_scoped_path("/v1/api/logout", true),
        "/v1/user/logout"
    );
    assert_eq!(
        NytheClient::resolve_scoped_path("/v1/api/aliases", false),
        "/v1/api/aliases"
    );
}

#[test]
fn candidates_stay_on_the_configured_host() {
    let (client, _) = client_with(Vec::new());
    assert_eq!(
        client.candidate_urls("/v1/api/aliases").unwrap(),
        vec![
            format!("{BASE}/v1/api/aliases"),
            format!("{BASE}/api/v1/aliases")
        ]
    );
    assert_eq!(
        client.candidate_urls("/v1/login").unwrap(),
        vec![format!("{BASE}/v1/login")]
    );

    let self_hosted = NytheClient::with_transport(
        "https://mail.example.org",
        false,
        MockTransport::new(Vec::new()),
    )
    .unwrap();
    for path in ["/v1/api/aliases", "/v1/login", "/v1/user/logout"] {
        for url in self_hosted.candidate_urls(path).unwrap() {
            assert!(url.starts_with("https://mail.example.org/"), "{url}");
        }
    }
}

#[test]
fn request_paths_cannot_change_the_authority() {
    let (client, transport) = client_with(Vec::new());
    for bad in [
        "@evil.example/x",
        "//evil.example/x",
        "v1/x",
        "/v1/a b",
        "/v1/a\\b",
        "/v1/../x",
        "/v1/./x",
        "/v1/%2e%2E/x",
        "/v1/.%2e/x",
        "/v1//x",
        "/v1/x/",
        "/v1/x/..",
        "/v1/x/..?y=1",
        "/",
        "",
    ] {
        let result = client.execute_raw_json("GET", bad, None);
        assert!(
            matches!(result, Err(NytheError::InvalidBaseUrl(_))),
            "{bad:?}"
        );
    }
    assert!(transport.requests().is_empty());
}

#[test]
fn dots_inside_ids_and_queries_are_still_allowed() {
    for path in [
        "/v1/api/aliases?search=../x&page=1",
        "/v1/api/alias/a.b",
        "/v1/api/alias/..%2Fx",
        "/v1/api/alias/%252e%252e",
        "/v1/api/alias/...",
    ] {
        assert!(validate_request_path(path).is_ok(), "{path}");
    }
}

#[test]
fn request_methods_must_be_http_tokens() {
    let (client, transport) = client_with(Vec::new());
    for bad in ["", "GE T", "GET\r\nX-Evil: 1", "G@T", "GET /x HTTP/1.1\r\n"] {
        let result = client.execute_raw_json(bad, "/v1/api/aliases", None);
        assert!(
            matches!(result, Err(NytheError::InvalidBaseUrl(_))),
            "{bad:?}"
        );
    }
    assert!(transport.requests().is_empty());
}

#[test]
fn wrong_route_falls_back_to_the_alternate_path_on_the_same_host() {
    let (client, transport) = client_with(vec![reply(404, ""), reply(200, r#"{"ok":true}"#)]);
    client.set_credentials(None, Some("token-123".to_string()));
    let value = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap();
    assert_eq!(value["ok"], true);

    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].url, format!("{BASE}/v1/api/aliases"));
    assert_eq!(requests[1].url, format!("{BASE}/api/v1/aliases"));
    for request in &requests {
        assert!(request.url.starts_with(BASE));
        assert_eq!(request.header("authorization"), Some("Bearer token-123"));
    }
}

#[test]
fn last_candidate_error_is_reported_without_further_guessing() {
    let (client, transport) = client_with(vec![reply(405, ""), reply(404, "")]);
    client.set_credentials(None, Some("token-123".to_string()));
    let error = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap_err();
    assert!(matches!(error, NytheError::ApiError { status: 404, .. }));
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn transport_failures_try_the_alternate_path_then_report_network_error() {
    let (client, transport) = client_with(vec![unreachable_host(), unreachable_host()]);
    let error = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap_err();
    assert!(matches!(error, NytheError::NetworkError(_)));
    assert_eq!(transport.requests().len(), 2);

    let (client, transport) = client_with(vec![unreachable_host(), reply(200, "{}")]);
    assert!(client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .is_ok());
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn server_errors_are_not_retried() {
    let (client, transport) = client_with(vec![reply(500, r#"{"error":"boom"}"#)]);
    let error = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap_err();
    match error {
        NytheError::ApiError { status, message } => {
            assert_eq!(status, 500);
            assert_eq!(message, "boom");
        }
        other => panic!("unexpected error {other:?}"),
    }
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn cross_origin_redirects_never_receive_credentials() {
    let (client, transport) = client_with(vec![
        reply_with(302, &[("Location", "https://evil.example/steal")], ""),
        reply(200, "{}"),
    ]);
    client.set_credentials(None, Some("token-123".to_string()));
    let error = client
        .execute_raw_json("GET", "/v1/login", None)
        .unwrap_err();
    assert!(error.to_string().contains("different host"));
    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests.iter().all(|r| r.url.starts_with(BASE)));
}

#[test]
fn refused_redirect_may_still_use_the_alternate_path_on_the_same_host() {
    let (client, transport) = client_with(vec![
        reply_with(302, &[("Location", "https://evil.example/steal")], ""),
        reply(200, r#"{"ok":true}"#),
    ]);
    client.set_credentials(None, Some("token-123".to_string()));
    let value = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap();
    assert_eq!(value["ok"], true);
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|r| r.url.starts_with(BASE)));
}

#[test]
fn scheme_downgrade_and_protocol_relative_redirects_are_refused() {
    for location in [
        "http://api.example.org/v1/api/aliases",
        "//evil.example/x",
        "https://api.example.org.evil.example/x",
        "https://api.example.org:8443/x",
    ] {
        let (client, transport) = client_with(vec![
            reply_with(301, &[("Location", location)], ""),
            reply(200, "{}"),
        ]);
        client.set_credentials(None, Some("token-123".to_string()));
        assert!(
            client.execute_raw_json("GET", "/v1/login", None).is_err(),
            "{location}"
        );
        assert_eq!(transport.requests().len(), 1, "{location}");
    }
}

#[test]
fn same_origin_redirects_are_followed_with_method_and_credentials() {
    let (client, transport) = client_with(vec![
        reply_with(307, &[("Location", "/v1/api/aliases/")], ""),
        reply(200, r#"{"followed":true}"#),
    ]);
    client.set_credentials(None, Some("token-123".to_string()));
    let value = client
        .execute_raw_json("PUT", "/v1/api/aliases", Some(r#"{"a":1}"#))
        .unwrap();
    assert_eq!(value["followed"], true);

    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].url, format!("{BASE}/v1/api/aliases/"));
    assert_eq!(requests[1].method, "PUT");
    assert_eq!(requests[1].body, requests[0].body);
    assert_eq!(
        requests[1].header("authorization"),
        Some("Bearer token-123")
    );
}

#[test]
fn post_redirected_with_302_becomes_a_bodyless_get() {
    let (client, transport) = client_with(vec![
        reply_with(302, &[("Location", "https://api.example.org/v1/other")], ""),
        reply(200, "{}"),
    ]);
    client
        .execute_raw_json("POST", "/v1/login", Some(r#"{"a":1}"#))
        .unwrap();
    let requests = transport.requests();
    assert_eq!(requests[1].method, "GET");
    assert!(requests[1].body.is_none());
    assert!(requests[1].header("content-type").is_none());
}

#[test]
fn put_and_delete_keep_their_method_on_301_and_302() {
    for (method, status) in [("DELETE", 301), ("DELETE", 302), ("PUT", 301), ("PUT", 302)] {
        let (client, transport) = client_with(vec![
            reply_with(status, &[("Location", "/v1/api/moved")], ""),
            reply(200, "{}"),
        ]);
        client.set_credentials(None, Some("token-123".to_string()));
        client
            .execute_raw_json(method, "/v1/api/alias/abc", Some(r#"{"a":1}"#))
            .unwrap();
        let requests = transport.requests();
        assert_eq!(requests[1].method, method, "{method} {status}");
        assert_eq!(requests[1].url, format!("{BASE}/v1/api/moved"));
        assert_eq!(requests[1].body, requests[0].body);
    }
}

#[test]
fn see_other_turns_any_method_into_a_bodyless_get() {
    for method in ["POST", "PUT", "DELETE", "PATCH"] {
        let (client, transport) = client_with(vec![
            reply_with(303, &[("Location", "/v1/api/result")], ""),
            reply(200, "{}"),
        ]);
        client.set_credentials(None, Some("token-123".to_string()));
        client
            .execute_raw_json(method, "/v1/api/alias/abc", Some(r#"{"a":1}"#))
            .unwrap();
        let requests = transport.requests();
        assert_eq!(requests[1].method, "GET", "{method}");
        assert!(requests[1].body.is_none(), "{method}");
        assert!(requests[1].header("content-type").is_none(), "{method}");
    }
}

#[test]
fn redirect_targets_with_backslashes_or_control_characters_are_refused() {
    for location in [
        "/\\evil.example/x",
        "https://api.example.org\\@evil.example/x",
        "/v1/x\r\nX-Evil: 1",
        "https://api.example.org/v1\t/x",
    ] {
        let (client, transport) = client_with(vec![
            reply_with(302, &[("Location", location)], ""),
            reply(200, "{}"),
        ]);
        client.set_credentials(None, Some("token-123".to_string()));
        assert!(
            client.execute_raw_json("GET", "/v1/login", None).is_err(),
            "{location:?}"
        );
        assert_eq!(transport.requests().len(), 1, "{location:?}");
    }
}

#[test]
fn redirect_loops_are_cut_off() {
    let looping = || reply_with(302, &[("Location", "/v1/loop")], "");
    let (client, transport) = client_with(vec![looping(), looping(), looping(), looping()]);
    let error = client
        .execute_raw_json("GET", "/v1/loop", None)
        .unwrap_err();
    assert!(error.to_string().contains("Too many redirects"));
    assert_eq!(transport.requests().len(), MAX_SAME_ORIGIN_REDIRECTS + 1);
}

#[test]
fn redirect_without_location_is_an_error_status() {
    let (client, _) = client_with(vec![reply(302, "")]);
    let error = client
        .execute_raw_json("GET", "/v1/login", None)
        .unwrap_err();
    assert!(matches!(error, NytheError::ApiError { status: 302, .. }));
}

#[test]
fn authorization_style_follows_the_session_type() {
    let (client, transport) = client_with(vec![reply(200, "{}"), reply(200, "{}")]);
    client.set_credentials(None, Some("cookie:abc123".to_string()));
    client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap();
    client.set_credentials(None, Some("bearer-token".to_string()));
    client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap();

    let requests = transport.requests();
    assert_eq!(requests[0].url, format!("{BASE}/v1/aliases"));
    assert_eq!(requests[0].header("cookie"), Some("authn=abc123"));
    assert!(requests[0].header("authorization").is_none());
    assert_eq!(requests[1].url, format!("{BASE}/v1/api/aliases"));
    assert_eq!(
        requests[1].header("authorization"),
        Some("Bearer bearer-token")
    );
    assert!(requests[1].header("cookie").is_none());
}

#[test]
fn malformed_stored_tokens_are_rejected_before_sending() {
    for token in ["bad token", "line\r\nbreak: x", "cookie:a;b", "cookie:a b"] {
        let (client, transport) = client_with(Vec::new());
        client.set_credentials(None, Some(token.to_string()));
        let error = client
            .execute_raw_json("GET", "/v1/api/aliases", None)
            .unwrap_err();
        assert!(matches!(error, NytheError::Unauthorized(_)), "{token:?}");
        assert!(transport.requests().is_empty(), "{token:?}");
    }
}

#[test]
fn raw_requests_without_a_session_send_no_credentials() {
    let (client, transport) = client_with(vec![reply(200, "{}")]);
    client
        .execute_raw_json("POST", "/v1/resetpassword", Some("{}"))
        .unwrap();
    let request = &transport.requests()[0];
    assert!(request.header("authorization").is_none());
    assert!(request.header("cookie").is_none());
    assert_eq!(request.header("content-type"), Some("application/json"));
}

#[test]
fn raw_responses_are_normalised_to_json() {
    let (client, _) = client_with(vec![
        reply(200, ""),
        reply(200, "a,b\n1,2"),
        reply(200, "[1,2]"),
    ]);
    assert_eq!(
        client.execute_raw_json("GET", "/v1/x", None).unwrap()["message"],
        "OK"
    );
    assert_eq!(
        client.execute_raw_json("GET", "/v1/x", None).unwrap()["text"],
        "a,b\n1,2"
    );
    assert!(client
        .execute_raw_json("GET", "/v1/x", None)
        .unwrap()
        .is_array());
}

#[test]
fn test_html_error_body_sanitization_and_codes() {
    let nginx_405 = "<html>\r\n<head><title>405 Not Allowed</title></head>\r\n<body>\r\n<center><h1>405 Not Allowed</h1></center>\r\n<hr><center>nginx</center>\r\n</body>\r\n</html>";
    let err = NytheClient::parse_error_body(405, nginx_405);
    let msg = err.to_string();
    assert!(!msg.contains("<html>"));
    assert!(msg.contains("405 Not Allowed"));

    let totp_err = NytheClient::parse_error_body(
        400,
        r#"{"message":"Two-factor authentication is required to continue.","code":70001}"#,
    );
    assert_eq!(totp_err.error_code(), Some(70001));
}

#[test]
fn error_bodies_map_to_typed_errors() {
    assert!(matches!(
        NytheClient::parse_error_body(401, r#"{"error":"nope"}"#),
        NytheError::Unauthorized(m) if m == "nope"
    ));
    assert!(matches!(
        NytheClient::parse_error_body(429, r#"{"message":"slow down"}"#),
        NytheError::RateLimited(m) if m == "slow down"
    ));
    let step_up = NytheClient::parse_error_body(403, r#"{"error":"verify","code":80001}"#);
    assert!(matches!(step_up, NytheError::StepUpRequired(_)));
    assert_eq!(step_up.error_code(), Some(80001));
    assert!(matches!(
        NytheClient::parse_error_body(502, ""),
        NytheError::ApiError { status: 502, message } if message == "HTTP 502"
    ));
    assert!(matches!(
        NytheClient::parse_error_body(500, "plain failure text"),
        NytheError::ApiError { message, .. } if message == "plain failure text"
    ));
    assert!(matches!(
        NytheClient::parse_error_body(500, r#"{"error":"","message":"fallback"}"#),
        NytheError::ApiError { message, .. } if message == "fallback"
    ));
    assert!(matches!(
        NytheClient::parse_error_body(500, r#"{"code":"not-a-number","error":"e"}"#),
        NytheError::ApiError { message, .. } if message == "e"
    ));
}

#[test]
fn oversized_error_bodies_are_truncated() {
    let huge = "x".repeat(5000);
    let message = NytheClient::parse_error_body(500, &huge).to_string();
    assert!(message.chars().count() < 400);
    let html = format!("<html><body>{}</body></html>", "y ".repeat(2000));
    let message = NytheClient::parse_error_body(500, &html).to_string();
    assert!(message.chars().count() < 400);
    for field in ["error", "message"] {
        let json = format!(r#"{{"{field}":"{}"}}"#, "z".repeat(5000));
        let message = NytheClient::parse_error_body(500, &json).to_string();
        assert!(message.chars().count() < 400, "{field}");
    }
}

#[test]
fn only_markup_documents_count_as_html() {
    assert!(is_html_body("<!DOCTYPE html><html></html>"));
    assert!(is_html_body("  \n<HTML><BODY>x</BODY></HTML>"));
    assert!(is_html_body("<?xml version=\"1.0\"?><head></head>"));
    assert!(!is_html_body(r#"{"description":"<body>"}"#));
    assert!(!is_html_body(r#"["<head>"]"#));
    assert!(!is_html_body("plain text with <body> inside"));
    assert!(!is_html_body(""));
}

#[test]
fn json_mentioning_markup_is_not_retried_as_html() {
    let (client, transport) =
        client_with(vec![reply(200, r#"{"token":"tok-9","domain":"<body>"}"#)]);
    let auth = client.authenticate(VALID_KEY).unwrap();
    assert_eq!(auth.domain, "<body>");
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn a_meaningful_error_from_the_first_route_survives_a_bare_404_on_the_alternate() {
    let (client, transport) = client_with(vec![
        reply(404, r#"{"error":"alias not found"}"#),
        reply(404, "404 page not found"),
    ]);
    client.set_credentials(None, Some("token-123".to_string()));
    let error = client
        .execute_raw_json("DELETE", "/v1/api/alias/abc", None)
        .unwrap_err();
    assert!(
        matches!(&error, NytheError::ApiError { status: 404, message } if message == "alias not found"),
        "{error}"
    );
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn two_api_errors_report_the_last_route() {
    let (client, _) = client_with(vec![
        reply(404, r#"{"error":"first"}"#),
        reply(404, r#"{"error":"second"}"#),
    ]);
    client.set_credentials(None, Some("token-123".to_string()));
    let error = client
        .execute_raw_json("DELETE", "/v1/api/alias/abc", None)
        .unwrap_err();
    assert!(
        matches!(&error, NytheError::ApiError { status: 404, message } if message == "second"),
        "{error}"
    );
}

#[test]
fn transport_debug_output_hides_credentials_and_bodies() {
    let request = HttpRequest {
        method: "GET".to_string(),
        url: BASE.to_string(),
        headers: vec![
            (
                "Authorization".to_string(),
                "Bearer super-token".to_string(),
            ),
            ("cookie".to_string(), "authn=super-cookie".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ],
        body: Some(b"super-body".to_vec()),
        timeout: API_TIMEOUT,
    };
    let rendered = format!("{request:?}");
    assert!(!rendered.contains("super-"), "{rendered}");
    assert!(rendered.contains("Authorization: <redacted>"));
    assert!(rendered.contains("cookie: <redacted>"));
    assert!(rendered.contains("Accept: application/json"));

    let response = HttpResponse {
        status: 200,
        headers: vec![(
            "Set-Cookie".to_string(),
            "authn=super-cookie; Path=/".to_string(),
        )],
        body: r#"{"token":"super-token"}"#.to_string(),
    };
    let rendered = format!("{response:?}");
    assert!(!rendered.contains("super-"), "{rendered}");
    assert!(rendered.contains("Set-Cookie: <redacted>"));
}

#[test]
fn cookie_login_sets_the_session_and_posts_json_without_credentials() {
    let (client, transport) = client_with(vec![
        reply_with(
            200,
            &[("Set-Cookie", "authn=abc123; Path=/; HttpOnly; Secure")],
            "{}",
        ),
        reply(500, "{}"),
    ]);
    let auth = client
        .login_with_credentials(" user@example.org ", "pw", " 123456 ")
        .unwrap();
    assert_eq!(auth.token, "cookie:abc123");
    assert_eq!(client.current_token().as_deref(), Some("cookie:abc123"));
    assert!(client.is_web_cookie_session());

    let login = &transport.requests()[0];
    assert_eq!(login.url, format!("{BASE}/v1/login"));
    assert_eq!(login.method, "POST");
    assert!(login.header("authorization").is_none());
    assert!(login.header("cookie").is_none());
    let sent = body_json(login);
    assert_eq!(sent["email"], "user@example.org");
    assert_eq!(sent["password"], "pw");
    assert_eq!(sent["otp"], "123456");
    assert_eq!(sent["remember"], true);
}

#[test]
fn login_without_session_cookie_is_unauthorized() {
    let (client, _) = client_with(vec![reply(200, "{}")]);
    let error = client
        .login_with_credentials("user@example.org", "pw", "")
        .unwrap_err();
    assert!(matches!(error, NytheError::Unauthorized(_)));
    assert!(client.current_token().is_none());
}

#[test]
fn login_rejects_blank_input_without_a_request() {
    let (client, transport) = client_with(Vec::new());
    assert!(client.login_with_credentials("  ", "pw", "").is_err());
    assert!(client.login_with_credentials("a@b.c", "", "").is_err());
    assert!(transport.requests().is_empty());
}

#[test]
fn totp_challenge_is_surfaced_with_its_code() {
    let (client, _) = client_with(vec![reply(
        400,
        r#"{"message":"Two-factor authentication is required to continue.","code":70001}"#,
    )]);
    let error = client
        .login_with_credentials("user@example.org", "pw", "")
        .unwrap_err();
    assert!(matches!(error, NytheError::TotpRequired(_)));
    assert_eq!(error.error_code(), Some(70001));
}

#[test]
fn passkey_begin_for_an_email_falls_back_to_the_discoverable_flow() {
    let (client, transport) = client_with(vec![
        reply(500, r#"{"error":"unknown"}"#),
        reply_with(
            200,
            &[("Set-Cookie", "authntemp=tmp1; Path=/")],
            r#"{"publicKey":{"challenge":"c"}}"#,
        ),
    ]);
    let begin = client.passkey_login_begin("user@example.org").unwrap();
    assert_eq!(begin["discoverable"], true);
    assert_eq!(begin["ceremony_cookie"], "tmp1");
    assert_eq!(begin["options"]["publicKey"]["challenge"], "c");

    let requests = transport.requests();
    assert_eq!(requests[0].url, format!("{BASE}/v1/login/begin"));
    assert_eq!(requests[1].url, format!("{BASE}/v1/login/passkey/begin"));
    assert_eq!(body_json(&requests[0])["email"], "user@example.org");
    assert!(body_json(&requests[1]).get("email").is_none());
}

#[test]
fn passkey_begin_discoverable_failure_is_reported() {
    let (client, transport) = client_with(vec![reply(500, r#"{"error":"down"}"#)]);
    let error = client.passkey_login_begin("").unwrap_err();
    assert!(matches!(error, NytheError::ApiError { status: 500, .. }));
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn passkey_finish_sets_the_cookie_session_and_forwards_the_ceremony_cookie() {
    let (client, transport) = client_with(vec![
        reply_with(
            200,
            &[("Set-Cookie", "authn=sess9; Path=/")],
            r#"{"email":"me@example.org"}"#,
        ),
        reply(500, "{}"),
    ]);
    let auth = client
        .passkey_login_finish("tmp1", r#"{"id":"cred"}"#, true, "fallback@example.org")
        .unwrap();
    assert_eq!(auth.token, "cookie:sess9");
    assert_eq!(auth.recipient, "me@example.org");

    let finish = &transport.requests()[0];
    assert_eq!(finish.url, format!("{BASE}/v1/login/passkey/finish"));
    assert_eq!(finish.header("cookie"), Some("authntemp=tmp1"));
    assert_eq!(finish.body.as_deref(), Some(br#"{"id":"cred"}"#.as_slice()));
}

#[test]
fn passkey_finish_rejects_a_malformed_ceremony_cookie() {
    let (client, transport) = client_with(Vec::new());
    let error = client
        .passkey_login_finish("a;authn=evil", "{}", true, "")
        .unwrap_err();
    assert!(matches!(error, NytheError::Unauthorized(_)));
    assert!(transport.requests().is_empty());
}

#[test]
fn passkey_registration_requires_a_cookie_session() {
    let (client, transport) = client_with(Vec::new());
    assert!(matches!(
        client.passkey_register_begin(),
        Err(NytheError::Unauthorized(_))
    ));
    client.set_credentials(None, Some("api-key-token".to_string()));
    assert!(matches!(
        client.passkey_register_begin(),
        Err(NytheError::Unauthorized(_))
    ));
    assert!(matches!(
        client.passkey_register_finish("", "{}"),
        Err(NytheError::Unauthorized(_))
    ));
    assert!(transport.requests().is_empty());
}

#[test]
fn passkey_registration_roundtrip_updates_the_cookie() {
    let (client, transport) = client_with(vec![
        reply_with(
            200,
            &[("Set-Cookie", "authntemp=reg1; Path=/")],
            r#"{"publicKey":{}}"#,
        ),
        reply_with(200, &[("Set-Cookie", "authn=renewed; Path=/")], ""),
    ]);
    client.set_credentials(None, Some("cookie:old".to_string()));
    let begin = client.passkey_register_begin().unwrap();
    assert_eq!(begin["ceremony_cookie"], "reg1");
    let finished = client
        .passkey_register_finish("reg1", r#"{"id":"x"}"#)
        .unwrap();
    assert_eq!(finished["message"], "OK");
    assert_eq!(client.current_token().as_deref(), Some("cookie:renewed"));

    let requests = transport.requests();
    assert_eq!(requests[0].header("cookie"), Some("authn=old"));
    assert_eq!(
        requests[1].header("cookie"),
        Some("authn=old; authntemp=reg1")
    );
}

#[test]
fn csv_import_sends_multipart_with_a_fresh_random_boundary() {
    let (client, transport) = client_with(vec![
        reply(200, r#"{"imported":1}"#),
        reply(200, r#"{"imported":1}"#),
    ]);
    client.set_credentials(None, Some("cookie:sess-123".to_string()));
    let result = client.import_aliases_csv("a,b\n1,2").unwrap();
    assert_eq!(result["imported"], 1);
    client.import_aliases_csv("a,b\n1,2").unwrap();

    let requests = transport.requests();
    assert_eq!(requests[0].url, format!("{BASE}/v1/aliases/import"));
    let content_type = requests[0].header("content-type").unwrap();
    let boundary = content_type.split("boundary=").nth(1).unwrap();
    let body = String::from_utf8(requests[0].body.clone().unwrap()).unwrap();
    assert!(body.starts_with(&format!("--{boundary}\r\n")));
    assert!(body.contains("name=\"file\"; filename=\"aliases.csv\""));
    assert!(body.contains("a,b\n1,2"));
    assert!(body.ends_with(&format!("--{boundary}--\r\n")));
    let other = requests[1].header("content-type").unwrap();
    assert_ne!(content_type, other);
}

#[test]
fn csv_import_rejects_empty_input_without_a_request() {
    let (client, transport) = client_with(Vec::new());
    assert!(client.import_aliases_csv("  \n ").is_err());
    assert!(transport.requests().is_empty());
}

#[test]
fn alias_ids_are_encoded_into_a_single_path_segment() {
    let (client, transport) = client_with(vec![reply(200, "{}")]);
    client.set_credentials(None, Some("token-123".to_string()));
    client.delete_alias("../../v1/api/logout").unwrap();
    let requests = transport.requests();
    assert_eq!(
        requests[0].url,
        format!("{BASE}/v1/api/alias/..%2F..%2Fv1%2Fapi%2Flogout")
    );
    assert_eq!(requests[0].method, "DELETE");
}

#[test]
fn ids_that_would_collapse_the_path_are_rejected_before_sending() {
    let (client, transport) = client_with(Vec::new());
    client.set_credentials(None, Some("token-123".to_string()));
    for id in ["..", ".", ""] {
        assert!(
            matches!(client.delete_alias(id), Err(NytheError::InvalidBaseUrl(_))),
            "delete {id:?}"
        );
        assert!(
            matches!(
                client.pin_alias(id, true),
                Err(NytheError::InvalidBaseUrl(_))
            ),
            "pin {id:?}"
        );
    }
    assert!(transport.requests().is_empty());
}

#[test]
fn logout_clears_credentials_even_when_the_server_fails() {
    let (client, _) = client_with(vec![reply(500, "{}")]);
    client.set_credentials(Some(VALID_KEY.to_string()), Some("token-123".to_string()));
    assert!(client.logout().is_err());
    assert!(client.current_token().is_none());
}

#[test]
fn logout_for_cookie_sessions_uses_the_user_scope() {
    let (client, transport) = client_with(vec![reply(200, "{}")]);
    client.set_credentials(None, Some("cookie:abc".to_string()));
    client.logout().unwrap();
    let request = &transport.requests()[0];
    assert_eq!(request.url, format!("{BASE}/v1/user/logout"));
    assert_eq!(request.method, "POST");
    assert!(client.current_token().is_none());
}

#[test]
fn livez_reports_health_and_errors() {
    let (client, transport) = client_with(vec![reply(200, "ok"), reply(503, "")]);
    assert!(client.check_livez().unwrap());
    assert!(client.check_livez().is_err());
    let requests = transport.requests();
    assert_eq!(requests[0].url, format!("{BASE}/livez"));
    assert!(requests[0].header("authorization").is_none());
}

#[test]
fn authenticate_validates_the_key_before_any_request() {
    let (client, transport) = client_with(Vec::new());
    assert!(matches!(
        client.authenticate("short"),
        Err(NytheError::InvalidAccessKey(_))
    ));
    assert!(transport.requests().is_empty());
}

#[test]
fn authenticate_retries_the_alternate_path_when_html_is_returned() {
    let (client, transport) = client_with(vec![
        reply(200, "<!doctype html><html><body>app</body></html>"),
        reply(200, r#"{"token":"tok-1","domain":"mailx.net"}"#),
    ]);
    let auth = client.authenticate(VALID_KEY).unwrap();
    assert_eq!(auth.token, "tok-1");
    assert_eq!(client.current_token().as_deref(), Some("tok-1"));

    let requests = transport.requests();
    assert_eq!(requests[0].url, format!("{BASE}/v1/api/authenticate"));
    assert_eq!(requests[1].url, format!("{BASE}/api/v1/authenticate"));
    assert_eq!(body_json(&requests[0])["access_key"], VALID_KEY);
}

#[test]
fn authenticate_without_a_usable_token_is_unauthorized() {
    for body in [
        "{}",
        r#"{"error":"invalid key"}"#,
        r#"{"token":""}"#,
        r#"{"token":null}"#,
        r#"{"token":"has space"}"#,
    ] {
        let (client, _) = client_with(vec![reply(200, body)]);
        let result = client.authenticate(VALID_KEY);
        assert!(matches!(result, Err(NytheError::Unauthorized(_))), "{body}");
        assert!(client.current_token().is_none(), "{body}");
    }
}

#[test]
fn expired_api_key_sessions_reauthenticate_once() {
    let (client, transport) = client_with(vec![
        reply(401, r#"{"error":"expired"}"#),
        reply(200, r#"{"token":"tok-2"}"#),
        reply(200, r#"{"deleted":true}"#),
    ]);
    client.set_credentials(Some(VALID_KEY.to_string()), Some("tok-1".to_string()));
    let value = client.delete_alias("alias-1").unwrap();
    assert_eq!(value["deleted"], true);

    let requests = transport.requests();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].header("authorization"), Some("Bearer tok-1"));
    assert_eq!(requests[1].url, format!("{BASE}/v1/api/authenticate"));
    assert_eq!(requests[2].header("authorization"), Some("Bearer tok-2"));
}

#[test]
fn cookie_sessions_do_not_reauthenticate_on_401() {
    let (client, transport) = client_with(vec![reply(401, r#"{"error":"expired"}"#)]);
    client.set_credentials(Some(VALID_KEY.to_string()), Some("cookie:abc".to_string()));
    let error = client.delete_alias("alias-1").unwrap_err();
    assert!(matches!(error, NytheError::Unauthorized(_)));
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn failed_reauthentication_reports_the_original_401() {
    let (client, transport) = client_with(vec![
        reply(401, r#"{"error":"expired"}"#),
        reply(401, r#"{"error":"revoked"}"#),
    ]);
    client.set_credentials(Some(VALID_KEY.to_string()), Some("tok-1".to_string()));
    let error = client.delete_alias("alias-1").unwrap_err();
    assert!(matches!(error, NytheError::Unauthorized(m) if m == "expired"));
    assert_eq!(transport.requests().len(), 2);
}

#[test]
fn authenticated_calls_without_a_session_fail_fast() {
    let (client, transport) = client_with(Vec::new());
    assert!(matches!(
        client.delete_alias("alias-1"),
        Err(NytheError::Unauthorized(_))
    ));
    assert!(transport.requests().is_empty());
}

#[test]
fn empty_success_bodies_are_accepted_for_json_values() {
    let (client, _) = client_with(vec![reply(204, "")]);
    client.set_credentials(None, Some("token-123".to_string()));
    assert!(client.delete_alias("alias-1").is_ok());
}

#[test]
fn unparsable_success_bodies_are_serialization_errors() {
    let (client, _) = client_with(vec![reply(200, "definitely not json")]);
    client.set_credentials(None, Some("token-123".to_string()));
    assert!(matches!(
        client.delete_alias("alias-1"),
        Err(NytheError::SerializationError(_))
    ));
}

#[test]
fn public_endpoints_never_receive_session_credentials() {
    let (client, transport) = client_with(vec![reply(200, "[]"), reply(200, "{}")]);
    client.set_credentials(None, Some("cookie:secret-sess".to_string()));
    client
        .execute_raw_json("GET", "/v1/announcements", None)
        .unwrap();
    client
        .execute_raw_json("POST", "/v1/initiatepasswordreset", Some("{}"))
        .unwrap();
    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    for req in &requests {
        assert!(req.header("authorization").is_none());
        assert!(req.header("cookie").is_none());
    }
}

#[test]
fn bounded_body_reader_rejects_oversized_payloads() {
    let ok_data = vec![b'a'; 64];
    let read_exact = read_bounded_body(ok_data.as_slice(), 64).unwrap();
    assert_eq!(read_exact.len(), 64);

    let too_large = vec![b'b'; 65];
    let err = read_bounded_body(too_large.as_slice(), 64).unwrap_err();
    assert!(err.to_string().contains("exceeded"));
    assert_eq!(MAX_BODY_BYTES, 10 * 1024 * 1024);
}

#[test]
fn http_status_error_codes_are_exposed_for_callers() {
    let e401 = NytheClient::parse_error_body(401, "");
    let e403 = NytheClient::parse_error_body(403, r#"{"error":"denied"}"#);
    let e429 = NytheClient::parse_error_body(429, "Too Many Requests");
    assert_eq!(e401.error_code(), Some(401));
    assert_eq!(e403.error_code(), Some(403));
    assert_eq!(e429.error_code(), Some(429));
}

#[test]
fn concurrent_401_reauth_is_single_flight() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SingleFlightTransport {
        barrier: std::sync::Barrier,
        auth_calls: AtomicUsize,
    }

    impl Transport for SingleFlightTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
            if request.url.ends_with("/v1/api/authenticate") {
                self.auth_calls.fetch_add(1, Ordering::SeqCst);
                return Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: r#"{"token":"tok-fresh"}"#.to_string(),
                });
            }
            if request.header("authorization") == Some("Bearer tok-old") {
                self.barrier.wait();
                return Ok(HttpResponse {
                    status: 401,
                    headers: Vec::new(),
                    body: r#"{"error":"expired"}"#.to_string(),
                });
            }
            assert_eq!(request.header("authorization"), Some("Bearer tok-fresh"));
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: r#"{"deleted":true}"#.to_string(),
            })
        }
    }

    let transport = Arc::new(SingleFlightTransport {
        barrier: std::sync::Barrier::new(4),
        auth_calls: AtomicUsize::new(0),
    });
    let client = NytheClient::with_transport(BASE, false, transport.clone()).unwrap();
    client.set_credentials(Some(VALID_KEY.to_string()), Some("tok-old".to_string()));

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let c = client.clone();
            std::thread::spawn(move || c.delete_alias("alias-1").unwrap())
        })
        .collect();
    for h in handles {
        let val = h.join().unwrap();
        assert_eq!(val["deleted"], true);
    }
    assert_eq!(transport.auth_calls.load(Ordering::SeqCst), 1);
    assert_eq!(client.current_token().as_deref(), Some("tok-fresh"));
}

#[test]
fn access_key_session_blocks_web_only_routes_before_network() {
    let (client, transport) = client_with(vec![reply(200, r#"{"aliases":[]}"#)]);
    client.set_credentials(Some(VALID_KEY.to_string()), Some("bearer-tok".to_string()));

    for blocked in [
        "/v1/user/stats",
        "/v1/recipients",
        "/v1/rules",
        "/v1/domains",
        "/v1/sub",
        "/v1/alias/a1/pause",
    ] {
        let err = client.execute_raw_json("GET", blocked, None).unwrap_err();
        assert!(
            matches!(err, NytheError::WebSessionRequired(_)),
            "expected WebSessionRequired for {blocked}, got {err:?}"
        );
    }
    assert!(matches!(
        client.import_aliases_csv("a,b\n1,2"),
        Err(NytheError::WebSessionRequired(_))
    ));
    assert!(transport.requests().is_empty());

    let ok = client
        .execute_raw_json("GET", "/v1/api/aliases", None)
        .unwrap();
    assert!(ok.get("aliases").is_some());
    assert_eq!(transport.requests().len(), 1);
}

#[test]
fn step_up_passkey_begin_and_finish_send_session_and_ceremony_cookies() {
    let (client, transport) = client_with(vec![
        reply_with(
            200,
            &[(
                "Set-Cookie",
                "authntemp=stepup-ceremony-1; Path=/; HttpOnly",
            )],
            r#"{"publicKey":{"challenge":"abc123"}}"#,
        ),
        reply(200, r#"{"message":"Verification successful."}"#),
    ]);
    client.set_credentials(None, Some("cookie:web-sess-9".to_string()));

    let begin = client.step_up_passkey_begin().unwrap();
    assert_eq!(begin["ceremony_cookie"], "stepup-ceremony-1");
    assert_eq!(begin["options"]["publicKey"]["challenge"], "abc123");

    let finish = client
        .step_up_passkey_finish("stepup-ceremony-1", r#"{"id":"cred-1"}"#)
        .unwrap();
    assert_eq!(finish["message"], "Verification successful.");

    let requests = transport.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        requests[0].url,
        format!("{BASE}/v1/user/stepup/passkey/begin")
    );
    assert_eq!(requests[0].header("cookie"), Some("authn=web-sess-9"));
    assert_eq!(
        requests[1].url,
        format!("{BASE}/v1/user/stepup/passkey/finish")
    );
    assert_eq!(
        requests[1].header("cookie"),
        Some("authn=web-sess-9; authntemp=stepup-ceremony-1")
    );
}

#[test]
fn step_up_password_requires_cookie_session_and_non_empty_password() {
    let (client, transport) = client_with(vec![reply(
        200,
        r#"{"message":"Verification successful."}"#,
    )]);
    client.set_credentials(None, Some("bearer-only".to_string()));
    assert!(client.step_up_password("secret").is_err());
    assert!(transport.requests().is_empty());

    client.set_credentials(None, Some("cookie:web-sess-2".to_string()));
    assert!(client.step_up_password("").is_err());
    let ok = client.step_up_password("my-secret").unwrap();
    assert_eq!(ok["message"], "Verification successful.");
    let reqs = transport.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].url, format!("{BASE}/v1/user/stepup/password"));
    assert_eq!(body_json(&reqs[0])["password"], "my-secret");
}
