#![cfg(feature = "network")]

use nythe_runtime::app_shell::Sheet;
use nythe_runtime::store::AppStore;
use nythe_runtime::workflows::{
    execute_alias_watch_poll_workflow, execute_quick_alias_workflow, read_cached_aliases,
    AliasWatchPollStatus, KeyValueStore, KEY_ACCESS_KEY, KEY_ACCOUNT_EMAIL,
    KEY_ALIAS_WATCH_ENABLED, KEY_AMOLED_DARK, KEY_APP_ICON, KEY_BASE_URL, KEY_BEARER_TOKEN,
    KEY_CACHED_ALIASES, KEY_DEFAULT_DOMAIN, KEY_PREVIOUS_WATCHED_ALIASES, KEY_WATCHED_ALIAS_IDS,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const VALID_KEY: &str =
    "550e8400-e29b-41d4-a716-446655440000.a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5f6";

#[derive(Default)]
struct MemoryKvStore {
    map: Mutex<HashMap<String, String>>,
}

impl MemoryKvStore {
    fn snapshot_map(&self) -> HashMap<String, String> {
        self.map.lock().unwrap().clone()
    }
}

impl KeyValueStore for MemoryKvStore {
    fn get_string(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.map.lock().unwrap().get(key).cloned())
    }

    fn put_string(&self, key: &str, value: &str) -> Result<(), String> {
        self.map
            .lock()
            .unwrap()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete_key(&self, key: &str) -> Result<(), String> {
        self.map.lock().unwrap().remove(key);
        Ok(())
    }
}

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

    fn body_json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

struct MockResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl MockResponse {
    fn json(status: u16, value: &Value) -> Self {
        Self {
            status,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: serde_json::to_vec(value).expect("serialize JSON"),
        }
    }

    fn raw_text(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: body.as_bytes().to_vec(),
        }
    }

    fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

fn read_request(stream: &mut TcpStream) -> Option<RecordedRequest> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    };

    let header_text = String::from_utf8_lossy(&buf[..header_end - 4]);
    let mut lines = header_text.split("\r\n");
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();

    let mut headers = Vec::new();
    let mut content_length = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_string();
            let val = v.trim().to_string();
            if key.eq_ignore_ascii_case("content-length") {
                content_length = val.parse::<usize>().unwrap_or(0);
            }
            headers.push((key, val));
        }
    }

    let mut body = buf[header_end..].to_vec();
    while body.len() < content_length {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
        }
    }
    body.truncate(content_length);

    Some(RecordedRequest {
        method,
        path,
        headers,
        body,
    })
}

