use super::{clean_opt_string, deserialize_null_default, opt_bool, opt_i32};
use crate::catalog::build_rule_catalog;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocklistItem {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub created_at: String,
    #[serde(
        rename = "type",
        default,
        deserialize_with = "deserialize_null_default"
    )]
    pub item_type: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub blocked: i32,
}

impl BlocklistItem {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let item_type = clean_opt_string(obj, "type");
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            item_type: if item_type.is_empty() {
                "email".to_string()
            } else {
                item_type
            },
            value: clean_opt_string(obj, "value"),
            blocked: opt_i32(obj, "blocked", 0),
        })
    }

    pub fn list_from_json(val: &Value) -> Vec<Self> {
        val.as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleCondition {
    #[serde(rename = "type")]
    pub condition_type: String,
    #[serde(rename = "match")]
    pub match_type: String,
    pub values: Vec<String>,
}

impl RuleCondition {
    pub fn to_wire_json(&self) -> Value {
        let catalog = build_rule_catalog();
        let is_bool = catalog
            .boolean_condition_types
            .iter()
            .any(|k| k == &self.condition_type);
        if is_bool {
            json!({
                "type": self.condition_type,
                "match": "",
                "values": []
            })
        } else {
            json!({
                "type": self.condition_type,
                "match": self.match_type,
                "values": self.values
            })
        }
    }

    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let condition_type = clean_opt_string(obj, "type");
        let match_type = clean_opt_string(obj, "match");
        let values = obj
            .get("values")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|v| v.as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            condition_type: if condition_type.is_empty() {
                "sender".to_string()
            } else {
                condition_type
            },
            match_type: if match_type.is_empty() {
                "contains".to_string()
            } else {
                match_type
            },
            values,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleAction {
    #[serde(rename = "type")]
    pub action_type: String,
    pub value: String,
}

impl RuleAction {
    pub fn to_wire_json(&self) -> Value {
        let catalog = build_rule_catalog();
        let needs_val = catalog
            .text_value_actions
            .iter()
            .any(|k| k == &self.action_type)
            || self.action_type == "forward_to";
        let trimmed = self.value.trim();
        json!({
            "type": self.action_type,
            "value": if needs_val && !trimmed.is_empty() { trimmed } else { "" }
        })
    }

    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let action_type = clean_opt_string(obj, "type");
        Some(Self {
            action_type: if action_type.is_empty() {
                "block".to_string()
            } else {
                action_type
            },
            value: clean_opt_string(obj, "value"),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub created_at: String,
    pub name: String,
    pub order: i32,
    pub operator: String,
    pub conditions: Vec<RuleCondition>,
    pub actions: Vec<RuleAction>,
    pub forwards: bool,
    pub replies: bool,
    pub sends: bool,
    pub active: bool,
    pub applied: i32,
    pub last_applied_at: String,
    pub invalid_recipients: bool,
}

impl Rule {
    pub fn from_json_value(val: &Value) -> Option<Self> {
        let obj = val.as_object()?;
        let conditions = obj
            .get("conditions")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(RuleCondition::from_json_value)
                    .collect()
            })
            .unwrap_or_default();
        let actions = obj
            .get("actions")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(RuleAction::from_json_value).collect())
            .unwrap_or_default();
        let operator = clean_opt_string(obj, "operator");
        Some(Self {
            id: clean_opt_string(obj, "id"),
            created_at: clean_opt_string(obj, "created_at"),
            name: clean_opt_string(obj, "name"),
            order: opt_i32(obj, "order", 1),
            operator: if operator.is_empty() {
                "AND".to_string()
            } else {
                operator
            },
            conditions,
            actions,
            forwards: opt_bool(obj, "forwards", true),
            replies: opt_bool(obj, "replies", false),
            sends: opt_bool(obj, "sends", false),
            active: opt_bool(obj, "active", true),
            applied: opt_i32(obj, "applied", 0),
            last_applied_at: clean_opt_string(obj, "last_applied_at"),
            invalid_recipients: opt_bool(obj, "invalid_recipients", false),
        })
    }

    pub fn list_from_json_sorted(val: &Value) -> Vec<Self> {
        let mut items: Vec<Self> = val
            .as_array()
            .map(|arr| arr.iter().filter_map(Self::from_json_value).collect())
            .unwrap_or_default();
        items.sort_by_key(|r| r.order);
        items
    }
}

/// Validates and builds the canonical wire JSON payload for `POST /v1/rule` or `PUT /v1/rule/{id}`.
#[allow(clippy::too_many_arguments)]
pub fn build_rule_payload_json(
    name: &str,
    operator: &str,
    conditions: &[RuleCondition],
    actions: &[RuleAction],
    forwards: bool,
    replies: bool,
    sends: bool,
    active: bool,
) -> Result<String, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("Rule name cannot be empty".into());
    }
    if conditions.is_empty() {
        return Err("Rule must have at least one condition".into());
    }
    if actions.is_empty() {
        return Err("Rule must have at least one action".into());
    }
    let op = match operator.trim().to_ascii_uppercase().as_str() {
        "OR" => "OR",
        _ => "AND",
    };
    let conds: Vec<Value> = conditions.iter().map(RuleCondition::to_wire_json).collect();
    let acts: Vec<Value> = actions.iter().map(RuleAction::to_wire_json).collect();
    let body = json!({
        "name": clean_name,
        "operator": op,
        "conditions": conds,
        "actions": acts,
        "forwards": forwards,
        "replies": replies,
        "sends": sends,
        "active": active,
    });
    serde_json::to_string(&body).map_err(|e| format!("Failed to encode rule payload: {e}"))
}

/// Computes the reordered list of rule IDs when moving `rule_id` up or down by one slot.
pub fn reorder_rule_ids(rules: &[Rule], rule_id: &str, move_up: bool) -> Option<Vec<String>> {
    let idx = rules.iter().position(|r| r.id == rule_id)?;
    let target = if move_up {
        idx.checked_sub(1)?
    } else {
        let next = idx + 1;
        if next >= rules.len() {
            return None;
        }
        next
    };
    let mut ids: Vec<String> = rules.iter().map(|r| r.id.clone()).collect();
    let item = ids.remove(idx);
    ids.insert(target, item);
    Some(ids)
}
