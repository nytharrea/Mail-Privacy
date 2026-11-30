use super::types::{
    empty_session_snapshot, normalize_base_url, ActiveSession, AliasPage, AliasQuery,
    ApiCallResult, AppEvent, AppState, NytheCoreError, OverviewSnapshot, SessionSnapshot,
    TrackerFindingRecord, TrackersReportResult, DEFAULT_API_BASE_URL, KEY_ACCESS_KEY,
    KEY_ACCOUNT_EMAIL, KEY_BASE_URL, KEY_BEARER_TOKEN,
};
use crate::secure_store_port::{SecureStorePort, SecureStorePortError};
use nythe_domain::alias_engine as domain_alias;
use nythe_runtime::app_shell as shell;
use nythe_runtime::skeleton;
use nythe_security::secure_store::validate_secure_store_key;
use nythe_utils::SecretString;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(uniffi::Object)]
pub struct NytheCore {
    inner: nythe_runtime::NytheCore,
    secure_store: Mutex<Option<Arc<dyn SecureStorePort>>>,
    session: Mutex<Option<ActiveSession>>,
    rotation_lock: Mutex<()>,
    aliases_cache: Mutex<Vec<nythe_domain::models::Alias>>,
}

#[uniffi::export]
impl NytheCore {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: nythe_runtime::NytheCore::new(),
            secure_store: Mutex::new(None),
            session: Mutex::new(None),
            rotation_lock: Mutex::new(()),
            aliases_cache: Mutex::new(Vec::new()),
        })
    }

    pub fn set_cached_aliases_json(&self, aliases_json: String) -> u32 {
        let trimmed = aliases_json.trim();
        let parsed: Vec<nythe_domain::models::Alias> = if trimmed.is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(trimmed).unwrap_or_default()
        };
        let count = parsed.len().min(u32::MAX as usize) as u32;
        *self.aliases_slot() = parsed;
        count
    }

    pub fn alias_rows(&self, query: AliasQuery, now_unix: i64) -> AliasPage {
        let guard = self.aliases_slot();
        let spec: domain_alias::AliasQuerySpec = query.into();
        domain_alias::build_alias_page(&guard, &spec, now_unix).into()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compute_overview_snapshot(
        &self,
        raw_stats_json: String,
        raw_subscription_json: String,
        trackers_blocked: bool,
        pgp_active: bool,
        header_stripped: bool,
        now_unix: i64,
    ) -> OverviewSnapshot {
        let is_web_session = self.session_snapshot().is_web_session;
        let guard = self.aliases_slot();
        skeleton::compute_overview_snapshot(
            &guard,
            &raw_stats_json,
            &raw_subscription_json,
            is_web_session,
            trackers_blocked,
            pgp_active,
            header_stripped,
            now_unix,
        )
        .into()
    }

    pub fn decode_trackers_deep_link(&self, raw_url_or_fragment: String) -> TrackersReportResult {
        match skeleton::decode_trackers_snapshot(&raw_url_or_fragment) {
            Ok(snap) => TrackersReportResult {
                ok: true,
                error: None,
                total: snap.total,
                high_severity_count: snap.high_severity_count,
                pixel_beacon_count: snap.pixel_beacon_count,
                link_redirect_count: snap.link_redirect_count,
                unique_domains: snap.unique_domains,
                findings: snap
                    .findings
                    .into_iter()
                    .map(TrackerFindingRecord::from)
                    .collect(),
            },
            Err(err) => TrackersReportResult {
                ok: false,
                error: Some(err),
                total: 0,
                high_severity_count: 0,
                pixel_beacon_count: 0,
                link_redirect_count: 0,
                unique_domains: Vec::new(),
                findings: Vec::new(),
            },
        }
    }

    pub fn clear_cached_aliases(&self) {
        self.aliases_slot().clear();
    }

    pub fn state(&self) -> AppState {
        self.inner.state().into()
    }

    pub fn dispatch(&self, event: AppEvent) -> Result<AppState, NytheCoreError> {
        let next = self.inner.dispatch(event.into())?;
        Ok(next.into())
    }

    /// Attach the Android Keystore/Tink adapter for this process.
    pub fn attach_secure_store(&self, store: Arc<dyn SecureStorePort>) {
        *self.store_slot() = Some(store);
    }

    pub fn secure_store_get(&self, key: String) -> Result<Option<Vec<u8>>, SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.get(key)
    }

    pub fn secure_store_put(
        &self,
        key: String,
        value: Vec<u8>,
    ) -> Result<(), SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.put(key, value)
    }

    pub fn secure_store_delete(&self, key: String) -> Result<(), SecureStorePortError> {
        validate_secure_store_key(&key)?;
        self.attached_store()?.delete(key)
    }

    pub fn session_snapshot(&self) -> SessionSnapshot {
        let guard = self.session_slot();
        match guard.as_ref() {
            Some(active) => active.snapshot(),
            None => empty_session_snapshot(DEFAULT_API_BASE_URL.to_string()),
        }
    }

    pub fn restore_session(&self) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let base_url = normalize_base_url(&read_utf8_key(&store, KEY_BASE_URL)?);
        let access_key = read_utf8_key(&store, KEY_ACCESS_KEY)?.trim().to_string();
        let bearer_token = read_utf8_key(&store, KEY_BEARER_TOKEN)?.trim().to_string();
        let account_email = read_utf8_key(&store, KEY_ACCOUNT_EMAIL)?.trim().to_string();

        if bearer_token.is_empty() {
            *self.session_slot() = None;
            let _ = self.inner.dispatch(shell::AppEvent::SignOut);
            return Ok(empty_session_snapshot(base_url));
        }

        let active = ActiveSession {
            base_url,
            access_key: (!access_key.is_empty()).then(|| SecretString::new(access_key)),
            bearer_token: SecretString::new(bearer_token),
            account_email,
            #[cfg(feature = "network")]
            client: None,
        };
        let cap = active.capability();
        let snapshot = active.snapshot();
        *self.session_slot() = Some(active);
        let _ = self.inner.dispatch(shell::AppEvent::Authenticate(cap));
        Ok(snapshot)
    }

    pub fn save_session(
        &self,
        base_url: String,
        access_key: String,
        bearer_token: String,
        account_email: String,
    ) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let normalized_url = normalize_base_url(&base_url);
        let trimmed_key = access_key.trim().to_string();
        let trimmed_token = bearer_token.trim().to_string();
        let trimmed_email = account_email.trim().to_string();

        store.put(KEY_BASE_URL.to_string(), normalized_url.as_bytes().to_vec())?;
        store.put(KEY_ACCESS_KEY.to_string(), trimmed_key.as_bytes().to_vec())?;
        store.put(
            KEY_BEARER_TOKEN.to_string(),
            trimmed_token.as_bytes().to_vec(),
        )?;
        store.put(
            KEY_ACCOUNT_EMAIL.to_string(),
            trimmed_email.as_bytes().to_vec(),
        )?;

        if trimmed_token.is_empty() {
            *self.session_slot() = None;
            let _ = self.inner.dispatch(shell::AppEvent::SignOut);
            return Ok(empty_session_snapshot(normalized_url));
        }

        let active = ActiveSession {
            base_url: normalized_url,
            access_key: (!trimmed_key.is_empty()).then(|| SecretString::new(trimmed_key)),
            bearer_token: SecretString::new(trimmed_token),
            account_email: trimmed_email,
            #[cfg(feature = "network")]
            client: None,
        };
        let cap = active.capability();
        let snapshot = active.snapshot();
        *self.session_slot() = Some(active);
        let _ = self.inner.dispatch(shell::AppEvent::Authenticate(cap));
        Ok(snapshot)
    }

    pub fn rotate_session_token(
        &self,
        expected_token: String,
        new_token: String,
    ) -> Result<bool, SecureStorePortError> {
        let trimmed_new = new_token.trim().to_string();
        if trimmed_new.is_empty() {
            return Ok(false);
        }
        let store = self.attached_store()?;
        let _rotation_guard = self
            .rotation_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let expected_secret = SecretString::new(expected_token.trim());
        let next_secret = SecretString::new(trimmed_new.clone());
        {
            let guard = self.session_slot();
            let Some(active) = guard.as_ref() else {
                return Ok(false);
            };
            if active.bearer_token != expected_secret || active.bearer_token == next_secret {
                return Ok(false);
            }
        }
        store.put(KEY_BEARER_TOKEN.to_string(), trimmed_new.into_bytes())?;
        let mut guard = self.session_slot();
        let Some(active) = guard.as_mut() else {
            return Ok(false);
        };
        if active.bearer_token != expected_secret {
            return Ok(false);
        }
        active.bearer_token = next_secret;
        #[cfg(feature = "network")]
        if let Some(client) = &active.client {
            let key = active.access_key.as_ref().map(|k| k.expose().to_string());
            client.set_credentials(key, Some(active.bearer_token.expose().to_string()));
        }
        Ok(true)
    }

    pub fn clear_session(&self) -> Result<SessionSnapshot, SecureStorePortError> {
        let store = self.attached_store()?;
        let base_url = self
            .session_slot()
            .as_ref()
            .map(|s| s.base_url.clone())
            .unwrap_or_else(|| DEFAULT_API_BASE_URL.to_string());
        store.delete(KEY_ACCESS_KEY.to_string())?;
        store.delete(KEY_BEARER_TOKEN.to_string())?;
        store.delete(KEY_ACCOUNT_EMAIL.to_string())?;
        *self.session_slot() = None;
        self.aliases_slot().clear();
        let _ = self.inner.dispatch(shell::AppEvent::SignOut);
        Ok(empty_session_snapshot(base_url))
    }

    pub fn login_with_access_key(&self, base_url: String, access_key: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let res = match client.authenticate(&access_key) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let email = self.session_snapshot().account_email;
            let saved = self.save_session(base_url, access_key, res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, access_key);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn login_with_password(
        &self,
        base_url: String,
        email: String,
        password: String,
        otp: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let res = match client.login_with_credentials(&email, &password, &otp) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let saved = self.save_session(base_url, String::new(), res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, email, password, otp);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_login_begin(&self, base_url: String, email: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            match client.passkey_login_begin(&email) {
                Ok(res) => ApiCallResult::success(&res),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (base_url, email);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_login_finish(
        &self,
        base_url: String,
        ceremony_cookie: String,
        credential_json: String,
        discoverable: bool,
        fallback_email: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let client = match nythe_network::NytheClient::new(&base_url, true) {
                Ok(c) => c,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let res = match client.passkey_login_finish(
                &ceremony_cookie,
                &credential_json,
                discoverable,
                &fallback_email,
            ) {
                Ok(r) => r,
                Err(e) => return ApiCallResult::from_nythe_error(&e),
            };
            let email = if res.recipient.trim().is_empty() {
                fallback_email
            } else {
                res.recipient.clone()
            };
            let saved = self.save_session(base_url, String::new(), res.token.clone(), email);
            if let Err(e) = saved {
                return ApiCallResult::failure(e.to_string(), None);
            }
            ApiCallResult::success(&res)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (
                base_url,
                ceremony_cookie,
                credential_json,
                discoverable,
                fallback_email,
            );
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_register_begin(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.passkey_register_begin();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn passkey_register_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.passkey_register_finish(&ceremony_cookie, &credential_json);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ceremony_cookie, credential_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_password(&self, password: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_password(&password);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = password;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_passkey_begin(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_passkey_begin();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn step_up_passkey_finish(
        &self,
        ceremony_cookie: String,
        credential_json: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.step_up_passkey_finish(&ceremony_cookie, &credential_json);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ceremony_cookie, credential_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn execute_controller_action(&self, action: String, params_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                &action,
                &params_json,
            );
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (action, params_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn api_request(&self, method: String, path: String, body_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let body_opt = if body_json.trim().is_empty() {
                None
            } else {
                Some(body_json.as_str())
            };
            let res = client.execute_raw_json(&method, &path, body_opt);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (method, path, body_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn import_aliases_csv(&self, csv_text: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.import_aliases_csv(&csv_text);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = csv_text;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn fetch_defaults(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.fetch_defaults();
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn fetch_aliases(
        &self,
        search: String,
        status: String,
        wildcard: String,
        page: u32,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let filter = nythe_domain::models::AliasFilter {
                page: page.max(1) as usize,
                status,
                wildcard,
                search,
                ..Default::default()
            };
            let res = client.fetch_aliases(&filter);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (search, status, wildcard, page);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    /// Creates a real server-backed alias in one call (used by Overview Bento,
    /// Quick Settings Tile, Widget, and Launcher Shortcut) and
    /// immediately updates Rust's in-memory `aliases_cache`.
    pub fn create_quick_alias(
        &self,
        domain: String,
        recipient: String,
        alias_format: String,
        description: String,
    ) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let mut clean_domain = domain.trim().to_string();
            let mut clean_recipient = recipient.trim().to_string();
            let mut clean_format = alias_format.trim().to_ascii_lowercase();
            if clean_domain.is_empty() || clean_recipient.is_empty() || clean_format.is_empty() {
                if let Ok(def) = client.fetch_defaults() {
                    if clean_domain.is_empty() {
                        clean_domain = def.domain;
                    }
                    if clean_recipient.is_empty() {
                        clean_recipient = def.recipient;
                    }
                    if clean_format.is_empty() {
                        clean_format = def.alias_format;
                    }
                }
            }
            if clean_domain.is_empty() {
                clean_domain = "mailx.net".to_string();
            }
            if !matches!(clean_format.as_str(), "words" | "random" | "uuid") {
                clean_format = "words".to_string();
            }
            let req = nythe_domain::models::AliasRequest {
                description: description.trim().to_string(),
                enabled: true,
                recipients: clean_recipient,
                from_name: String::new(),
                format: clean_format,
                domain: clean_domain,
                wildcard_local_part: None,
                wildcard_delimiter: None,
                local_part: None,
            };
            let res = client.create_alias(&req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => {
                    let mut cache = self.aliases_slot();
                    if !val.alias.id.is_empty() && !cache.iter().any(|a| a.id == val.alias.id) {
                        cache.insert(0, val.alias.clone());
                    }
                    drop(cache);
                    ApiCallResult::success(&val)
                }
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (domain, recipient, alias_format, description);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn create_alias(&self, request_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let req: nythe_domain::models::AliasRequest = match serde_json::from_str(&request_json)
            {
                Ok(r) => r,
                Err(e) => return ApiCallResult::failure(e.to_string(), None),
            };
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.create_alias(&req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => {
                    let mut cache = self.aliases_slot();
                    if !val.alias.id.is_empty() && !cache.iter().any(|a| a.id == val.alias.id) {
                        cache.insert(0, val.alias.clone());
                    }
                    drop(cache);
                    ApiCallResult::success(&val)
                }
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = request_json;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn update_alias(&self, alias_id: String, request_json: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let req: nythe_domain::models::AliasRequest = match serde_json::from_str(&request_json)
            {
                Ok(r) => r,
                Err(e) => return ApiCallResult::failure(e.to_string(), None),
            };
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.update_alias(&alias_id, &req);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (alias_id, request_json);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn pin_alias(&self, alias_id: String, pinned: bool) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.pin_alias(&alias_id, pinned);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (alias_id, pinned);
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn delete_alias(&self, alias_id: String) -> ApiCallResult {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_session_client() {
                Ok(pair) => pair,
                Err(err) => return err,
            };
            let res = client.delete_alias(&alias_id);
            self.sync_client_rotation(&client, &orig);
            match res {
                Ok(val) => ApiCallResult::success(&val),
                Err(e) => ApiCallResult::from_nythe_error(&e),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = alias_id;
            ApiCallResult::failure("Network support is disabled in this build.", None)
        }
    }

    pub fn logout_session(&self) -> ApiCallResult {
        #[cfg(feature = "network")]
        if let Ok((client, _)) = self.build_session_client() {
            let _ = client.logout();
        }
        match self.clear_session() {
            Ok(_) => ApiCallResult {
                ok: true,
                data_json: "{}".to_string(),
                error: None,
                error_code: None,
            },
            Err(e) => ApiCallResult::failure(e.to_string(), None),
        }
    }
}

impl NytheCore {
    fn store_slot(&self) -> MutexGuard<'_, Option<Arc<dyn SecureStorePort>>> {
        self.secure_store
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn session_slot(&self) -> MutexGuard<'_, Option<ActiveSession>> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn aliases_slot(&self) -> MutexGuard<'_, Vec<nythe_domain::models::Alias>> {
        self.aliases_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn attached_store(&self) -> Result<Arc<dyn SecureStorePort>, SecureStorePortError> {
        self.store_slot()
            .clone()
            .ok_or(SecureStorePortError::NotAttached)
    }

    #[cfg(feature = "network")]
    fn build_session_client(&self) -> Result<(nythe_network::NytheClient, String), ApiCallResult> {
        if self.session_slot().is_none() && self.store_slot().is_some() {
            if let Err(e) = self.restore_session() {
                return Err(ApiCallResult::failure(e.to_string(), None));
            }
        }
        let mut guard = self.session_slot();
        let active = guard
            .as_mut()
            .ok_or_else(|| ApiCallResult::failure("Authentication is required", Some(401)))?;
        let token = active.bearer_token.expose().to_string();
        if let Some(client) = &active.client {
            return Ok((client.clone(), token));
        }
        let client = nythe_network::NytheClient::new(&active.base_url, true)
            .map_err(|e| ApiCallResult::from_nythe_error(&e))?;
        let key = active.access_key.as_ref().map(|k| k.expose().to_string());
        client.set_credentials(key, Some(token.clone()));
        active.client = Some(client.clone());
        Ok((client, token))
    }

    #[cfg(feature = "network")]
    fn sync_client_rotation(&self, client: &nythe_network::NytheClient, original_token: &str) {
        if let Some(current) = client.current_token() {
            if !current.is_empty() && current != original_token {
                let _ = self.rotate_session_token(original_token.to_string(), current);
            }
        }
    }
}

fn read_utf8_key(
    store: &Arc<dyn SecureStorePort>,
    key: &str,
) -> Result<String, SecureStorePortError> {
    match store.get(key.to_string())? {
        Some(bytes) => String::from_utf8(bytes).map_err(|_| SecureStorePortError::CorruptData),
        None => Ok(String::new()),
    }
}
