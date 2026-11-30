use super::transport::HttpRequest;
use super::url_policy::{
    extract_cookie_by_name, is_safe_cookie_value, is_visible_ascii, json_headers,
    parse_json_or_text,
};
use super::{Call, NytheClient, NytheError, API_TIMEOUT, COOKIE_PREFIX, LIVEZ_TIMEOUT};
use nythe_domain::models::AuthResponse;
use nythe_utils::validate_access_key;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

impl NytheClient {
    pub fn check_livez(&self) -> Result<bool, NytheError> {
        let request = HttpRequest {
            method: "GET".to_string(),
            url: format!("{}/livez", self.base_url),
            headers: Vec::new(),
            body: None,
            timeout: LIVEZ_TIMEOUT,
        };
        let response = self.send_checked(request)?;
        if response.status >= 400 {
            return Err(Self::parse_error_body(response.status, &response.body));
        }
        Ok(response.is_success())
    }

    pub fn login_with_credentials(
        &self,
        email: &str,
        password: &str,
        otp: &str,
    ) -> Result<AuthResponse, NytheError> {
        let clean_email = email.trim();
        if clean_email.is_empty() || password.is_empty() {
            return Err(NytheError::InvalidAccessKey(
                "Email address and password cannot be empty.".to_string(),
            ));
        }
        let payload = json!({
            "email": clean_email,
            "password": password,
            "otp": otp.trim(),
            "remember": true
        })
        .to_string();

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/login",
            headers: json_headers(true),
            body: Some(payload.into_bytes()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;

        let authn_cookie = extract_cookie_by_name(&response, "authn").ok_or_else(|| {
            NytheError::Unauthorized("Server did not return a session cookie (authn).".to_string())
        })?;
        let cookie_token = format!("{COOKIE_PREFIX}{authn_cookie}");
        self.set_credentials(None, Some(cookie_token.clone()));
        Ok(Self::defaults_to_auth_response(
            cookie_token,
            self.fetch_defaults(),
            clean_email,
        ))
    }

    pub fn passkey_login_begin(&self, email: &str) -> Result<Value, NytheError> {
        let clean_email = email.trim();
        let (path, payload, is_discoverable) = if clean_email.is_empty() {
            (
                "/v1/login/passkey/begin",
                json!({ "remember": true }).to_string(),
                true,
            )
        } else {
            (
                "/v1/login/begin",
                json!({ "email": clean_email, "remember": true }).to_string(),
                false,
            )
        };

        let response = self.execute(&Call {
            method: "POST",
            path,
            headers: json_headers(true),
            body: Some(payload.into_bytes()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?;

        if !response.is_success() {
            if !is_discoverable {
                return self.passkey_login_begin("");
            }
            return Err(Self::parse_error_body(response.status, &response.body));
        }

        let ceremony_cookie = extract_cookie_by_name(&response, "authntemp").unwrap_or_default();
        let options: Value = serde_json::from_str(&response.body)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        Ok(json!({
            "options": options,
            "ceremony_cookie": ceremony_cookie,
            "discoverable": is_discoverable
        }))
    }

    pub fn passkey_login_finish(
        &self,
        ceremony_cookie: &str,
        credential_json: &str,
        discoverable: bool,
        fallback_email: &str,
    ) -> Result<AuthResponse, NytheError> {
        let path = if discoverable {
            "/v1/login/passkey/finish"
        } else {
            "/v1/login/finish"
        };
        let mut headers = json_headers(true);
        let ceremony = ceremony_cookie.trim();
        if !ceremony.is_empty() {
            if !is_safe_cookie_value(ceremony) {
                return Err(NytheError::Unauthorized(
                    "Passkey ceremony cookie is malformed.".to_string(),
                ));
            }
            headers.push(("Cookie".to_string(), format!("authntemp={ceremony}")));
        }

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path,
            headers,
            body: Some(credential_json.as_bytes().to_vec()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;

        let authn_cookie = extract_cookie_by_name(&response, "authn").ok_or_else(|| {
            NytheError::Unauthorized(
                "Server did not return a session cookie (authn) after passkey verification."
                    .to_string(),
            )
        })?;
        let body_json: Value = serde_json::from_str(&response.body).unwrap_or_default();
        let resolved_email = body_json
            .get("email")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback_email.trim())
            .to_string();

        let cookie_token = format!("{COOKIE_PREFIX}{authn_cookie}");
        self.set_credentials(None, Some(cookie_token.clone()));
        Ok(Self::defaults_to_auth_response(
            cookie_token,
            self.fetch_defaults(),
            &resolved_email,
        ))
    }

    pub fn passkey_register_begin(&self) -> Result<Value, NytheError> {
        let cookie_val = self.session_cookie_value(
            "Passkey registration requires an email/web session rather than a read/write API key.",
        )?;
        let headers = Self::auth_headers(&format!("{COOKIE_PREFIX}{cookie_val}"))?
            .into_iter()
            .chain(json_headers(false))
            .collect();

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/register/add",
            headers,
            body: None,
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;

        let ceremony_cookie = extract_cookie_by_name(&response, "authntemp").unwrap_or_default();
        let options: Value = serde_json::from_str(&response.body)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        Ok(json!({
            "options": options,
            "ceremony_cookie": ceremony_cookie
        }))
    }

    pub fn passkey_register_finish(
        &self,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> Result<Value, NytheError> {
        let cookie_val =
            self.session_cookie_value("Passkey registration requires an email/web session.")?;
        if !is_safe_cookie_value(&cookie_val) {
            return Err(NytheError::Unauthorized(
                "Stored session cookie is malformed.".to_string(),
            ));
        }
        let ceremony = ceremony_cookie.trim();
        let cookie_header = if ceremony.is_empty() {
            format!("authn={cookie_val}")
        } else if is_safe_cookie_value(ceremony) {
            format!("authn={cookie_val}; authntemp={ceremony}")
        } else {
            return Err(NytheError::Unauthorized(
                "Passkey ceremony cookie is malformed.".to_string(),
            ));
        };
        let mut headers = json_headers(true);
        headers.push(("Cookie".to_string(), cookie_header));

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/register/add/finish",
            headers,
            body: Some(credential_json.as_bytes().to_vec()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;

        if let Some(new_authn) = extract_cookie_by_name(&response, "authn") {
            self.set_credentials(None, Some(format!("{COOKIE_PREFIX}{new_authn}")));
        }
        Ok(serde_json::from_str(&response.body).unwrap_or_else(|_| json!({ "message": "OK" })))
    }

    /// Authorizes a sensitive web-session action (`PUT /v1/user/changeemail`,
    /// `POST /v1/user/delete/request`) via password step-up verification.
    pub fn step_up_password(&self, password: &str) -> Result<Value, NytheError> {
        if password.is_empty() {
            return Err(NytheError::InvalidAccessKey(
                "Password cannot be empty.".to_string(),
            ));
        }
        let cookie_val = self.session_cookie_value(
            "Step-up verification requires an Email or Passkey web session.",
        )?;
        let headers = Self::auth_headers(&format!("{COOKIE_PREFIX}{cookie_val}"))?
            .into_iter()
            .chain(json_headers(true))
            .collect();
        let body = json!({ "password": password }).to_string();
        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/user/stepup/password",
            headers,
            body: Some(body.into_bytes()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;
        Ok(parse_json_or_text(&response.body))
    }

    /// Begins a WebAuthn assertion ceremony (`POST /v1/user/stepup/passkey/begin`)
    /// so passwordless passkey accounts can authorize sensitive actions.
    pub fn step_up_passkey_begin(&self) -> Result<Value, NytheError> {
        let cookie_val = self.session_cookie_value(
            "Passkey step-up verification requires an Email or Passkey web session.",
        )?;
        let headers = Self::auth_headers(&format!("{COOKIE_PREFIX}{cookie_val}"))?
            .into_iter()
            .chain(json_headers(false))
            .collect();
        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/user/stepup/passkey/begin",
            headers,
            body: None,
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;
        let ceremony_cookie = extract_cookie_by_name(&response, "authntemp").unwrap_or_default();
        let options: Value = serde_json::from_str(&response.body)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        Ok(json!({
            "options": options,
            "ceremony_cookie": ceremony_cookie
        }))
    }

    /// Completes a WebAuthn assertion ceremony (`POST /v1/user/stepup/passkey/finish`).
    pub fn step_up_passkey_finish(
        &self,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> Result<Value, NytheError> {
        let cookie_val = self.session_cookie_value(
            "Passkey step-up verification requires an Email or Passkey web session.",
        )?;
        if !is_safe_cookie_value(&cookie_val) {
            return Err(NytheError::Unauthorized(
                "Stored session cookie is malformed.".to_string(),
            ));
        }
        let ceremony = ceremony_cookie.trim();
        let cookie_header = if ceremony.is_empty() {
            format!("authn={cookie_val}")
        } else if is_safe_cookie_value(ceremony) {
            format!("authn={cookie_val}; authntemp={ceremony}")
        } else {
            return Err(NytheError::Unauthorized(
                "Passkey ceremony cookie is malformed.".to_string(),
            ));
        };
        let mut headers = json_headers(true);
        headers.push(("Cookie".to_string(), cookie_header));
        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/user/stepup/passkey/finish",
            headers,
            body: Some(credential_json.as_bytes().to_vec()),
            timeout: API_TIMEOUT,
            retry_on_html: false,
        })?)?;
        Ok(parse_json_or_text(&response.body))
    }

    pub fn authenticate(&self, access_key_raw: &str) -> Result<AuthResponse, NytheError> {
        validate_access_key(access_key_raw).map_err(NytheError::InvalidAccessKey)?;
        let clean_key = access_key_raw.trim().to_string();
        let payload = json!({ "access_key": clean_key }).to_string();

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: "/v1/api/authenticate",
            headers: json_headers(true),
            body: Some(payload.into_bytes()),
            timeout: API_TIMEOUT,
            retry_on_html: true,
        })?)?;

        let auth_res = serde_json::from_str::<AuthResponse>(&response.body)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        if !is_visible_ascii(&auth_res.token) {
            return Err(NytheError::Unauthorized(
                "Server did not return a valid session token.".to_string(),
            ));
        }
        self.set_credentials(Some(clean_key), Some(auth_res.token.clone()));
        Ok(auth_res)
    }

    pub(super) fn execute_authenticated<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        json_body: Option<&str>,
        allow_reauth: bool,
    ) -> Result<T, NytheError> {
        let raw_token = self
            .current_token()
            .ok_or_else(|| NytheError::Unauthorized("Session token not found.".to_string()))?;
        let is_cookie = raw_token.starts_with(COOKIE_PREFIX);
        let scoped_path = Self::resolve_scoped_path(path, is_cookie);

        let body = json_body.filter(|b| !b.is_empty());
        let mut headers = json_headers(body.is_some());
        headers.extend(Self::auth_headers(&raw_token)?);

        let response = self.execute(&Call {
            method,
            path: &scoped_path,
            headers,
            body: body.map(|b| b.as_bytes().to_vec()),
            timeout: API_TIMEOUT,
            retry_on_html: true,
        })?;

        if response.status == 401 {
            if allow_reauth && !is_cookie {
                let refreshed = {
                    let _guard = self
                        .reauth_lock
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    let latest = self.current_token();
                    if latest
                        .as_deref()
                        .is_some_and(|t| !t.is_empty() && t != raw_token)
                    {
                        true
                    } else {
                        let saved_key = self
                            .access_key
                            .read()
                            .ok()
                            .and_then(|g| g.as_ref().map(|s| s.expose().to_string()));
                        match saved_key {
                            Some(key) if !key.starts_with("web:") => {
                                self.authenticate(&key).is_ok()
                            }
                            _ => false,
                        }
                    }
                };
                if refreshed {
                    return self.execute_authenticated(method, path, json_body, false);
                }
            }
            return Err(Self::parse_error_body(401, &response.body));
        }

        let response = Self::require_success(response)?;
        if response.body.trim().is_empty() {
            if let Ok(empty_val) = serde_json::from_str::<T>("{}") {
                return Ok(empty_val);
            }
        }
        serde_json::from_str::<T>(&response.body)
            .map_err(|e| NytheError::SerializationError(e.to_string()))
    }

    pub fn logout(&self) -> Result<Value, NytheError> {
        let res = self.execute_authenticated("POST", "/v1/api/logout", None, false);
        self.set_credentials(None, None);
        res
    }
}
