#![cfg(all(feature = "network", feature = "uniffi"))]

use nythe_core::secure_store_port::{SecureStorePort, SecureStorePortError};
use nythe_core::uniffi_api::{NytheCore, SessionCapability};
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
struct MemorySecureStore {
    data: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemorySecureStore {
    fn get_utf8(&self, key: &str) -> Option<String> {
        self.data
            .lock()
            .unwrap()
            .get(key)
            .and_then(|b| String::from_utf8(b.clone()).ok())
    }
}

impl SecureStorePort for MemorySecureStore {
    fn get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
        Ok(self.data.lock().unwrap().get(&key).cloned())
    }

    fn put(&self, key: String, value: Vec<u8>) -> Result<(), SecureStorePortError> {
        self.data.lock().unwrap().insert(key, value);
        Ok(())
    }

    fn delete(&self, key: String) -> Result<(), SecureStorePortError> {
        self.data.lock().unwrap().remove(&key);
        Ok(())
    }
}

struct RecordedReq {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
}

impl RecordedReq {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

struct MockResp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl MockResp {
    fn json(status: u16, value: &Value) -> Self {
        Self {
            status,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: serde_json::to_vec(value).expect("serialize JSON"),
        }
    }

    fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

struct FacadeMockServer {
    addr: SocketAddr,
    hits: Arc<AtomicUsize>,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl FacadeMockServer {
    fn start<F>(handler: F) -> Self
    where
        F: Fn(&RecordedReq) -> MockResp + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local_addr");
        let hits = Arc::new(AtomicUsize::new(0));
        let shutdown = Arc::new(AtomicBool::new(false));
        let hits_srv = Arc::clone(&hits);
        let stop = Arc::clone(&shutdown);

        let handle = thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    continue;
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = Vec::with_capacity(2048);
                let mut tmp = [0u8; 1024];
                let header_end = loop {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => break 0,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                };
                if header_end == 0 {
                    continue;
                }
                let head = String::from_utf8_lossy(&buf[..header_end - 4]);
                let mut lines = head.split("\r\n");
                let Some(req_line) = lines.next() else {
                    continue;
                };
                let mut parts = req_line.split_whitespace();
                let Some(method) = parts.next() else {
                    continue;
                };
                let Some(path) = parts.next() else {
                    continue;
                };
                let mut headers = Vec::new();
                let mut content_len = 0usize;
                for line in lines {
                    if let Some((k, v)) = line.split_once(':') {
                        let key = k.trim().to_string();
                        let val = v.trim().to_string();
                        if key.eq_ignore_ascii_case("content-length") {
                            content_len = val.parse().unwrap_or(0);
                        }
                        headers.push((key, val));
                    }
                }
                let mut body = buf[header_end..].to_vec();
                while body.len() < content_len {
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => body.extend_from_slice(&tmp[..n]),
                    }
                }

                hits_srv.fetch_add(1, Ordering::SeqCst);
                let req = RecordedReq {
                    method: method.to_string(),
                    path: path.to_string(),
                    headers,
                };
                let resp = handler(&req);
                let mut wire = format!(
                    "HTTP/1.1 {} OK\r\nConnection: close\r\nContent-Length: {}\r\n",
                    resp.status,
                    resp.body.len()
                );
                for (k, v) in resp.headers {
                    wire.push_str(&format!("{k}: {v}\r\n"));
                }
                wire.push_str("\r\n");
                let _ = stream.write_all(wire.as_bytes());
                let _ = stream.write_all(&resp.body);
                let _ = stream.flush();
            }
        });

        Self {
            addr,
            hits,
            shutdown,
            handle: Some(handle),
        }
    }

    fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

