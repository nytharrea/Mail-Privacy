use super::{ActionOutcome, AppStore};
use crate::skeleton::format_aliases_csv_export;
#[cfg(feature = "network")]
use crate::workflows::write_cached_aliases;
use crate::workflows::KeyValueStore;
use nythe_domain::entities::{
    apply_optimistic_alias_metadata, apply_optimistic_alias_pin, apply_optimistic_alias_toggle,
    apply_optimistic_bulk_enabled, apply_optimistic_bulk_pinned, build_alias_update_request,
};
#[cfg(feature = "network")]
use nythe_domain::entities::{prepend_unique_alias, WildcardDomainInfo};
#[cfg(feature = "network")]
use nythe_domain::models::Alias;
use serde_json::json;
#[cfg(feature = "network")]
use serde_json::Value;
#[cfg(feature = "network")]
use std::collections::HashSet;

impl AppStore {
    pub fn sync_server_defaults(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.fetch_defaults();
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(def) => {
                    if let Ok(val) = serde_json::to_value(&def) {
                        self.apply_defaults_value(store, &val);
                    }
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

    pub fn update_default_setting(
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
                Ok(_) => {
                    let params: Value =
                        serde_json::from_str(params_json).unwrap_or_else(|_| json!({}));
                    match action {
                        "set_default_domain" => {
                            if let Some(v) = params.get("domain").and_then(Value::as_str) {
                                self.defaults.default_domain = v.trim().to_string();
                            }
                        }
                        "set_default_recipient" => {
                            if let Some(v) = params.get("recipient").and_then(Value::as_str) {
                                self.defaults.default_recipient = v.trim().to_string();
                            }
                        }
                        "set_alias_format" => {
                            if let Some(v) = params.get("alias_format").and_then(Value::as_str) {
                                self.defaults.default_format = v.trim().to_string();
                            }
                        }
                        "set_from_name" => {
                            if let Some(v) = params.get("from_name").and_then(Value::as_str) {
                                self.defaults.default_from_name = v.trim().to_string();
                            }
                        }
                        "set_remove_header" => {
                            if let Some(v) = params.get("remove_header").and_then(Value::as_bool) {
                                self.defaults.remove_header = v;
                            }
                        }
                        "set_block_trackers" => {
                            if let Some(v) = params.get("block_trackers").and_then(Value::as_bool) {
                                self.defaults.block_trackers = v;
                            }
                        }
                        "set_unsubscribe_behaviour" => {
                            if let Some(v) = params
                                .get("list_unsubscribe_behaviour")
                                .and_then(Value::as_i64)
                            {
                                self.defaults.unsubscribe_behaviour = v as i32;
                            }
                        }
                        "set_log_issues" => {
                            if let Some(v) = params.get("log_issues").and_then(Value::as_bool) {
                                self.defaults.log_issues = v;
                            }
                        }
                        _ => {}
                    }
                    self.persist_defaults(store);
                    self.bump();
                    self.ok_outcome(Some("Setting updated".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn refresh_aliases(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, mut current_token) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let want_deleted = self.filter.selected_chip == "deleted";
            let status = if want_deleted {
                "deleted".to_string()
            } else {
                "active_inactive".to_string()
            };

            let mut all_aliases: Vec<Alias> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            let mut total = usize::MAX;

            for page in 1..=50usize {
                let filter = nythe_domain::models::AliasFilter {
                    page,
                    status: status.clone(),
                    ..Default::default()
                };
                let res = client.fetch_aliases(&filter);
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                match res {
                    Ok(list) => {
                        if list.total > 0 {
                            total = list.total;
                        }
                        if list.aliases.is_empty() {
                            break;
                        }
                        let mut added = 0usize;
                        for alias in list.aliases {
                            if !alias.id.is_empty() && seen.insert(alias.id.clone()) {
                                all_aliases.push(alias);
                                added += 1;
                            }
                        }
                        if added == 0 || all_aliases.len() >= total {
                            break;
                        }
                    }
                    Err(e) => {
                        return self.err_outcome(e.to_string(), e.error_code(), false, false);
                    }
                }
            }

            self.aliases = all_aliases;
            if !want_deleted {
                let _ = write_cached_aliases(store, &self.aliases);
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

    pub fn create_quick_alias(
        &mut self,
        store: &dyn KeyValueStore,
        description: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut format = self.defaults.default_format.trim().to_ascii_lowercase();
            if !matches!(format.as_str(), "words" | "random" | "uuid") {
                format = "words".to_string();
            }
            let domain = if self.defaults.default_domain.trim().is_empty() {
                "mailx.net".to_string()
            } else {
                self.defaults.default_domain.trim().to_string()
            };
            let req = nythe_domain::models::AliasRequest {
                description: description.trim().to_string(),
                enabled: true,
                recipients: self.defaults.default_recipient.trim().to_string(),
                from_name: self.defaults.default_from_name.trim().to_string(),
                format,
                domain,
                wildcard_local_part: None,
                wildcard_delimiter: None,
                local_part: None,
            };
            let res = client.create_alias(&req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(created) => {
                    let name = created.alias.name.clone();
                    prepend_unique_alias(&mut self.aliases, created.alias);
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    self.bump();
                    self.ok_outcome(Some(format!("Created & copied: {name}")), name)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, description);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn create_alias(&mut self, store: &dyn KeyValueStore, request_json: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let req: nythe_domain::models::AliasRequest = match serde_json::from_str(request_json) {
                Ok(r) => r,
                Err(e) => return self.err_outcome(e.to_string(), None, false, false),
            };
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.create_alias(&req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(created) => {
                    let name = created.alias.name.clone();
                    prepend_unique_alias(&mut self.aliases, created.alias);
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    self.bump();
                    self.ok_outcome(Some(format!("Created alias: {name}")), name)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, request_json);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn toggle_alias_enabled(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        new_enabled: bool,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        let req = build_alias_update_request(
            &existing,
            new_enabled,
            &existing.description,
            &existing.from_name,
            &existing.recipients,
        );
        apply_optimistic_alias_toggle(&mut self.aliases, alias_id, new_enabled);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_toggle(&mut self.aliases, alias_id, existing.enabled);
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.update_alias(alias_id, &req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    let msg = if new_enabled {
                        "Alias enabled"
                    } else {
                        "Alias paused"
                    };
                    self.ok_outcome(Some(msg.into()), String::new())
                }
                Err(e) => {
                    apply_optimistic_alias_toggle(&mut self.aliases, alias_id, existing.enabled);
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, req);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn toggle_alias_pinned(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        new_pinned: bool,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        apply_optimistic_alias_pin(&mut self.aliases, alias_id, new_pinned);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_pin(&mut self.aliases, alias_id, existing.pinned);
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.pin_alias(alias_id, new_pinned);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    self.ok_outcome(
                        Some(
                            if new_pinned {
                                "Pinned alias"
                            } else {
                                "Unpinned alias"
                            }
                            .into(),
                        ),
                        String::new(),
                    )
                }
                Err(e) => {
                    apply_optimistic_alias_pin(&mut self.aliases, alias_id, existing.pinned);
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, existing);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn update_alias_metadata(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        description: &str,
        from_name: &str,
        recipients: &str,
    ) -> ActionOutcome {
        let Some(existing) = self.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return self.err_outcome("Alias not found", None, false, false);
        };
        let req = build_alias_update_request(
            &existing,
            existing.enabled,
            description,
            from_name,
            recipients,
        );
        apply_optimistic_alias_metadata(
            &mut self.aliases,
            alias_id,
            description,
            from_name,
            recipients,
        );
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    apply_optimistic_alias_metadata(
                        &mut self.aliases,
                        alias_id,
                        &existing.description,
                        &existing.from_name,
                        &existing.recipients,
                    );
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.update_alias(alias_id, &req);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    self.ok_outcome(Some("Alias updated".into()), String::new())
                }
                Err(e) => {
                    apply_optimistic_alias_metadata(
                        &mut self.aliases,
                        alias_id,
                        &existing.description,
                        &existing.from_name,
                        &existing.recipients,
                    );
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, req);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn pause_alias(
        &mut self,
        store: &dyn KeyValueStore,
        alias_id: &str,
        value: i32,
        unit: &str,
    ) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "pause_alias",
            &json!({ "alias_id": alias_id, "value": value, "unit": unit }).to_string(),
            &format!("Alias paused for {value} {unit}"),
        )
    }

    pub fn unpause_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "unpause_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias resumed",
        )
    }

    pub fn restore_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "restore_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias restored",
        )
    }

    pub fn forget_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        self.run_controller_and_refresh_aliases(
            store,
            "forget_alias",
            &json!({ "alias_id": alias_id }).to_string(),
            "Alias permanently forgotten",
        )
    }

    pub fn delete_alias(&mut self, store: &dyn KeyValueStore, alias_id: &str) -> ActionOutcome {
        let prev = self.aliases.clone();
        self.aliases.retain(|a| a.id != alias_id);
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.aliases = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = client.delete_alias(alias_id);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    self.ok_outcome(Some("Alias deleted".into()), String::new())
                }
                Err(e) => {
                    self.aliases = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(Some("Alias deleted".into()), String::new())
        }
    }

    pub fn bulk_aliases_action(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        ids: &[String],
        flag: bool,
    ) -> ActionOutcome {
        if ids.is_empty() {
            return self.ok_outcome(None, String::new());
        }
        let prev = self.aliases.clone();
        match action {
            "bulk_enable" => apply_optimistic_bulk_enabled(&mut self.aliases, ids, flag),
            "bulk_pin" => apply_optimistic_bulk_pinned(&mut self.aliases, ids, flag),
            "bulk_delete" | "bulk_forget" | "bulk_restore" => {
                self.aliases.retain(|a| !ids.contains(&a.id));
            }
            _ => return self.err_outcome("Unknown bulk alias action", None, false, false),
        }
        self.bump();

        let params = match action {
            "bulk_enable" => json!({ "ids": ids, "enabled": flag }),
            "bulk_pin" => json!({ "ids": ids, "pinned": flag }),
            _ => json!({ "ids": ids }),
        };

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.aliases = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                action,
                &params.to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    if self.filter.selected_chip != "deleted" {
                        let _ = write_cached_aliases(store, &self.aliases);
                    }
                    let count = ids.len();
                    let toast = match action {
                        "bulk_enable" if flag => format!("Enabled {count} aliases"),
                        "bulk_enable" => format!("Paused {count} aliases"),
                        "bulk_pin" if flag => format!("Pinned {count} aliases"),
                        "bulk_pin" => format!("Unpinned {count} aliases"),
                        "bulk_delete" => format!("Deleted {count} aliases"),
                        "bulk_restore" => format!("Restored {count} aliases"),
                        _ => format!("Forgot {count} aliases"),
                    };
                    self.ok_outcome(Some(toast), String::new())
                }
                Err(e) => {
                    self.aliases = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, params, prev);
            self.ok_outcome(None, String::new())
        }
    }

    fn run_controller_and_refresh_aliases(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        toast: &str,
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
                Ok(_) => {
                    let _ = self.refresh_aliases(store);
                    self.ok_outcome(Some(toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_wildcard_domain_info(
        &mut self,
        store: &dyn KeyValueStore,
        domain_param: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let clean = domain_param.trim();
            let path = if clean.is_empty() {
                "/v1/alias/wildcard-domain-info".to_string()
            } else {
                format!(
                    "/v1/alias/wildcard-domain-info?domain={}",
                    nythe_utils::encode_path_segment(clean)
                )
            };
            let res = client.execute_raw_json("GET", &path, None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.wildcard_info = WildcardDomainInfo::from_json_value(&val);
                    self.bump();
                    self.ok_outcome(None, String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_param);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn export_aliases_csv(&self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        if let Ok((client, orig)) = self.build_client(store) {
            let res = client.execute_raw_json("GET", "/v1/aliases/export", None);
            self.sync_rotation(store, &client, &orig);
            if let Ok(val) = res {
                if let Some(csv) = val.get("text").and_then(Value::as_str) {
                    if !csv.trim().is_empty() {
                        return self.ok_outcome(Some("Aliases exported to CSV".into()), csv.into());
                    }
                }
            }
        }
        let _ = store;
        let raw_json = serde_json::to_string(&self.aliases).unwrap_or_else(|_| "[]".into());
        match format_aliases_csv_export(&raw_json) {
            Ok(csv) => self.ok_outcome(Some("Aliases exported from local cache".into()), csv),
            Err(err) => self.err_outcome(err, None, false, false),
        }
    }

    pub fn import_aliases_csv(
        &mut self,
        store: &dyn KeyValueStore,
        csv_text: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.import_aliases_csv(csv_text);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let imported = val.get("count").and_then(Value::as_u64).unwrap_or(0);
                    let skipped = val
                        .get("skipped")
                        .and_then(Value::as_array)
                        .map(|a| a.len())
                        .unwrap_or(0);
                    let _ = self.refresh_aliases(store);
                    self.ok_outcome(
                        Some(format!("Imported {imported} aliases ({skipped} skipped)")),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, csv_text);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }
}
