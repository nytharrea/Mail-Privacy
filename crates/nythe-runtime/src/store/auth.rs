#[cfg(feature = "network")]
use super::TOTP_REQUIRED_CODE;
use super::{ActionOutcome, AppStore, PasskeyBeginOutcome};
#[cfg(feature = "network")]
use crate::app_shell::{AppEvent, SessionCapability};
use crate::workflows::KeyValueStore;
#[cfg(feature = "network")]
use crate::workflows::{KEY_ACCESS_KEY, KEY_ACCOUNT_EMAIL, KEY_BASE_URL, KEY_BEARER_TOKEN};
use nythe_domain::entities::normalize_api_base_url;
use nythe_utils::utils::validate_access_key;
#[cfg(feature = "network")]
use serde_json::{json, Value};

impl AppStore {
    pub fn login_with_password(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        email: &str,
        password: &str,
        otp: &str,
    ) -> ActionOutcome {
        let clean_email = email.trim();
        let clean_url = normalize_api_base_url(base_url);
        if clean_email.is_empty() || password.is_empty() {
            return self.err_outcome("Email and password are required", None, false, false);
        }
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let had_otp = !otp.trim().is_empty();
            match client.login_with_credentials(clean_email, password, otp.trim()) {
                Ok(auth) => {
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, "");
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, clean_email);
                    self.base_url = clean_url;
                    self.account_email = clean_email.to_string();
                    self.user_account.email = clean_email.to_string();
                    self.is_web_session = auth.token.starts_with("cookie:");
                    let cap = if self.is_web_session {
                        SessionCapability::FullWeb
                    } else {
                        SessionCapability::AccessKeyLite
                    };
                    let _ = self.dispatch_shell(AppEvent::Authenticate(cap));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(Some("Signed in to Nythe".into()), String::new())
                }
                Err(e) => {
                    let code = e.error_code();
                    let req_totp = code == Some(TOTP_REQUIRED_CODE) && !had_otp;
                    self.err_outcome(e.to_string(), code, false, req_totp)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, clean_url, otp);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn login_with_access_key(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        access_key: &str,
    ) -> ActionOutcome {
        let clean_key = access_key.trim();
        if let Err(err) = validate_access_key(clean_key) {
            return self.err_outcome(err, None, false, false);
        }
        let clean_url = normalize_api_base_url(base_url);
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            match client.authenticate(clean_key) {
                Ok(auth) => {
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, clean_key);
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let resolved_email = if !auth.recipient.trim().is_empty() {
                        auth.recipient.trim().to_string()
                    } else {
                        self.account_email.clone()
                    };
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, &resolved_email);
                    self.base_url = clean_url;
                    self.account_email = resolved_email.clone();
                    self.user_account.email = resolved_email;
                    self.is_web_session = false;
                    let _ = self
                        .dispatch_shell(AppEvent::Authenticate(SessionCapability::AccessKeyLite));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(
                        Some("Connected with Access Key (Lite Mode)".into()),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, clean_url);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn passkey_login_begin(&self, base_url: &str, email: &str) -> PasskeyBeginOutcome {
        let clean_url = normalize_api_base_url(base_url);
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(e.to_string()),
                    }
                }
            };
            match client.passkey_login_begin(email.trim()) {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: val
                        .get("discoverable")
                        .and_then(Value::as_bool)
                        .unwrap_or(true),
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (clean_url, email);
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn passkey_login_finish(
        &mut self,
        store: &dyn KeyValueStore,
        base_url: &str,
        ceremony_cookie: &str,
        credential_json: &str,
        discoverable: bool,
        fallback_email: &str,
    ) -> ActionOutcome {
        let clean_url = normalize_api_base_url(base_url);
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            match client.passkey_login_finish(
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email.trim(),
            ) {
                Ok(auth) => {
                    let resolved_email = if auth.recipient.trim().is_empty() {
                        fallback_email.trim().to_string()
                    } else {
                        auth.recipient.trim().to_string()
                    };
                    let _ = store.put_string(KEY_BASE_URL, &clean_url);
                    let _ = store.put_string(KEY_ACCESS_KEY, "");
                    let _ = store.put_string(KEY_BEARER_TOKEN, &auth.token);
                    let _ = store.put_string(KEY_ACCOUNT_EMAIL, &resolved_email);
                    self.base_url = clean_url;
                    self.account_email = resolved_email.clone();
                    self.user_account.email = resolved_email;
                    self.is_web_session = true;
                    let _ = self.dispatch_shell(AppEvent::Authenticate(SessionCapability::FullWeb));
                    if let Ok(val) = serde_json::to_value(&auth) {
                        self.apply_defaults_value(store, &val);
                    }
                    self.ok_outcome(Some("Signed in with Passkey".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                store,
                clean_url,
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email,
            );
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn passkey_register_begin(&self, store: &dyn KeyValueStore) -> PasskeyBeginOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(err),
                    }
                }
            };
            let res = client.passkey_register_begin();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: true,
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    pub fn passkey_register_finish(
        &mut self,
        store: &dyn KeyValueStore,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.passkey_register_finish(ceremony_cookie, credential_json);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_account_and_subscription(store);
                    self.ok_outcome(Some("Passkey registered".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, ceremony_cookie, credential_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn step_up_password(&mut self, store: &dyn KeyValueStore, password: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.step_up_password(password);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(Some("Identity verified".into()), String::new()),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, password);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn step_up_passkey_begin(&self, store: &dyn KeyValueStore) -> PasskeyBeginOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    return PasskeyBeginOutcome {
                        ok: false,
                        options_json: String::new(),
                        ceremony_cookie: String::new(),
                        discoverable: true,
                        error: Some(err),
                    }
                }
            };
            let res = client.step_up_passkey_begin();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => PasskeyBeginOutcome {
                    ok: true,
                    options_json: val
                        .get("options")
                        .map(Value::to_string)
                        .unwrap_or_else(|| "{}".to_string()),
                    ceremony_cookie: val
                        .get("ceremony_cookie")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    discoverable: true,
                    error: None,
                },
                Err(e) => PasskeyBeginOutcome {
                    ok: false,
                    options_json: String::new(),
                    ceremony_cookie: String::new(),
                    discoverable: true,
                    error: Some(e.to_string()),
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            PasskeyBeginOutcome {
                ok: false,
                options_json: String::new(),
                ceremony_cookie: String::new(),
                discoverable: true,
                error: Some("Network support is disabled in this build.".into()),
            }
        }
    }

    pub fn step_up_passkey_finish(
        &mut self,
        store: &dyn KeyValueStore,
        ceremony_cookie: &str,
        credential_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.step_up_passkey_finish(ceremony_cookie, credential_json);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.ok_outcome(Some("Identity verified via Passkey".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, ceremony_cookie, credential_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn initiate_password_reset(&self, base_url: &str, email: &str) -> ActionOutcome {
        let clean = email.trim();
        if clean.is_empty() {
            return self.err_outcome("Enter your account email address", None, false, false);
        }
        let clean_url = normalize_api_base_url(base_url);
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let body = json!({ "email": clean }).to_string();
            match client.execute_raw_json("POST", "/v1/initiatepasswordreset", Some(&body)) {
                Ok(_) => self.ok_outcome(
                    Some("Password reset code sent to your email".into()),
                    String::new(),
                ),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = clean_url;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn confirm_password_reset(
        &self,
        base_url: &str,
        otp: &str,
        new_password: &str,
    ) -> ActionOutcome {
        let clean_url = normalize_api_base_url(base_url);
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&clean_url, true) {
                Ok(c) => c,
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            };
            let body = json!({ "otp": otp.trim(), "password": new_password }).to_string();
            match client.execute_raw_json("PUT", "/v1/resetpassword", Some(&body)) {
                Ok(_) => self.ok_outcome(
                    Some("Password reset successful. Sign in with your new password.".into()),
                    String::new(),
                ),
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (clean_url, otp, new_password);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn logout(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        if let Ok((client, _)) = self.build_client(store) {
            let _ = client.logout();
        }
        self.reset_after_logout(store);
        self.ok_outcome(Some("Signed out".into()), String::new())
    }
}