fn write_response(stream: &mut TcpStream, resp: MockResponse) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let reason = match resp.status {
        200 => "OK",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Status",
    };
    let mut head = format!(
        "HTTP/1.1 {} {reason}\r\nConnection: close\r\nContent-Length: {}\r\n",
        resp.status,
        resp.body.len()
    );
    for (k, v) in resp.headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&resp.body);
    let _ = stream.flush();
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
        F: Fn(&RecordedRequest) -> MockResponse + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let addr = listener.local_addr().expect("local addr");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let shutdown = Arc::new(AtomicBool::new(false));
        let req_log = Arc::clone(&requests);
        let stop = Arc::clone(&shutdown);

        let handle = thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    continue;
                };
                if let Some(req) = read_request(&mut stream) {
                    req_log.lock().unwrap().push(req.clone());
                    let resp = handler(&req);
                    write_response(&mut stream, resp);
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

fn alias_obj(id: &str, name: &str, enabled: bool, forwards: i64) -> Value {
    json!({
        "id": id,
        "name": name,
        "description": format!("Note for {id}"),
        "recipients": "operator@example.com",
        "from_name": "Nythe",
        "enabled": enabled,
        "pinned": false,
        "wildcard": false,
        "origin": 0,
        "stats": { "forwards": forwards, "blocks": 0, "replies": 0, "sends": 0 }
    })
}

fn defaults_obj() -> Value {
    json!({
        "domain": "mailx.net",
        "domains": ["mailx.net", "zeropost.net"],
        "custom_domains": [
            {
                "id": "cd1",
                "name": "vault.example",
                "enabled": true,
                "mx_verified_at": "2026-01-01T00:00:00Z"
            }
        ],
        "recipient": "operator@example.com",
        "recipients": ["operator@example.com"],
        "alias_format": "words",
        "from_name": "Nythe",
        "log_issues": true,
        "remove_header": true,
        "list_unsubscribe_behaviour": 1,
        "block_trackers": true
    })
}

#[test]
fn web_session_full_lifecycle_totp_pagination_create_rollback_and_logout() {
    let server = LocalMockServer::start(|req| match (req.method.as_str(), req.path.as_str()) {
        ("POST", "/v1/login") => {
            let body = req.body_json();
            if body["otp"].as_str().unwrap_or("").is_empty() {
                MockResponse::json(401, &json!({ "code": 70001, "error": "TOTP required" }))
            } else {
                MockResponse::json(200, &json!({ "ok": true }))
                    .with_header("Set-Cookie", "authn=store_web_tok_1; Path=/; HttpOnly")
            }
        }
        ("GET", "/v1/defaults") => MockResponse::json(200, &defaults_obj()),
        ("GET", p) if p.starts_with("/v1/aliases") && p.contains("page=1") => MockResponse::json(
            200,
            &json!({
                "aliases": [
                    alias_obj("a1", "first@mailx.net", true, 3),
                    alias_obj("a2", "second@mailx.net", true, 1)
                ],
                "total": 3
            }),
        ),
        ("GET", p) if p.starts_with("/v1/aliases") && p.contains("page=2") => MockResponse::json(
            200,
            &json!({
                "aliases": [
                    alias_obj("a2", "second@mailx.net", true, 1),
                    alias_obj("a3", "third@mailx.net", false, 0)
                ],
                "total": 3
            }),
        ),
        ("POST", "/v1/alias") => MockResponse::json(
            200,
            &json!({ "alias": alias_obj("a4", "quick@mailx.net", true, 0) }),
        ),
        // Force server error on alias update to verify optimistic rollback
        ("PUT", "/v1/alias/a1") => {
            MockResponse::json(500, &json!({ "error": "upstream relay error" }))
        }
        ("POST", "/v1/user/logout") => MockResponse::json(200, &json!({ "ok": true })),
        _ => MockResponse::json(404, &json!({ "error": "not found" })),
    });

    let kv = MemoryKvStore::default();
    let mut store = AppStore::new();
    let _ = store.update_theme_pref(
        Some(&kv),
        None,
        None,
        Some(true),
        None,
        None,
        None,
        Some("turkish_turquoise".to_string()),
        None,
        None,
    );

    // 1. Login without OTP -> 70001 TOTP challenge
    let totp = store.login_with_password(&kv, &server.base_url(), "operator@example.com", "pw", "");
    assert!(!totp.ok);
    assert!(totp.requires_totp);
    assert_eq!(totp.error_code, Some(70001));
    assert!(kv.get_string(KEY_BEARER_TOKEN).unwrap().is_none());

    // 2. Login with OTP -> persisted session + defaults
    let logged_in = store.login_with_password(
        &kv,
        &server.base_url(),
        "operator@example.com",
        "pw",
        "123456",
    );
    assert!(logged_in.ok);
    assert!(logged_in.snapshot.is_web_session);
    assert_eq!(
        kv.get_string(KEY_BEARER_TOKEN).unwrap().as_deref(),
        Some("cookie:store_web_tok_1")
    );
    assert!(logged_in
        .snapshot
        .defaults
        .available_domains
        .contains(&"vault.example".to_string()));

    // 3. Paginated refresh_aliases deduplicates a2 across page 1 & 2 and caches all 3
    let refreshed = store.refresh_aliases(&kv);
    assert!(refreshed.ok);
    assert_eq!(refreshed.snapshot.aliases.len(), 3);
    assert_eq!(read_cached_aliases(&kv).len(), 3);

    // 4. Quick alias creation prepends a4 to memory & cache
    let created = store.create_quick_alias(&kv, "Checkout");
    assert!(created.ok);
    assert_eq!(created.created_text, "quick@mailx.net");
    assert_eq!(created.snapshot.aliases[0].id, "a4");
    assert_eq!(read_cached_aliases(&kv)[0].id, "a4");

    // 5. Optimistic toggle rolls back when server returns 500
    let failed_toggle = store.toggle_alias_enabled(&kv, "a1", false);
    assert!(!failed_toggle.ok);
    assert_eq!(failed_toggle.error_code, Some(500));
    let a1 = failed_toggle
        .snapshot
        .aliases
        .iter()
        .find(|a| a.id == "a1")
        .unwrap();
    assert!(a1.enabled, "optimistic toggle must roll back on HTTP 500");

    // 6. Logout wipes secrets & cache while preserving user theme
    let logged_out = store.logout(&kv);
    assert!(logged_out.ok);
    assert!(!logged_out.snapshot.shell.authenticated);
    let persisted = kv.snapshot_map();
    assert!(!persisted.contains_key(KEY_BEARER_TOKEN));
    assert!(!persisted.contains_key(KEY_CACHED_ALIASES));
    assert_eq!(
        persisted.get(KEY_AMOLED_DARK).map(String::as_str),
        Some("true")
    );
    assert_eq!(
        persisted.get(KEY_APP_ICON).map(String::as_str),
        Some("turkish_turquoise")
    );
}

#[test]
fn step_up_auth_80001_challenge_password_elevation_and_retry() {
    let stepped_up = Arc::new(AtomicBool::new(false));
    let stepped_up_srv = Arc::clone(&stepped_up);
    let current_email = Arc::new(Mutex::new("old@example.com".to_string()));
    let current_email_srv = Arc::clone(&current_email);

    let server = LocalMockServer::start(move |req| {
        assert_eq!(req.header("cookie"), Some("authn=stepup_sess_1"));
        match (req.method.as_str(), req.path.as_str()) {
            ("PUT", "/v1/user/changeemail") => {
                if !stepped_up_srv.load(Ordering::SeqCst) {
                    return MockResponse::json(
                        403,
                        &json!({ "code": 80001, "error": "Step-up verification required" }),
                    );
                }
                let next_email = req.body_json()["email"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                *current_email_srv.lock().unwrap() = next_email;
                MockResponse::json(200, &json!({ "message": "Email change initiated" }))
            }
            ("POST", "/v1/user/stepup/password") => {
                assert_eq!(req.body_json()["password"], "correct-horse");
                stepped_up_srv.store(true, Ordering::SeqCst);
                MockResponse::json(200, &json!({ "message": "elevated" }))
            }
            ("GET", "/v1/user") => {
                let email = current_email_srv.lock().unwrap().clone();
                MockResponse::json(
                    200,
                    &json!({
                        "id": "u1",
                        "email": email,
                        "is_active": true,
                        "totp_enabled": true,
                        "has_password": true
                    }),
                )
            }
            ("GET", "/v1/subscription") => {
                MockResponse::json(200, &json!({ "status": "active", "tier": "Pro" }))
            }
            ("GET", "/v1/accesskeys") | ("GET", "/v1/user/credentials") => {
                MockResponse::json(200, &json!([]))
            }
            _ => MockResponse::json(404, &json!({ "error": "not found" })),
        }
    });

    let kv = MemoryKvStore::default();
    kv.put_string(KEY_BASE_URL, &server.base_url()).unwrap();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:stepup_sess_1")
        .unwrap();
    kv.put_string(KEY_ACCOUNT_EMAIL, "old@example.com").unwrap();

    let mut store = AppStore::new();
    let _ = store.hydrate_from_store(&kv);

    // 1. Sensitive action without step-up -> 80001 flagged cleanly
    let challenge = store.account_action(
        &kv,
        "change_email_with_stepup",
        r#"{"email":"new@example.com"}"#,
    );
    assert!(!challenge.ok);
    assert!(challenge.requires_step_up);
    assert_eq!(challenge.error_code, Some(80001));

    // 2. Step-up password verification elevates the session
    let elevated = store.step_up_password(&kv, "correct-horse");
    assert!(elevated.ok);
    assert!(stepped_up.load(Ordering::SeqCst));

    // 3. Retrying the sensitive action succeeds and refreshes user account email
    let retried = store.account_action(
        &kv,
        "change_email_with_stepup",
        r#"{"email":"new@example.com"}"#,
    );
    assert!(retried.ok);
    assert!(!retried.requires_step_up);
    assert_eq!(retried.snapshot.user_account.email, "new@example.com");
}

#[test]
fn access_key_lite_401_reauth_persists_rotated_jwt_and_gates_web_sheets() {
    let auth_calls = Arc::new(AtomicUsize::new(0));
    let auth_calls_srv = Arc::clone(&auth_calls);

    let server =
        LocalMockServer::start(move |req| match (req.method.as_str(), req.path.as_str()) {
            ("POST", "/v1/api/authenticate") => {
                let n = auth_calls_srv.fetch_add(1, Ordering::SeqCst) + 1;
                let mut body = defaults_obj();
                body["token"] = json!(format!("jwt_lite_v{n}"));
                MockResponse::json(200, &body)
            }
            ("GET", "/v1/api/defaults") => match req.header("authorization") {
                Some("Bearer jwt_lite_v2") => MockResponse::json(200, &defaults_obj()),
                _ => MockResponse::json(401, &json!({ "error": "expired" })),
            },
            _ => MockResponse::json(404, &json!({ "error": "not found" })),
        });

    let kv = MemoryKvStore::default();
    let mut store = AppStore::new();

    let login = store.login_with_access_key(&kv, &server.base_url(), VALID_KEY);
    assert!(login.ok);
    assert!(!login.snapshot.is_web_session);
    assert_eq!(
        kv.get_string(KEY_ACCESS_KEY).unwrap().as_deref(),
        Some(VALID_KEY)
    );
    assert_eq!(
        kv.get_string(KEY_BEARER_TOKEN).unwrap().as_deref(),
        Some("jwt_lite_v1")
    );

    // Web-only sheet blocked in Access Key Lite mode
    let blocked = store.open_sheet_or_reason(Sheet::Account);
    assert!(blocked.is_err());

    // sync_server_defaults hits 401 on jwt_lite_v1 -> re-auths to jwt_lite_v2 -> persists to KV!
    let synced = store.sync_server_defaults(&kv);
    assert!(synced.ok);
    assert_eq!(auth_calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        kv.get_string(KEY_BEARER_TOKEN).unwrap().as_deref(),
        Some("jwt_lite_v2")
    );
    assert!(synced
        .snapshot
        .defaults
        .available_domains
        .contains(&"vault.example".to_string()));
}

#[test]
fn rate_limit_429_and_malformed_json_preserve_cached_aliases() {
    let mode = Arc::new(AtomicUsize::new(0));
    let mode_srv = Arc::clone(&mode);

    let server = LocalMockServer::start(move |_| match mode_srv.load(Ordering::SeqCst) {
        0 => MockResponse::json(429, &json!({ "error": "Too many requests" })),
        _ => MockResponse::raw_text(200, r#"{"aliases":[{"id":"#),
    });

    let kv = MemoryKvStore::default();
    kv.put_string(KEY_BASE_URL, &server.base_url()).unwrap();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:resilient_sess")
        .unwrap();
    kv.put_string(
        KEY_CACHED_ALIASES,
        &serde_json::to_string(&json!([
            alias_obj("c1", "keep1@mailx.net", true, 5),
            alias_obj("c2", "keep2@mailx.net", true, 2)
        ]))
        .unwrap(),
    )
    .unwrap();

    let mut store = AppStore::new();
    let hydrated = store.hydrate_from_store(&kv);
    assert_eq!(hydrated.aliases.len(), 2);

    // 429 rate limit keeps cached aliases intact
    let rl = store.refresh_aliases(&kv);
    assert!(!rl.ok);
    assert_eq!(rl.error_code, Some(429));
    assert_eq!(rl.snapshot.aliases.len(), 2);
    assert_eq!(read_cached_aliases(&kv).len(), 2);

    // Truncated JSON on 200 keeps cached aliases intact
    mode.store(1, Ordering::SeqCst);
    let bad = store.refresh_aliases(&kv);
    assert!(!bad.ok);
    assert_eq!(bad.snapshot.aliases.len(), 2);
    assert_eq!(read_cached_aliases(&kv).len(), 2);
}

#[test]
fn headless_workflows_quick_alias_and_alias_watch_poll_over_real_tcp() {
    let poll_round = Arc::new(AtomicUsize::new(0));
    let poll_round_srv = Arc::clone(&poll_round);

    let server =
        LocalMockServer::start(move |req| match (req.method.as_str(), req.path.as_str()) {
            ("GET", "/v1/defaults") => MockResponse::json(200, &defaults_obj()),
            ("POST", "/v1/alias") => MockResponse::json(
                200,
                &json!({ "alias": alias_obj("w_new", "tile@mailx.net", true, 0) }),
            ),
            ("GET", p) if p.starts_with("/v1/aliases") && p.contains("page=1") => {
                let round = poll_round_srv.load(Ordering::SeqCst);
                if round >= 3 {
                    return MockResponse::json(401, &json!({ "error": "session expired" }));
                }
                let fwd_a1 = if round == 0 { 2 } else { 4 };
                MockResponse::json(
                    200,
                    &json!({
                        "aliases": [alias_obj("a1", "watch1@mailx.net", true, fwd_a1)],
                        "total": 2
                    }),
                )
            }
            ("GET", p) if p.starts_with("/v1/aliases") && p.contains("page=2") => {
                MockResponse::json(
                    200,
                    &json!({
                        "aliases": [alias_obj("a3", "watch3@mailx.net", true, 5)],
                        "total": 2
                    }),
                )
            }
            _ => MockResponse::json(404, &json!({ "error": "not found" })),
        });

    let kv = MemoryKvStore::default();
    kv.put_string(KEY_BASE_URL, &server.base_url()).unwrap();
    kv.put_string(KEY_BEARER_TOKEN, "cookie:workflow_sess_1")
        .unwrap();
    kv.put_string(KEY_DEFAULT_DOMAIN, "").unwrap();

    // 1. Quick alias workflow fetches missing defaults, creates alias, prepends to cache
    let quick = execute_quick_alias_workflow(&kv, "Tile Test", "tile");
    assert!(quick.ok);
    assert_eq!(quick.alias_name, "tile@mailx.net");
    assert_eq!(read_cached_aliases(&kv)[0].id, "w_new");

    // 2. Alias watch poll: round 0 establishes baseline without false notification
    kv.put_string(KEY_ALIAS_WATCH_ENABLED, "true").unwrap();
    kv.put_string(KEY_WATCHED_ALIAS_IDS, r#"["a1","a3"]"#)
        .unwrap();

    let first = execute_alias_watch_poll_workflow(&kv);
    assert_eq!(first.status, AliasWatchPollStatus::Success);
    assert!(first.notifications.is_empty());
    assert!(kv
        .get_string(KEY_PREVIOUS_WATCHED_ALIASES)
        .unwrap()
        .is_some());

    // Round 1: a1 forwards 2 -> 4 triggers exactly 1 notification (+2)
    poll_round.store(1, Ordering::SeqCst);
    let second = execute_alias_watch_poll_workflow(&kv);
    assert_eq!(second.status, AliasWatchPollStatus::Success);
    assert_eq!(second.notifications.len(), 1);
    assert_eq!(second.notifications[0].alias_id, "a1");
    assert_eq!(second.notifications[0].new_forwards, 2);

    // Round 2: same counts -> 0 duplicate notifications
    poll_round.store(2, Ordering::SeqCst);
    let third = execute_alias_watch_poll_workflow(&kv);
    assert_eq!(third.status, AliasWatchPollStatus::Success);
    assert!(third.notifications.is_empty());

    // Round 3: HTTP 401 -> AuthFailed
    poll_round.store(3, Ordering::SeqCst);
    let expired = execute_alias_watch_poll_workflow(&kv);
    assert_eq!(expired.status, AliasWatchPollStatus::AuthFailed);
    assert!(!server.requests().is_empty());
}
