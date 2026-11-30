mod auth;
mod endpoints;
mod transport;
mod url_policy;

#[cfg(test)]
mod tests;

#[cfg(feature = "network")]
pub use transport::UreqTransport;
pub use transport::{HttpRequest, HttpResponse, Transport, TransportError};
pub use url_policy::is_access_key_allowed_path;

use nythe_domain::models::{AuthResponse, DefaultsResponse};
use nythe_utils::secret::SecretString;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use transport::default_transport;
use url_policy::{
    authority_of, has_api_error_message, host_of_authority, is_html_body, is_loopback_host,
    is_redirect_status, is_safe_cookie_value, is_visible_ascii, limit_chars,
    non_empty_string_field, only_https_error, redirected_request, resolve_same_origin,
    split_scheme, strip_html_tags, validate_request_path,
};

pub(super) const LIVEZ_TIMEOUT: Duration = Duration::from_secs(10);
pub(super) const API_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const RAW_TIMEOUT: Duration = Duration::from_secs(20);
pub(super) const IMPORT_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(any(feature = "network", test))]
pub(super) const MAX_BODY_BYTES: u64 = 10 * 1024 * 1024;
const MAX_SAME_ORIGIN_REDIRECTS: usize = 2;
pub(super) const MAX_ERROR_MESSAGE_CHARS: usize = 300;
pub(super) const COOKIE_PREFIX: &str = "cookie:";
const UNREACHABLE_MESSAGE: &str = "Could not reach the API server.";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NytheError {
    InvalidBaseUrl(String),
    InvalidAccessKey(String),
    Unauthorized(String),
    WebSessionRequired(String),
    RateLimited(String),
    TotpRequired(String),
    StepUpRequired(String),
    ApiError { status: u16, message: String },
    NetworkError(String),
    SerializationError(String),
}

impl NytheError {
    pub fn error_code(&self) -> Option<i64> {
        match self {
            NytheError::TotpRequired(_) => Some(70001),
            NytheError::StepUpRequired(_) => Some(80001),
            NytheError::Unauthorized(_) => Some(401),
            NytheError::WebSessionRequired(_) => Some(403),
            NytheError::RateLimited(_) => Some(429),
            NytheError::ApiError { status, .. } => Some(i64::from(*status)),
            _ => None,
        }
    }
}

impl fmt::Display for NytheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NytheError::InvalidBaseUrl(msg) => write!(f, "Invalid server URL: {}", msg),
            NytheError::InvalidAccessKey(msg) => write!(f, "{}", msg),
            NytheError::Unauthorized(msg) => write!(f, "Session unauthorized: {}", msg),
            NytheError::WebSessionRequired(msg) => write!(f, "{}", msg),
            NytheError::RateLimited(msg) => write!(f, "Rate limit exceeded: {}", msg),
            NytheError::TotpRequired(msg) => write!(f, "{}", msg),
            NytheError::StepUpRequired(msg) => write!(f, "{}", msg),
            NytheError::ApiError { status, message } => {
                write!(f, "API Error ({}): {}", status, message)
            }
            NytheError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            NytheError::SerializationError(msg) => write!(f, "Data parsing error: {}", msg),
        }
    }
}

impl std::error::Error for NytheError {}

pub(super) struct Call<'a> {
    pub(super) method: &'a str,
    pub(super) path: &'a str,
    pub(super) headers: Vec<(String, String)>,
    pub(super) body: Option<Vec<u8>>,
    pub(super) timeout: Duration,
    pub(super) retry_on_html: bool,
}

#[derive(Clone)]
pub struct NytheClient {
    base_url: String,
    transport: Arc<dyn Transport>,
    access_key: Arc<RwLock<Option<SecretString>>>,
    bearer_token: Arc<RwLock<Option<SecretString>>>,
    reauth_lock: Arc<Mutex<()>>,
}

impl NytheClient {
    pub fn normalize_base_url(raw: &str) -> String {
        let mut s = raw.trim().trim_end_matches('/').to_string();
        for suffix in [
            "/v1/api/authenticate",
            "/api/v1/authenticate",
            "/v1/login",
            "/v1/api",
            "/api/v1",
            "/v1",
            "/api",
            "/login",
        ] {
            if s.to_ascii_lowercase().ends_with(suffix) {
                let new_len = s.len() - suffix.len();
                let remaining = s[..new_len].trim_end_matches('/');
                if split_scheme(remaining).is_some_and(|(_, rest)| !rest.is_empty()) {
                    s = remaining.to_string();
                }
            }
        }

        match s.to_ascii_lowercase().as_str() {
            "https://mailx.net" | "https://www.mailx.net" | "https://app.mailx.net" => {
                "https://api.mailx.net".to_string()
            }
            "http://mailx.net" | "http://www.mailx.net" | "http://app.mailx.net" => {
                "http://api.mailx.net".to_string()
            }
            _ => s,
        }
    }

