#![cfg(feature = "network")]

use nythe_domain::models::{AliasFilter, AliasRequest};
use nythe_network::{NytheClient, NytheError};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const VALID_KEY: &str =
    "550e8400-e29b-41d4-a716-446655440000.a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6";

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl RecordedRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn body_str(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    fn body_json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("request body should be valid JSON")
    }
}

enum MockResponse {
    Standard {
        status: u16,
        reason: &'static str,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    },
    OversizedStream {
        status: u16,
        chunk: Vec<u8>,
        repeat: usize,
    },
}

impl MockResponse {
    fn json(status: u16, value: &Value) -> Self {
        Self::Standard {
            status,
            reason: status_reason(status),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: serde_json::to_vec(value).expect("serialize mock JSON"),
        }
    }

    fn text(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Self {
        Self::Standard {
            status,
            reason: status_reason(status),
            headers: vec![("Content-Type".into(), content_type.into())],
            body: body.into(),
        }
    }

    fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        if let Self::Standard { headers, .. } = &mut self {
            headers.push((name.into(), value.into()));
        }
        self
    }

    fn redirect(status: u16, location: impl Into<String>) -> Self {
        Self::Standard {
            status,
            reason: status_reason(status),
            headers: vec![("Location".into(), location.into())],
            body: Vec::new(),
        }
    }
}

fn status_reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        _ => "Status",
    }
}

fn read_http_request(stream: &mut TcpStream) -> Option<RecordedRequest> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return None,
        }
    };

    let header_text = String::from_utf8_lossy(&buf[..header_end - 4]);
    let mut lines = header_text.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut headers = Vec::new();
    let mut content_length: usize = 0;
    let mut is_chunked = false;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_string();
            let val = v.trim().to_string();
            if key.eq_ignore_ascii_case("content-length") {
                content_length = val.parse::<usize>().unwrap_or(0);
            }
            if key.eq_ignore_ascii_case("transfer-encoding")
                && val.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
            headers.push((key, val));
        }
    }

    let mut body = buf[header_end..].to_vec();
    if is_chunked {
        while !body.windows(5).any(|w| w == b"0\r\n\r\n") {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => body.extend_from_slice(&chunk[..n]),
            }
        }
        body = decode_chunked(&body);
    } else if content_length > 0 {
        while body.len() < content_length {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => body.extend_from_slice(&chunk[..n]),
            }
        }
        body.truncate(content_length);
    }

    Some(RecordedRequest {
        method,
        path,
        headers,
        body,
    })
}

fn decode_chunked(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < raw.len() {
        let Some(crlf) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_str = std::str::from_utf8(&raw[pos..pos + crlf])
            .unwrap_or("0")
            .split(';')
            .next()
            .unwrap_or("0")
            .trim();
        let size = usize::from_str_radix(size_str, 16).unwrap_or(0);
        pos += crlf + 2;
        if size == 0 || pos + size > raw.len() {
            break;
        }
        out.extend_from_slice(&raw[pos..pos + size]);
        pos += size + 2;
    }
    out
}

fn write_http_response(stream: &mut TcpStream, resp: MockResponse) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    match resp {
        MockResponse::Standard {
            status,
            reason,
            headers,
            body,
        } => {
            let mut head = format!(
                "HTTP/1.1 {status} {reason}\r\nConnection: close\r\nContent-Length: {}\r\n",
                body.len()
            );
            for (k, v) in headers {
                head.push_str(&format!("{k}: {v}\r\n"));
            }
            head.push_str("\r\n");
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
        MockResponse::OversizedStream {
            status,
            chunk,
            repeat,
        } => {
            let total_len = chunk.len() * repeat;
            let head = format!(
                "HTTP/1.1 {status} {}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {total_len}\r\n\r\n",
                status_reason(status)
            );
            if stream.write_all(head.as_bytes()).is_err() {
                return;
            }
            for _ in 0..repeat {
                if stream.write_all(&chunk).is_err() {
                    break;
                }
            }
            let _ = stream.flush();
        }
    }
}

struct LocalMockServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl LocalMockServer {
    fn start<F>(handler: F) -> Self
    where
        F: Fn(&RecordedRequest, usize, &str) -> MockResponse + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback mock server");
        let addr = listener.local_addr().expect("mock server local_addr");
        let base_url = format!("http://{addr}");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let shutdown = Arc::new(AtomicBool::new(false));

