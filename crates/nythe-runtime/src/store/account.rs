#[cfg(not(feature = "network"))]
use super::TOTP_REQUIRED_CODE;
use super::{ActionOutcome, AppStore, STEP_UP_REQUIRED_CODE};
use crate::workflows::KeyValueStore;
#[cfg(feature = "network")]
use crate::workflows::KEY_ACCOUNT_EMAIL;
#[cfg(feature = "network")]
use nythe_domain::entities::{AccessKey, Announcement, DiagnosticLog, PasskeyCredential};
#[cfg(feature = "network")]
use serde_json::Value;

impl AppStore {
    pub fn fetch_user_stats(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/stats", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.raw_stats_json = val.to_string();
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn check_server_health(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/livez", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.server_health_status = "Healthy (200 OK)".to_string();
                    self.bump();
                    self.ok_outcome(Some("Server is healthy".into()), String::new())
                }
                Err(e) => {
                    self.server_health_status = format!("Issue: {e}");
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_diagnostic_logs(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/logs", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.diagnostic_logs = DiagnosticLog::list_from_json(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_bounce_log_file(&self, store: &dyn KeyValueStore, log_id: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let path = format!("/v1/logs/{}/file", nythe_utils::encode_path_segment(log_id));
            let res = client.execute_raw_json("GET", &path, None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let text = val
                        .get("text")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| val.to_string());
                    self.ok_outcome(None, text)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, log_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn delete_all_diagnostic_logs(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "delete_all_logs",
                "{}",
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    self.diagnostic_logs.clear();
                    self.bump();
                    self.ok_outcome(Some("Diagnostic logs cleared".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_account_and_subscription(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut current_token = orig;
            let user_res = client.execute_raw_json("GET", "/v1/user", None);
            self.sync_rotation(store, &client, &current_token);
            if let Some(tok) = client.current_token() {
                current_token = tok;
            }
            match user_res {
                Ok(u) => {
                    let fallback = self.account_email.clone();
                    self.user_account.apply_user_json(&u, &fallback);
                    if !self.user_account.email.is_empty() {
                        self.account_email = self.user_account.email.clone();
                        let _ = store.put_string(KEY_ACCOUNT_EMAIL, &self.account_email);
                    }
                }
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
            if let Ok(s) = client.execute_raw_json("GET", "/v1/subscription", None) {
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                self.raw_subscription_json = s.to_string();
                self.user_account.apply_subscription_json(&s);
            }
            if let Ok(keys) = client.execute_raw_json("GET", "/v1/accesskeys", None) {
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                self.access_keys = AccessKey::list_from_json(&keys);
            }
            if let Ok(creds) = client.execute_raw_json("GET", "/v1/user/credentials", None) {
                self.sync_rotation(store, &client, &current_token);
                self.passkeys = PasskeyCredential::list_from_json(&creds);
            }
            self.bump();
            self.ok_outcome(None, String::new())
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_announcements(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/announcements", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.announcements = Announcement::list_from_json(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = store;
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn account_action(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                params_json,
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let mut toast = "Done".to_string();
                    match action {
                        "send_account_otp" => toast = "Verification code sent to your email".into(),
                        "verify_account_otp" => {
                            toast = "Account email verified".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "delete_passkey" => {
                            toast = "Passkey removed".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "change_password" => toast = "Password updated".into(),
                        "change_email_with_stepup" => {
                            toast = "Email change initiated; check your inbox".into();
                            let _ = self.fetch_account_and_subscription(store);
                        }
                        "initiate_totp" => {
                            self.user_account.totp_setup_secret = val
                                .get("secret")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.user_account.totp_setup_uri = val
                                .get("uri")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "2FA setup initialized".into();
                        }
                        "confirm_totp" => {
                            self.user_account.totp_enabled = true;
                            self.user_account.totp_setup_secret.clear();
                            self.user_account.totp_setup_uri.clear();
                            self.user_account.totp_backup_codes = val
                                .get("backup")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "2FA enabled. Save your backup codes.".into();
                        }
                        "disable_totp" => {
                            self.user_account.totp_enabled = false;
                            self.user_account.totp_backup_codes.clear();
                            self.bump();
                            toast = "2FA disabled".into();
                        }
                        "create_access_key" => {
                            self.user_account.newly_created_access_key_token = val
                                .get("token")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            let _ = self.fetch_account_and_subscription(store);
                            toast = "Access key created".into();
                        }
                        "delete_access_key" => {
                            let _ = self.fetch_account_and_subscription(store);
                            toast = "Access key revoked".into();
                        }
                        "request_delete_account_with_stepup" => {
                            self.user_account.delete_account_otp = val
                                .get("otp")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            self.bump();
                            toast = "Deletion confirmation code ready".into();
                        }
                        "confirm_delete_account" => {
                            self.reset_after_logout(store);
                            toast = "Account deleted".into();
                        }
                        _ => {}
                    }
                    self.ok_outcome(Some(toast), String::new())
                }
                Err(e) => {
                    let code = e.error_code();
                    let needs_step_up = code == Some(STEP_UP_REQUIRED_CODE);
                    self.err_outcome(e.to_string(), code, needs_step_up, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                store,
                action,
                params_json,
                STEP_UP_REQUIRED_CODE,
                TOTP_REQUIRED_CODE,
            );
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn refresh_all_data(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        let _ = self.sync_server_defaults(store);
        let aliases_res = self.refresh_aliases(store);
        if self.is_web_session {
            let _ = self.fetch_user_stats(store);
            let _ = self.fetch_recipients(store);
            let _ = self.fetch_domains(store);
            let _ = self.fetch_rules(store);
            let _ = self.fetch_blocklist(store);
            let _ = self.fetch_account_and_subscription(store);
            let _ = self.fetch_announcements(store);
        }
        if aliases_res.ok {
            self.ok_outcome(None, String::new())
        } else {
            self.err_outcome(
                aliases_res
                    .error
                    .unwrap_or_else(|| "Sync failed".to_string()),
                aliases_res.error_code,
                false,
                false,
            )
        }
    }
}
