use super::{ActionOutcome, AppStore};
use crate::workflows::KeyValueStore;
use nythe_domain::entities::{
    build_rule_payload_json, reorder_rule_ids, RuleAction, RuleCondition,
};
#[cfg(feature = "network")]
use nythe_domain::entities::{parse_dns_check_results, BlocklistItem, DnsConfig, Recipient, Rule};
#[cfg(feature = "network")]
use nythe_domain::models::CustomDomain;
#[cfg(feature = "network")]
use serde_json::{json, Value};
#[cfg(feature = "network")]
use std::collections::HashSet;

impl AppStore {
    pub fn fetch_recipients(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/recipients", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.recipients = Recipient::list_from_json(&val);
                    let emails: Vec<String> = self
                        .recipients
                        .iter()
                        .filter(|r| r.is_active && !r.email.trim().is_empty())
                        .map(|r| r.email.clone())
                        .collect();
                    if !emails.is_empty() {
                        self.defaults.available_recipients = emails;
                        self.persist_defaults(store);
                    }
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

    pub fn mutate_recipient(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        success_toast: &str,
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
                    let _ = self.fetch_recipients(store);
                    self.ok_outcome(Some(success_toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, success_toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_domains(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut current_token = orig;
            let res = client.execute_raw_json("GET", "/v1/domains", None);
            self.sync_rotation(store, &client, &current_token);
            if let Some(tok) = client.current_token() {
                current_token = tok;
            }
            match res {
                Ok(val) => {
                    if let Ok(parsed) = serde_json::from_value::<Vec<CustomDomain>>(val) {
                        self.custom_domains = parsed;
                    }
                }
                Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
            if let Ok(cfg_val) = client.execute_raw_json("GET", "/v1/domains/dns-config", None) {
                self.sync_rotation(store, &client, &current_token);
                self.dns_config = DnsConfig::from_json_value(&cfg_val);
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

    pub fn add_custom_domain(
        &mut self,
        store: &dyn KeyValueStore,
        domain_name: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let clean = domain_name.trim().to_ascii_lowercase();
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "add_custom_domain",
                &json!({ "name": clean }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let created_id = val
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(Some(format!("Added domain {clean}")), created_id)
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_name);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn verify_domain_dns(
        &mut self,
        store: &dyn KeyValueStore,
        domain_id: &str,
    ) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "verify_domain_dns",
                &json!({ "domain_id": domain_id }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    let checks = parse_dns_check_results(&val);
                    let passed = checks.iter().filter(|c| c.passed).count();
                    let total = checks.len();
                    self.dns_checks.insert(domain_id.to_string(), checks);
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(
                        Some(format!("DNS check: {passed}/{total} passed")),
                        String::new(),
                    )
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, domain_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn mutate_custom_domain(
        &mut self,
        store: &dyn KeyValueStore,
        action: &str,
        params_json: &str,
        success_toast: &str,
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
                    let _ = self.fetch_domains(store);
                    self.ok_outcome(Some(success_toast.to_string()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, action, params_json, success_toast);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn fetch_blocklist(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, mut current_token) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let mut all_items: Vec<BlocklistItem> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();
            let mut total = usize::MAX;

            for page in 1..=50usize {
                let path = format!("/v1/blocklist?page={page}&limit=50");
                let res = client.execute_raw_json("GET", &path, None);
                self.sync_rotation(store, &client, &current_token);
                if let Some(tok) = client.current_token() {
                    current_token = tok;
                }
                match res {
                    Ok(val) => {
                        if let Some(t) = val.get("total").and_then(Value::as_u64) {
                            total = t as usize;
                        }
                        let items = val
                            .get("items")
                            .map(BlocklistItem::list_from_json)
                            .unwrap_or_default();
                        if items.is_empty() {
                            break;
                        }
                        let mut added = 0usize;
                        for item in items {
                            if !item.id.is_empty() && seen.insert(item.id.clone()) {
                                all_items.push(item);
                                added += 1;
                            }
                        }
                        if added == 0 || all_items.len() >= total {
                            break;
                        }
                    }
                    Err(e) => return self.err_outcome(e.to_string(), e.error_code(), false, false),
                }
            }
            self.blocklist = all_items;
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

    pub fn mutate_blocklist(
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
                    let _ = self.fetch_blocklist(store);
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

    pub fn fetch_rules(&mut self, store: &dyn KeyValueStore) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = client.execute_raw_json("GET", "/v1/rules", None);
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(val) => {
                    self.rules = Rule::list_from_json_sorted(&val);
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

    #[allow(clippy::too_many_arguments)]
    pub fn save_rule(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: Option<&str>,
        name: &str,
        operator: &str,
        conditions: &[RuleCondition],
        actions: &[RuleAction],
        forwards: bool,
        replies: bool,
        sends: bool,
        active: bool,
    ) -> ActionOutcome {
        let body = match build_rule_payload_json(
            name, operator, conditions, actions, forwards, replies, sends, active,
        ) {
            Ok(b) => b,
            Err(err) => return self.err_outcome(err, None, false, false),
        };
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let clean_id = rule_id.unwrap_or("").trim();
            let (method, path, toast) = if clean_id.is_empty() {
                ("POST", "/v1/rule".to_string(), "Rule created")
            } else {
                (
                    "PUT",
                    format!("/v1/rule/{}", nythe_utils::encode_path_segment(clean_id)),
                    "Rule updated",
                )
            };
            let res = client.execute_raw_json(method, &path, Some(&body));
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_rules(store);
                    self.ok_outcome(Some(toast.into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, rule_id, body);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }

    pub fn toggle_rule_active(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: &str,
        active: bool,
    ) -> ActionOutcome {
        let prev = self.rules.clone();
        if let Some(r) = self.rules.iter_mut().find(|r| r.id == rule_id) {
            r.active = active;
            self.bump();
        }
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.rules = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "toggle_rule_active",
                &json!({ "rule_id": rule_id, "active": active }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(
                    Some(
                        if active {
                            "Rule enabled"
                        } else {
                            "Rule paused"
                        }
                        .into(),
                    ),
                    String::new(),
                ),
                Err(e) => {
                    self.rules = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn move_rule_order(
        &mut self,
        store: &dyn KeyValueStore,
        rule_id: &str,
        move_up: bool,
    ) -> ActionOutcome {
        let Some(new_ids) = reorder_rule_ids(&self.rules, rule_id, move_up) else {
            return self.ok_outcome(None, String::new());
        };
        let prev = self.rules.clone();
        let mut reordered = Vec::with_capacity(new_ids.len());
        for (idx, id) in new_ids.iter().enumerate() {
            if let Some(mut rule) = self.rules.iter().find(|r| &r.id == id).cloned() {
                rule.order = (idx + 1) as i32;
                reordered.push(rule);
            }
        }
        self.rules = reordered;
        self.bump();

        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => {
                    self.rules = prev;
                    self.bump();
                    return self.err_outcome(err, Some(401), false, false);
                }
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "reorder_rules",
                &json!({ "ids": new_ids }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => self.ok_outcome(Some("Rule priority updated".into()), String::new()),
                Err(e) => {
                    self.rules = prev;
                    self.bump();
                    self.err_outcome(e.to_string(), e.error_code(), false, false)
                }
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, prev);
            self.ok_outcome(None, String::new())
        }
    }

    pub fn delete_rule(&mut self, store: &dyn KeyValueStore, rule_id: &str) -> ActionOutcome {
        #[cfg(feature = "network")]
        {
            let (client, orig) = match self.build_client(store) {
                Ok(pair) => pair,
                Err(err) => return self.err_outcome(err, Some(401), false, false),
            };
            let res = nythe_application::controller::execute_controller_action(
                &client,
                "delete_rule",
                &json!({ "rule_id": rule_id }).to_string(),
            );
            self.sync_rotation(store, &client, &orig);
            match res {
                Ok(_) => {
                    let _ = self.fetch_rules(store);
                    self.ok_outcome(Some("Rule deleted".into()), String::new())
                }
                Err(e) => self.err_outcome(e.to_string(), e.error_code(), false, false),
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (store, rule_id);
            self.err_outcome(
                "Network support is disabled in this build.",
                None,
                false,
                false,
            )
        }
    }
}