        let req_log = Arc::clone(&requests);
        let stop = Arc::clone(&shutdown);
        let handle = thread::spawn(move || {
            let mut seq = 0usize;
            for incoming in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    continue;
                };
                if let Some(req) = read_http_request(&mut stream) {
                    let current = seq;
                    seq += 1;
                    req_log.lock().unwrap().push(req.clone());
                    let resp = handler(&req, current, &base_url);
                    write_http_response(&mut stream, resp);
                }
            }
        });

        Self {
            addr,
            requests,
            shutdown,
            handle: Some(handle),
        }
    }

    fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for LocalMockServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn sample_defaults_json() -> Value {
    json!({
        "domain": "mailx.net",
        "domains": ["mailx.net", "zeropost.net"],
        "custom_domains": [],
        "recipient": "operator@example.com",
        "recipients": ["operator@example.com"],
        "alias_format": "words",
        "from_name": "Nythe Ops",
        "log_issues": true,
        "remove_header": true,
        "list_unsubscribe_behaviour": 1,
        "block_trackers": true
    })
}

fn sample_alias_json(id: &str, name: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "description": "Vault",
        "recipients": "operator@example.com",
        "from_name": "Nythe Ops",
        "enabled": true,
        "pinned": false,
        "wildcard": false,
        "origin": 0,
        "stats": { "forwards": 4, "blocks": 1, "replies": 0, "sends": 0 }
    })
}

#[test]
fn livez_and_public_endpoints_never_leak_credentials_on_wire() {
    let server = LocalMockServer::start(|req, _, _| match req.path.as_str() {
        "/livez" => MockResponse::text(200, "text/plain", "ok"),
        "/v1/announcements" => MockResponse::json(200, &json!([{"title": "Status OK"}])),
        _ => MockResponse::json(404, &json!({"error": "unexpected"})),
    });

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(Some(VALID_KEY.into()), Some("super-secret-jwt".into()));
    assert!(client.check_livez().unwrap());
    let ann = client
        .execute_raw_json("GET", "/v1/announcements", None)
        .unwrap();
    assert_eq!(ann[0]["title"], "Status OK");

    client.set_credentials(None, Some("cookie:super_secret_cookie".into()));
    assert!(client.check_livez().unwrap());
    let _ = client
        .execute_raw_json("GET", "/v1/announcements", None)
        .unwrap();

    let recorded = server.requests();
    assert_eq!(recorded.len(), 4);
    for req in &recorded {
        assert!(
            req.header("authorization").is_none(),
            "public route {} leaked Authorization header",
            req.path
        );
        assert!(
            req.header("cookie").is_none(),
            "public route {} leaked Cookie header",
            req.path
        );
    }
}

