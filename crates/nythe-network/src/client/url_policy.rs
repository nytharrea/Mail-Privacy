use super::transport::{HttpRequest, HttpResponse};
use super::{NytheError, MAX_ERROR_MESSAGE_CHARS};
use serde_json::{json, Value};

pub(super) fn only_https_error() -> NytheError {
    NytheError::InvalidBaseUrl(
        "Only HTTPS server URLs are supported for security reasons.".to_string(),
    )
}

pub(super) fn split_scheme(url: &str) -> Option<(String, &str)> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme.is_empty() || !scheme.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    Some((scheme.to_ascii_lowercase(), rest))
}

fn is_valid_port(port: &str) -> bool {
    !port.is_empty()
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && port
            .parse::<u32>()
            .is_ok_and(|value| (1..=65535).contains(&value))
}

fn is_valid_hostname(host: &str) -> bool {
    host.split('.').all(|label| {
        !label.is_empty()
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

fn is_valid_authority(authority: &str) -> bool {
    if let Some(bracketed) = authority.strip_prefix('[') {
        let Some((literal, tail)) = bracketed.split_once(']') else {
            return false;
        };
        let literal_ok = literal.contains(':')
            && literal
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.');
        let port_ok = tail.is_empty() || tail.strip_prefix(':').is_some_and(is_valid_port);
        return literal_ok && port_ok;
    }
    match authority.split_once(':') {
        Some((host, port)) => is_valid_hostname(host) && is_valid_port(port),
        None => is_valid_hostname(authority),
    }
}

pub(super) fn authority_of(rest: &str) -> Option<&str> {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    is_valid_authority(authority).then_some(authority)
}

pub(super) fn host_of_authority(authority: &str) -> &str {
    if let Some(bracketed) = authority.strip_prefix('[') {
        return bracketed.split(']').next().unwrap_or(bracketed);
    }
    authority.split(':').next().unwrap_or(authority)
}

pub(super) fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "::1"
}

fn origin_of(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = split_scheme(url)?;
    let authority = authority_of(rest)?.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "https" => ":443",
        "http" => ":80",
        _ => "",
    };
    if !default_port.is_empty() {
        if let Some(stripped) = authority.strip_suffix(default_port) {
            return Some((scheme, stripped.to_string()));
        }
    }
    Some((scheme, authority))
}

pub(super) fn resolve_same_origin(current: &str, location: &str) -> Option<String> {
    if location.chars().any(|c| c.is_control() || c == '\\') {
        return None;
    }
    let current_origin = origin_of(current)?;
    if location.starts_with("//") {
        return None;
    }
    if location.starts_with('/') {
        let (scheme, rest) = split_scheme(current)?;
        let authority = authority_of(rest)?;
        return Some(format!("{scheme}://{authority}{location}"));
    }
    if origin_of(location)? == current_origin {
        return Some(location.to_string());
    }
    None
}

pub(super) fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

pub(super) fn redirected_request(previous: &HttpRequest, status: u16, url: String) -> HttpRequest {
    let is_get_or_head =
        previous.method.eq_ignore_ascii_case("GET") || previous.method.eq_ignore_ascii_case("HEAD");
    let keeps_method = match status {
        303 => is_get_or_head,
        301 | 302 => !previous.method.eq_ignore_ascii_case("POST"),
        _ => true,
    };
    let mut headers = previous.headers.clone();
    let (method, body) = if keeps_method {
        (previous.method.clone(), previous.body.clone())
    } else {
        headers.retain(|(name, _)| !name.eq_ignore_ascii_case("content-type"));
        ("GET".to_string(), None)
    };
    HttpRequest {
        method,
        url,
        headers,
        body,
        timeout: previous.timeout,
    }
}

fn is_dot_segment(segment: &str) -> bool {
    matches!(
        segment.to_ascii_lowercase().as_str(),
        "." | ".." | "%2e" | ".%2e" | "%2e." | "%2e%2e"
    )
}

pub(super) fn validate_request_path(path: &str) -> Result<(), NytheError> {
    let invalid = || {
        NytheError::InvalidBaseUrl(
            "Request path must start with a single '/' and contain no whitespace, backslashes, empty segments or dot segments."
                .to_string(),
        )
    };
    if !path.starts_with('/') || path.starts_with("//") {
        return Err(invalid());
    }
    if path
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(invalid());
    }
    let path_only = path.find(['?', '#']).map_or(path, |end| &path[..end]);
    if path_only[1..]
        .split('/')
        .any(|segment| segment.is_empty() || is_dot_segment(segment))
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn is_http_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

pub(super) fn is_visible_ascii(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| (0x21..=0x7E).contains(&b))
}