    pub fn new(base_url: &str, allow_insecure_localhost: bool) -> Result<Self, NytheError> {
        Self::with_transport(base_url, allow_insecure_localhost, default_transport())
    }

    pub fn with_transport(
        base_url: &str,
        allow_insecure_localhost: bool,
        transport: Arc<dyn Transport>,
    ) -> Result<Self, NytheError> {
        let normalized = Self::normalize_base_url(base_url);
        if normalized
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        {
            return Err(NytheError::InvalidBaseUrl(
                "Server URL contains invalid characters.".to_string(),
            ));
        }
        let (scheme, rest) = split_scheme(&normalized).ok_or_else(only_https_error)?;
        let authority = authority_of(rest).ok_or_else(|| {
            NytheError::InvalidBaseUrl(
                "Server URL needs a plain host name (ASCII letters, digits, '-' and '.'), an optional port and no credentials."
                    .to_string(),
            )
        })?;
        if rest.contains(['?', '#']) {
            return Err(NytheError::InvalidBaseUrl(
                "Server URL must not contain a query or fragment.".to_string(),
            ));
        }
        let host = host_of_authority(authority);
        if host.is_empty() {
            return Err(NytheError::InvalidBaseUrl(
                "Server URL needs a host and no credentials.".to_string(),
            ));
        }
        let allowed = scheme == "https"
            || (scheme == "http" && allow_insecure_localhost && is_loopback_host(host));
        if !allowed {
            return Err(only_https_error());
        }
        Ok(Self {
            base_url: format!("{scheme}://{rest}"),
            transport,
            access_key: Arc::new(RwLock::new(None)),
            bearer_token: Arc::new(RwLock::new(None)),
            reauth_lock: Arc::new(Mutex::new(())),
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn set_credentials(&self, access_key: Option<String>, bearer_token: Option<String>) {
        if let Ok(mut ak) = self.access_key.write() {
            *ak = access_key.filter(|s| !s.is_empty()).map(SecretString::new);
        }
        if let Ok(mut bt) = self.bearer_token.write() {
            *bt = bearer_token
                .filter(|s| !s.is_empty())
                .map(SecretString::new);
        }
    }

    pub fn current_token(&self) -> Option<String> {
        self.bearer_token
            .read()
            .ok()
            .and_then(|g| g.as_ref().map(|s| s.expose().to_string()))
    }

    pub fn is_web_cookie_session(&self) -> bool {
        self.current_token()
            .map(|t| t.starts_with(COOKIE_PREFIX))
            .unwrap_or(false)
    }

    pub fn resolve_scoped_path(path: &str, is_cookie_session: bool) -> String {
        if is_cookie_session {
            if path == "/v1/api/logout" {
                return "/v1/user/logout".to_string();
            }
            if let Some(rest) = path.strip_prefix("/v1/api/") {
                return format!("/v1/{}", rest);
            }
        }
        path.to_string()
    }

    fn candidate_urls(&self, path: &str) -> Result<Vec<String>, NytheError> {
        validate_request_path(path)?;
        let mut urls = vec![format!("{}{}", self.base_url, path)];
        if let Some(tail) = path.strip_prefix("/v1/api/") {
            urls.push(format!("{}/api/v1/{}", self.base_url, tail));
        }
        Ok(urls)
    }

    pub(super) fn parse_error_body(status: u16, raw: &str) -> NytheError {
        let body = serde_json::from_str::<Value>(raw).ok();
        let code = body
            .as_ref()
            .and_then(|b| b.get("code"))
            .and_then(Value::as_i64);
        let parsed = body
            .as_ref()
            .and_then(|b| non_empty_string_field(b, "error"))
            .or_else(|| {
                body.as_ref()
                    .and_then(|b| non_empty_string_field(b, "message"))
            })
            .map(|text| limit_chars(&text))
            .unwrap_or_else(|| {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    format!("HTTP {}", status)
                } else if is_html_body(trimmed) {
                    let clean_text = limit_chars(&strip_html_tags(trimmed));
                    if status == 405 {
                        let detail = if clean_text.is_empty() {
                            "405 Not Allowed"
                        } else {
                            &clean_text
                        };
                        format!(
                            "Server rejected POST request ({}). Ensure you are using the API server URL instead of the web frontend.",
                            detail
                        )
                    } else if clean_text.is_empty() {
                        format!("HTTP {}", status)
                    } else {
                        clean_text
                    }
                } else {
                    limit_chars(trimmed)
                }
            });

        if code == Some(70001) {
            return NytheError::TotpRequired(parsed);
        }
        if code == Some(80001) {
            return NytheError::StepUpRequired(parsed);
        }

        match status {
            401 => NytheError::Unauthorized(parsed),
            429 => NytheError::RateLimited(parsed),
            _ => NytheError::ApiError {
                status,
                message: parsed,
            },
        }
    }

    pub(super) fn require_success(response: HttpResponse) -> Result<HttpResponse, NytheError> {
        if response.is_success() {
            Ok(response)
        } else {
            Err(Self::parse_error_body(response.status, &response.body))
        }
    }

    pub(super) fn send_checked(&self, request: HttpRequest) -> Result<HttpResponse, NytheError> {
        let mut current = request;
        for _ in 0..=MAX_SAME_ORIGIN_REDIRECTS {
            let response = self
                .transport
                .send(&current)
                .map_err(|error| NytheError::NetworkError(error.to_string()))?;
            if !is_redirect_status(response.status) {
                return Ok(response);
            }
            let Some(location) = response.header("location") else {
                return Ok(response);
            };
            let Some(next_url) = resolve_same_origin(&current.url, location) else {
                return Err(NytheError::ApiError {
                    status: response.status,
                    message:
                        "Server redirected to a different host; credentials were not forwarded."
                            .to_string(),
                });
            };
            current = redirected_request(&current, response.status, next_url);
        }
        Err(NytheError::ApiError {
            status: 310,
            message: "Too many redirects.".to_string(),
        })
    }

    pub(super) fn execute(&self, call: &Call<'_>) -> Result<HttpResponse, NytheError> {
        let urls = self.candidate_urls(call.path)?;
        let total = urls.len();
        let mut earlier_api_error: Option<HttpResponse> = None;
        for (index, url) in urls.into_iter().enumerate() {
            let is_last = index + 1 == total;
            let request = HttpRequest {
                method: call.method.to_string(),
                url,
                headers: call.headers.clone(),
                body: call.body.clone(),
                timeout: call.timeout,
            };
            match self.send_checked(request) {
                Ok(response) => {
                    let wrong_route = matches!(response.status, 404 | 405);
                    let html_instead_of_api =
                        call.retry_on_html && response.is_success() && is_html_body(&response.body);
                    if !is_last && (wrong_route || html_instead_of_api) {
                        if wrong_route
                            && earlier_api_error.is_none()
                            && has_api_error_message(&response.body)
                        {
                            earlier_api_error = Some(response);
                        }
                        continue;
                    }
                    if wrong_route && !has_api_error_message(&response.body) {
                        if let Some(earlier) = earlier_api_error.take() {
                            return Ok(earlier);
                        }
                    }
                    return Ok(response);
                }
                Err(error) => {
                    if is_last {
                        return Err(error);
                    }
                }
            }
        }
        Err(NytheError::NetworkError(UNREACHABLE_MESSAGE.to_string()))
    }

    pub(super) fn auth_headers(token: &str) -> Result<Vec<(String, String)>, NytheError> {
        match token.strip_prefix(COOKIE_PREFIX) {
            Some(cookie) => {
                if !is_safe_cookie_value(cookie) {
                    return Err(NytheError::Unauthorized(
                        "Stored session cookie is malformed.".to_string(),
                    ));
                }
                Ok(vec![("Cookie".to_string(), format!("authn={cookie}"))])
            }
            None => {
                if !is_visible_ascii(token) {
                    return Err(NytheError::Unauthorized(
                        "Stored session token is malformed.".to_string(),
                    ));
                }
                Ok(vec![(
                    "Authorization".to_string(),
                    format!("Bearer {token}"),
                )])
            }
        }
    }

    pub(super) fn session_cookie_value(&self, message: &str) -> Result<String, NytheError> {
        let raw_token = self
            .current_token()
            .ok_or_else(|| NytheError::Unauthorized("Session token not found.".to_string()))?;
        raw_token
            .strip_prefix(COOKIE_PREFIX)
            .map(str::to_string)
            .ok_or_else(|| NytheError::Unauthorized(message.to_string()))
    }

    pub(super) fn defaults_to_auth_response(
        token: String,
        defaults: Result<DefaultsResponse, NytheError>,
        fallback_email: &str,
    ) -> AuthResponse {
        match defaults {
            Ok(def) => AuthResponse {
                token,
                domain: def.domain,
                domains: def.domains,
                custom_domains: def.custom_domains,
                recipient: if def.recipient.is_empty() {
                    fallback_email.to_string()
                } else {
                    def.recipient
                },
                recipients: def.recipients,
                alias_format: def.alias_format,
                from_name: def.from_name,
                log_issues: def.log_issues,
                remove_header: def.remove_header,
                list_unsubscribe_behaviour: def.list_unsubscribe_behaviour,
                block_trackers: def.block_trackers,
            },
            Err(_) => AuthResponse {
                token,
                domain: "mailx.net".to_string(),
                domains: vec!["mailx.net".to_string()],
                custom_domains: Vec::new(),
                recipient: fallback_email.to_string(),
                recipients: if fallback_email.is_empty() {
                    Vec::new()
                } else {
                    vec![fallback_email.to_string()]
                },
                alias_format: "words".to_string(),
                from_name: String::new(),
                log_issues: false,
                remove_header: false,
                list_unsubscribe_behaviour: 0,
                block_trackers: false,
            },
        }
    }
}