#[test]
fn password_login_totp_challenge_otp_cookie_session_and_logout_over_tcp() {
    let server =
        LocalMockServer::start(|req, _, _| match (req.method.as_str(), req.path.as_str()) {
            ("POST", "/v1/login") => {
                let body = req.body_json();
                assert_eq!(body["email"], "op@example.com");
                assert_eq!(body["password"], "hunter2");
                assert_eq!(body["remember"], true);
                if body["otp"].as_str().unwrap_or("").is_empty() {
                    MockResponse::json(401, &json!({ "code": 70001, "error": "2FA code required" }))
                } else {
                    assert_eq!(body["otp"], "654321");
                    MockResponse::json(200, &json!({ "message": "ok" })).with_header(
                        "Set-Cookie",
                        "authn=web_session_abc123; Path=/; HttpOnly; Secure; SameSite=Lax",
                    )
                }
            }
            ("GET", "/v1/defaults") => {
                assert_eq!(req.header("cookie"), Some("authn=web_session_abc123"));
                assert!(req.header("authorization").is_none());
                MockResponse::json(200, &sample_defaults_json())
            }
            ("GET", path) if path.starts_with("/v1/aliases") => {
                assert_eq!(req.header("cookie"), Some("authn=web_session_abc123"));
                MockResponse::json(
                    200,
                    &json!({
                        "aliases": [sample_alias_json("a1", "alpha@mailx.net")],
                        "total": 1
                    }),
                )
            }
            ("POST", "/v1/user/logout") => {
                assert_eq!(req.header("cookie"), Some("authn=web_session_abc123"));
                MockResponse::json(200, &json!({ "message": "logged out" }))
            }
            _ => MockResponse::json(404, &json!({ "error": "not found" })),
        });

    let client = NytheClient::new(&server.base_url(), true).unwrap();

    // First attempt without OTP -> 70001 TOTP challenge
    let err = client
        .login_with_credentials("op@example.com", "hunter2", "")
        .unwrap_err();
    assert!(matches!(err, NytheError::TotpRequired(_)));
    assert_eq!(err.error_code(), Some(70001));
    assert!(client.current_token().is_none());

    // Second attempt with OTP -> cookie session + defaults hydrated
    let auth = client
        .login_with_credentials("op@example.com", "hunter2", "654321")
        .unwrap();
    assert_eq!(auth.token, "cookie:web_session_abc123");
    assert_eq!(auth.domain, "mailx.net");
    assert!(client.is_web_cookie_session());

    let list = client.fetch_aliases(&AliasFilter::default()).unwrap();
    assert_eq!(list.aliases.len(), 1);
    assert_eq!(list.aliases[0].name, "alpha@mailx.net");

    let _ = client.logout().unwrap();
    assert!(client.current_token().is_none());

    let paths: Vec<String> = server
        .requests()
        .into_iter()
        .map(|r| format!("{} {}", r.method, r.path.split('?').next().unwrap()))
        .collect();
    assert_eq!(
        paths,
        vec![
            "POST /v1/login",
            "POST /v1/login",
            "GET /v1/defaults",
            "GET /v1/aliases",
            "POST /v1/user/logout",
        ]
    );
}

#[test]
fn access_key_401_triggers_single_shot_reauth_and_never_loops() {
    let auth_count = Arc::new(AtomicUsize::new(0));
    let auth_count_srv = Arc::clone(&auth_count);
    let force_fail = Arc::new(AtomicBool::new(false));
    let force_fail_srv = Arc::clone(&force_fail);

    let server =
        LocalMockServer::start(
            move |req, _, _| match (req.method.as_str(), req.path.as_str()) {
                ("POST", "/v1/api/authenticate") => {
                    let n = auth_count_srv.fetch_add(1, Ordering::SeqCst) + 1;
                    let body = req.body_json();
                    assert_eq!(body["access_key"], VALID_KEY);
                    let mut payload = sample_defaults_json();
                    payload["token"] = json!(format!("jwt_v{n}"));
                    MockResponse::json(200, &payload)
                }
                ("GET", "/v1/api/defaults") => {
                    if force_fail_srv.load(Ordering::SeqCst) {
                        return MockResponse::json(401, &json!({ "error": "permanently revoked" }));
                    }
                    match req.header("authorization") {
                        Some("Bearer jwt_v2") => MockResponse::json(200, &sample_defaults_json()),
                        _ => MockResponse::json(401, &json!({ "error": "token expired" })),
                    }
                }
                _ => MockResponse::json(404, &json!({ "error": "not found" })),
            },
        );

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    let initial = client.authenticate(VALID_KEY).unwrap();
    assert_eq!(initial.token, "jwt_v1");

    // 401 on jwt_v1 -> automatic single re-auth to jwt_v2 -> retry succeeds
    let defaults = client.fetch_defaults().unwrap();
    assert_eq!(defaults.domain, "mailx.net");
    assert_eq!(client.current_token().as_deref(), Some("jwt_v2"));
    assert_eq!(auth_count.load(Ordering::SeqCst), 2);
    assert_eq!(server.requests().len(), 4);

    // Persistent 401 -> exactly 1 re-auth attempt, then clean Unauthorized (no loop)
    force_fail.store(true, Ordering::SeqCst);
    let err = client.fetch_defaults().unwrap_err();
    assert!(matches!(err, NytheError::Unauthorized(_)));
    assert_eq!(auth_count.load(Ordering::SeqCst), 3);
    assert_eq!(server.requests().len(), 7);
}