pub(super) fn is_safe_cookie_value(value: &str) -> bool {
    is_visible_ascii(value) && !value.contains([';', ','])
}

pub(super) fn limit_chars(text: &str) -> String {
    if text.chars().count() <= MAX_ERROR_MESSAGE_CHARS {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
    cut.push('…');
    cut
}

pub(super) fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn is_html_body(raw: &str) -> bool {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with('<') {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("<!doctype html")
        || lower.starts_with("<html")
        || lower.contains("<head>")
        || lower.contains("<body>")
}

pub(super) fn non_empty_string_field(body: &Value, key: &str) -> Option<String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

pub(super) fn extract_cookie_by_name(response: &HttpResponse, cookie_name: &str) -> Option<String> {
    let prefix = format!("{}=", cookie_name);
    for header in response.header_values("set-cookie") {
        for part in header.split(';') {
            if let Some(cookie_val) = part.trim().strip_prefix(&prefix) {
                if !cookie_val.is_empty() {
                    return Some(cookie_val.to_string());
                }
            }
        }
    }
    None
}

pub(super) fn has_api_error_message(body: &str) -> bool {
    serde_json::from_str::<Value>(body).is_ok_and(|value| {
        non_empty_string_field(&value, "error").is_some()
            || non_empty_string_field(&value, "message").is_some()
    })
}

pub(super) fn parse_json_or_text(text: &str) -> Value {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return json!({ "message": "OK" });
    }
    serde_json::from_str::<Value>(trimmed).unwrap_or_else(|_| json!({ "text": text }))
}

pub(super) fn is_public_endpoint(path: &str) -> bool {
    let path_only = path.find(['?', '#']).map_or(path, |end| &path[..end]);
    matches!(
        path_only,
        "/livez"
            | "/readyz"
            | "/v1/announcements"
            | "/v1/register"
            | "/v1/login"
            | "/v1/initiatepasswordreset"
            | "/v1/resetpassword"
            | "/v1/rotatepasession"
            | "/v1/api/authenticate"
            | "/v1/register/begin"
            | "/v1/register/finish"
            | "/v1/login/begin"
            | "/v1/login/finish"
            | "/v1/login/passkey/begin"
            | "/v1/login/passkey/finish"
    )
}

/// Server Access Key API (`/v1/api/*`) exposes only 7 endpoints
/// (`api/internal/transport/api/routes.go:81-89`) plus public routes.
/// Blocking web-only `/v1/*` routes in Rust prevents pointless 401 storms in
/// Access Key Lite sessions.
pub fn is_access_key_allowed_path(path: &str) -> bool {
    if is_public_endpoint(path) {
        return true;
    }
    let path_only = path.find(['?', '#']).map_or(path, |end| &path[..end]);
    matches!(
        path_only,
        "/v1/api/aliases"
            | "/v1/api/alias"
            | "/v1/api/defaults"
            | "/v1/api/logout"
            | "/api/v1/aliases"
            | "/api/v1/alias"
            | "/api/v1/defaults"
            | "/api/v1/logout"
    ) || path_only
        .strip_prefix("/v1/api/alias/")
        .or_else(|| path_only.strip_prefix("/api/v1/alias/"))
        .is_some_and(|rest| !rest.is_empty() && !rest.contains('/'))
}

pub(super) fn json_headers(with_content_type: bool) -> Vec<(String, String)> {
    let mut headers = vec![("Accept".to_string(), "application/json".to_string())];
    if with_content_type {
        headers.push(("Content-Type".to_string(), "application/json".to_string()));
    }
    headers
}