impl Drop for FacadeMockServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[test]
fn uniffi_facade_access_key_reauth_syncs_rotated_token_into_secure_store() {
    let auth_seq = Arc::new(AtomicUsize::new(0));
    let auth_seq_srv = Arc::clone(&auth_seq);

    let server =
        FacadeMockServer::start(move |req| match (req.method.as_str(), req.path.as_str()) {
            ("POST", "/v1/api/authenticate") => {
                let n = auth_seq_srv.fetch_add(1, Ordering::SeqCst) + 1;
                MockResp::json(
                    200,
                    &json!({
                        "token": format!("uniffi_jwt_v{n}"),
                        "domain": "mailx.net",
                        "domains": ["mailx.net"],
                        "custom_domains": [],
                        "recipient": "op@example.com",
                        "recipients": ["op@example.com"],
                        "alias_format": "words",
                        "from_name": "",
                        "log_issues": false,
                        "remove_header": false,
                        "list_unsubscribe_behaviour": 0,
                        "block_trackers": false
                    }),
                )
            }
            ("GET", "/v1/api/defaults") => match req.header("authorization") {
                Some("Bearer uniffi_jwt_v2") => MockResp::json(
                    200,
                    &json!({
                        "domain": "mailx.net",
                        "domains": ["mailx.net"],
                        "custom_domains": [],
                        "recipient": "op@example.com",
                        "recipients": ["op@example.com"],
                        "alias_format": "words",
                        "from_name": "",
                        "log_issues": false,
                        "remove_header": false,
                        "list_unsubscribe_behaviour": 0,
                        "block_trackers": false
                    }),
                ),
                _ => MockResp::json(401, &json!({ "error": "expired" })),
            },
            _ => MockResp::json(404, &json!({ "error": "not found" })),
        });

    let store = Arc::new(MemorySecureStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store.clone());

    let login = core.login_with_access_key(server.base_url(), VALID_KEY.to_string());
    assert!(login.ok, "login failed: {:?}", login.error);
    assert_eq!(
        store.get_utf8("bearer_token").as_deref(),
        Some("uniffi_jwt_v1")
    );
    assert_eq!(
        core.session_snapshot().capability,
        SessionCapability::AccessKeyLite
    );

    // Web-only endpoint blocked BEFORE hitting TCP
    let hits_before = server.hits();
    let blocked = core.api_request("GET".into(), "/v1/rules".into(), String::new());
    assert!(!blocked.ok);
    assert_eq!(blocked.error_code, Some(403));
    assert_eq!(server.hits(), hits_before);

    // fetch_defaults hits 401 -> single-shot re-auth -> syncs uniffi_jwt_v2 back to SecureStorePort
    let defaults = core.fetch_defaults();
    assert!(defaults.ok, "fetch_defaults failed: {:?}", defaults.error);
    assert_eq!(
        store.get_utf8("bearer_token").as_deref(),
        Some("uniffi_jwt_v2")
    );
}

#[test]
fn uniffi_facade_web_password_login_and_logout_round_trip_over_tcp() {
    let server = FacadeMockServer::start(|req| match (req.method.as_str(), req.path.as_str()) {
        ("POST", "/v1/login") => MockResp::json(200, &json!({ "ok": true }))
            .with_header("Set-Cookie", "authn=uniffi_cookie_1; Path=/; HttpOnly"),
        ("GET", "/v1/defaults") => {
            assert_eq!(req.header("cookie"), Some("authn=uniffi_cookie_1"));
            MockResp::json(
                200,
                &json!({
                    "domain": "mailx.net",
                    "domains": ["mailx.net"],
                    "custom_domains": [],
                    "recipient": "web@example.com",
                    "recipients": ["web@example.com"],
                    "alias_format": "words",
                    "from_name": "",
                    "log_issues": false,
                    "remove_header": false,
                    "list_unsubscribe_behaviour": 0,
                    "block_trackers": false
                }),
            )
        }
        ("POST", "/v1/user/logout") => MockResp::json(200, &json!({ "ok": true })),
        _ => MockResp::json(404, &json!({ "error": "not found" })),
    });

    let store = Arc::new(MemorySecureStore::default());
    let core = NytheCore::new();
    core.attach_secure_store(store.clone());

    let login = core.login_with_password(
        server.base_url(),
        "web@example.com".into(),
        "secret-pass".into(),
        String::new(),
    );
    assert!(login.ok, "web login failed: {:?}", login.error);
    assert!(core.session_snapshot().is_web_session);
    assert_eq!(
        store.get_utf8("bearer_token").as_deref(),
        Some("cookie:uniffi_cookie_1")
    );

    let out = core.logout_session();
    assert!(out.ok);
    assert!(!core.session_snapshot().authenticated);
    assert!(store.get_utf8("bearer_token").is_none());
}