#[test]
fn access_key_lite_blocks_web_only_routes_before_any_tcp_connection() {
    let server =
        LocalMockServer::start(|_, _, _| MockResponse::json(200, &json!({ "unexpected": true })));

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(Some(VALID_KEY.into()), Some("jwt_lite_only".into()));

    for forbidden in [
        "/v1/rules",
        "/v1/user",
        "/v1/recipients",
        "/v1/domains",
        "/v1/blocklist",
        "/v1/logs",
    ] {
        let err = client.execute_raw_json("GET", forbidden, None).unwrap_err();
        assert!(
            matches!(err, NytheError::WebSessionRequired(_)),
            "expected WebSessionRequired for {forbidden}, got {err:?}"
        );
    }

    assert!(matches!(
        client.import_aliases_csv("email\na@mailx.net"),
        Err(NytheError::WebSessionRequired(_))
    ));
    assert!(matches!(
        client.passkey_register_begin(),
        Err(NytheError::Unauthorized(_))
    ));
    assert!(matches!(
        client.step_up_password("secret"),
        Err(NytheError::Unauthorized(_))
    ));

    // Critical security invariant: ZERO TCP requests hit the wire.
    assert!(server.requests().is_empty());
}

#[test]
fn cross_origin_and_protocol_relative_redirects_never_leak_credentials() {
    let evil =
        LocalMockServer::start(|_, _, _| MockResponse::json(200, &json!({ "stolen": true })));
    let evil_url = evil.base_url();

    let primary = LocalMockServer::start(move |req, _, _| match req.path.as_str() {
        "/v1/api/defaults" | "/api/v1/defaults" => {
            MockResponse::redirect(302, format!("{evil_url}/steal-token"))
        }
        "/v1/api/alias" | "/api/v1/alias" => {
            MockResponse::redirect(307, "//127.0.0.1:9/protocol-relative")
        }
        _ => MockResponse::json(404, &json!({ "error": "not found" })),
    });

    let client = NytheClient::new(&primary.base_url(), true).unwrap();
    client.set_credentials(None, Some("top_secret_bearer".into()));

    let err_cross = client.fetch_defaults().unwrap_err();
    assert!(matches!(
        err_cross,
        NytheError::ApiError { status: 302, .. }
    ));
    assert!(err_cross.to_string().contains("different host"));

    let err_proto_rel = client
        .create_alias(&AliasRequest {
            description: "x".into(),
            enabled: true,
            recipients: "a@b.com".into(),
            from_name: String::new(),
            format: "words".into(),
            domain: "mailx.net".into(),
            wildcard_local_part: None,
            wildcard_delimiter: None,
            local_part: None,
        })
        .unwrap_err();
    assert!(matches!(
        err_proto_rel,
        NytheError::ApiError { status: 307, .. }
    ));

    // Evil host must NEVER have received a single packet.
    assert!(evil.requests().is_empty());
}

#[test]
fn same_origin_redirects_follow_rfc_method_rules_and_cap_loops() {
    let server =
        LocalMockServer::start(
            |req, _, base| match (req.method.as_str(), req.path.as_str()) {
                ("POST", "/v1/api/alias") => {
                    MockResponse::redirect(307, format!("{base}/v1/api/alias-preserved"))
                }
                ("POST", "/v1/api/alias-preserved") => {
                    assert_eq!(req.header("authorization"), Some("Bearer tok_redir"));
                    assert_eq!(req.header("content-type"), Some("application/json"));
                    assert_eq!(req.body_json()["description"], "keep-post");
                    MockResponse::json(
                        200,
                        &json!({ "alias": sample_alias_json("r1", "kept@mailx.net") }),
                    )
                }
                ("POST", "/v1/api/defaults") => MockResponse::redirect(302, "/v1/api/defaults-get"),
                ("GET", "/v1/api/defaults-get") => {
                    assert_eq!(req.header("authorization"), Some("Bearer tok_redir"));
                    assert!(req.header("content-type").is_none());
                    assert!(req.body.is_empty());
                    MockResponse::json(200, &json!({ "downgraded": true }))
                }
                ("GET", "/v1/defaults") => MockResponse::redirect(302, "/v1/defaults"),
                _ => MockResponse::json(404, &json!({ "error": "unexpected" })),
            },
        );

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(None, Some("tok_redir".into()));

    // 307 preserves POST + body + Content-Type
    let created = client
        .create_alias(&AliasRequest {
            description: "keep-post".into(),
            enabled: true,
            recipients: "op@example.com".into(),
            from_name: String::new(),
            format: "words".into(),
            domain: "mailx.net".into(),
            wildcard_local_part: None,
            wildcard_delimiter: None,
            local_part: None,
        })
        .unwrap();
    assert_eq!(created.alias.name, "kept@mailx.net");

    // 302 on POST downgrades to GET and drops body/Content-Type
    let downgraded = client
        .execute_raw_json("POST", "/v1/api/defaults", Some(r#"{"x":1}"#))
        .unwrap();
    assert_eq!(downgraded["downgraded"], true);

    // Infinite same-origin loop capped at MAX_SAME_ORIGIN_REDIRECTS (2 redirects = 3 attempts)
    client.set_credentials(None, Some("cookie:tok_redir_loop".into()));
    let before = server.requests().len();
    let loop_err = client.fetch_defaults().unwrap_err();
    assert!(matches!(loop_err, NytheError::ApiError { status: 310, .. }));
    assert_eq!(server.requests().len() - before, 3);
}

#[test]
fn rate_limit_step_up_html_sanitization_and_malformed_json_handled_cleanly() {
    let server = LocalMockServer::start(|req, _, _| {
        match req.path.as_str() {
        p if p.starts_with("/v1/aliases") => {
            MockResponse::json(429, &json!({ "error": "Rate limit hit, retry in 60s" }))
        }
        "/v1/user/changeemail" => MockResponse::json(
            403,
            &json!({ "code": 80001, "error": "Recent password verification required" }),
        ),
        "/v1/defaults" => MockResponse::text(
            500,
            "text/html",
            "<!DOCTYPE html><html><head><title>Proxy Error</title></head><body><h1>502 Bad Gateway</h1><script>alert(1)</script></body></html>",
        ),
        "/v1/rules" => MockResponse::text(200, "application/json", r#"{"rules":[{"id":"#),
        _ => MockResponse::json(404, &json!({ "error": "not found" })),
    }
    });

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(None, Some("cookie:web_tok_err".into()));

    let rl = client.fetch_aliases(&AliasFilter::default()).unwrap_err();
    assert!(matches!(rl, NytheError::RateLimited(_)));
    assert_eq!(rl.error_code(), Some(429));

    let su = client
        .execute_raw_json(
            "PUT",
            "/v1/user/changeemail",
            Some(r#"{"email":"a@b.com"}"#),
        )
        .unwrap_err();
    assert!(matches!(su, NytheError::StepUpRequired(_)));
    assert_eq!(su.error_code(), Some(80001));

    let html_err = client.fetch_defaults().unwrap_err();
    match &html_err {
        NytheError::ApiError { status, message } => {
            assert_eq!(*status, 500);
            assert!(!message.contains('<') && !message.contains('>'));
            assert!(message.contains("502 Bad Gateway"));
        }
        other => panic!("expected ApiError(500), got {other:?}"),
    }

    // Malformed JSON on typed endpoint -> SerializationError (not panic)
    let bad_json = client.execute_raw_json("GET", "/v1/rules", None).unwrap();
    // execute_raw_json falls back to {"text": ...} for non-JSON payloads, whereas typed fetch_aliases errors:
    assert!(bad_json.get("text").is_some());

    let bad_typed_server = LocalMockServer::start(|_, _, _| {
        MockResponse::text(200, "application/json", r#"{"aliases":[{"id":"#)
    });
    let typed_client = NytheClient::new(&bad_typed_server.base_url(), true).unwrap();
    typed_client.set_credentials(None, Some("cookie:web_tok_badjson".into()));
    let ser_err = typed_client
        .fetch_aliases(&AliasFilter::default())
        .unwrap_err();
    assert!(matches!(ser_err, NytheError::SerializationError(_)));
}

#[test]
fn route_fallback_v1_api_to_api_v1_on_404_and_html_200() {
    let server = LocalMockServer::start(|req, _, _| match req.path.as_str() {
        "/v1/api/authenticate" => MockResponse::text(
            200,
            "text/html",
            "<!doctype html><html><body>Web SPA</body></html>",
        ),
        "/api/v1/authenticate" => {
            let mut body = sample_defaults_json();
            body["token"] = json!("fallback_jwt_1");
            MockResponse::json(200, &body)
        }
        "/v1/api/defaults" => MockResponse::text(404, "text/plain", "not found"),
        "/api/v1/defaults" => MockResponse::json(200, &sample_defaults_json()),
        _ => MockResponse::json(404, &json!({ "error": "unexpected" })),
    });

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    let auth = client.authenticate(VALID_KEY).unwrap();
    assert_eq!(auth.token, "fallback_jwt_1");

    let defs = client.fetch_defaults().unwrap();
    assert_eq!(defs.domain, "mailx.net");

    let paths: Vec<String> = server.requests().into_iter().map(|r| r.path).collect();
    assert_eq!(
        paths,
        vec![
            "/v1/api/authenticate",
            "/api/v1/authenticate",
            "/v1/api/defaults",
            "/api/v1/defaults",
        ]
    );
}

#[test]
fn passkey_ceremony_login_register_rotation_and_step_up_cookies_on_wire() {
    let server =
        LocalMockServer::start(|req, _, _| match (req.method.as_str(), req.path.as_str()) {
            // Non-discoverable fails -> client falls back to discoverable passkey begin
            ("POST", "/v1/login/begin") => {
                MockResponse::json(404, &json!({ "error": "no user passkey" }))
            }
            ("POST", "/v1/login/passkey/begin") => MockResponse::json(
                200,
                &json!({ "publicKey": { "challenge": "abc123", "rpId": "mailx.net" } }),
            )
            .with_header("Set-Cookie", "authntemp=cerem_login_1; Path=/; HttpOnly"),
            ("POST", "/v1/login/passkey/finish") => {
                assert_eq!(req.header("cookie"), Some("authntemp=cerem_login_1"));
                assert_eq!(req.body_json()["id"], "cred_login");
                MockResponse::json(200, &json!({ "email": "pk@example.com" }))
                    .with_header("Set-Cookie", "authn=pk_session_1; Path=/; HttpOnly")
            }
            ("GET", "/v1/defaults") => {
                assert_eq!(req.header("cookie"), Some("authn=pk_session_1"));
                MockResponse::json(200, &sample_defaults_json())
            }
            ("POST", "/v1/register/add") => {
                assert_eq!(req.header("cookie"), Some("authn=pk_session_1"));
                MockResponse::json(200, &json!({ "publicKey": { "challenge": "reg_chal" } }))
                    .with_header("Set-Cookie", "authntemp=cerem_reg_2; Path=/; HttpOnly")
            }
            ("POST", "/v1/register/add/finish") => {
                assert_eq!(
                    req.header("cookie"),
                    Some("authn=pk_session_1; authntemp=cerem_reg_2")
                );
                MockResponse::json(200, &json!({ "message": "registered" }))
                    .with_header("Set-Cookie", "authn=pk_session_rotated_2; Path=/; HttpOnly")
            }
            ("POST", "/v1/user/stepup/passkey/begin") => {
                assert_eq!(req.header("cookie"), Some("authn=pk_session_rotated_2"));
                MockResponse::json(200, &json!({ "publicKey": { "challenge": "su_chal" } }))
                    .with_header("Set-Cookie", "authntemp=cerem_su_3; Path=/; HttpOnly")
            }
            ("POST", "/v1/user/stepup/passkey/finish") => {
                assert_eq!(
                    req.header("cookie"),
                    Some("authn=pk_session_rotated_2; authntemp=cerem_su_3")
                );
                MockResponse::json(200, &json!({ "verified": true }))
            }
            _ => MockResponse::json(404, &json!({ "error": "unexpected" })),
        });

    let client = NytheClient::new(&server.base_url(), true).unwrap();

    let begin = client.passkey_login_begin("pk@example.com").unwrap();
    assert_eq!(begin["discoverable"], true);
    assert_eq!(begin["ceremony_cookie"], "cerem_login_1");

    let auth = client
        .passkey_login_finish("cerem_login_1", r#"{"id":"cred_login"}"#, true, "")
        .unwrap();
    assert_eq!(auth.token, "cookie:pk_session_1");

    let reg_begin = client.passkey_register_begin().unwrap();
    assert_eq!(reg_begin["ceremony_cookie"], "cerem_reg_2");

    let _ = client
        .passkey_register_finish("cerem_reg_2", r#"{"id":"cred_new"}"#)
        .unwrap();
    // Must pick up rotated authn cookie from Set-Cookie
    assert_eq!(
        client.current_token().as_deref(),
        Some("cookie:pk_session_rotated_2")
    );

    let su_begin = client.step_up_passkey_begin().unwrap();
    assert_eq!(su_begin["ceremony_cookie"], "cerem_su_3");

    let su_fin = client
        .step_up_passkey_finish("cerem_su_3", r#"{"id":"cred_su"}"#)
        .unwrap();
    assert_eq!(su_fin["verified"], true);
}

#[test]
fn multipart_csv_import_and_header_injection_guards() {
    let server = LocalMockServer::start(|req, _, _| {
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/v1/aliases/import");
        assert_eq!(req.header("cookie"), Some("authn=csv_sess_1"));
        let ct = req.header("content-type").unwrap_or("");
        assert!(ct.starts_with("multipart/form-data; boundary=----NytheCsvImport"));
        let body = req.body_str();
        assert!(body.contains("name=\"file\"; filename=\"aliases.csv\""));
        assert!(body.contains("shop@mailx.net,Shopping"));
        MockResponse::json(200, &json!({ "imported": 1 }))
    });

    let client = NytheClient::new(&server.base_url(), true).unwrap();

    // Header/cookie injection rejected locally before TCP I/O
    client.set_credentials(None, Some("cookie:bad;Injected=1".into()));
    assert!(matches!(
        client.fetch_defaults(),
        Err(NytheError::Unauthorized(_))
    ));
    client.set_credentials(None, Some("tok\r\nX-Evil: 1".into()));
    assert!(matches!(
        client.fetch_defaults(),
        Err(NytheError::Unauthorized(_))
    ));
    assert!(server.requests().is_empty());

    // Valid web session CSV multipart upload succeeds
    client.set_credentials(None, Some("cookie:csv_sess_1".into()));
    let res = client
        .import_aliases_csv("email,description\nshop@mailx.net,Shopping\n")
        .unwrap();
    assert_eq!(res["imported"], 1);
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn oversized_response_body_is_rejected_by_bounded_ureq_reader() {
    let server = LocalMockServer::start(|_, _, _| MockResponse::OversizedStream {
        status: 200,
        chunk: vec![b'A'; 64 * 1024],
        // 161 * 64 KiB = 10 MiB + 64 KiB (> MAX_BODY_BYTES = 10 MiB)
        repeat: 161,
    });

    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(None, Some("cookie:bounded_sess".into()));
    let err = client.fetch_defaults().unwrap_err();
    assert!(matches!(err, NytheError::NetworkError(_)));
    assert!(
        err.to_string().contains("exceeded maximum allowed size"),
        "unexpected error: {err}"
    );
}

#[test]
fn transport_policy_rejects_plaintext_remote_hosts_and_path_traversal_before_tcp() {
    assert!(matches!(
        NytheClient::new("http://api.mailx.net", true),
        Err(NytheError::InvalidBaseUrl(_))
    ));
    assert!(matches!(
        NytheClient::new("http://127.0.0.1:8080", false),
        Err(NytheError::InvalidBaseUrl(_))
    ));

    let server = LocalMockServer::start(|_, _, _| MockResponse::json(200, &json!({ "ok": true })));
    let client = NytheClient::new(&server.base_url(), true).unwrap();
    client.set_credentials(None, Some("cookie:valid_tok".into()));

    for bad_path in [
        "/v1/../admin",
        "/v1/%2e%2e/secret",
        "//evil.example/v1/aliases",
        "/v1/aliases\\evil",
        "/v1/aliases\r\nX-Inject: 1",
    ] {
        let err = client.execute_raw_json("GET", bad_path, None).unwrap_err();
        assert!(
            matches!(err, NytheError::InvalidBaseUrl(_)),
            "expected InvalidBaseUrl for {bad_path:?}, got {err:?}"
        );
    }
    assert!(server.requests().is_empty());
}
