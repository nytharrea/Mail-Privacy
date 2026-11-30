//! WebAuthn / Passkey request validation and error classification owned by Rust.
//!
//! Validates server-supplied WebAuthn JSON options (unwrapping optional `publicKey`
//! envelopes and enforcing RFC-compliant RP ID domain rules without rewriting the
//! server's RP ID) and maps platform Credential Manager errors to clear messages.

use serde_json::Value;

/// Extracts the inner `publicKey` WebAuthn JSON object (if wrapped) and verifies
/// that any present `rpId` / `rp.id` is a valid domain name rather than a URL.
pub fn extract_and_validate_webauthn_options(raw_json: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(raw_json.trim())
        .map_err(|_| "Invalid WebAuthn options JSON payload.".to_string())?;
    let pk = parsed.get("publicKey").unwrap_or(&parsed);
    if !pk.is_object() {
        return Err("WebAuthn options must be a JSON object.".to_string());
    }
    if let Some(rp_id) = extract_rp_id(pk) {
        validate_rp_id_hostname(&rp_id)?;
    }
    serde_json::to_string(pk).map_err(|e| format!("Failed to serialize WebAuthn options: {e}"))
}

fn extract_rp_id(pk: &Value) -> Option<String> {
    let direct = pk
        .get("rpId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(id) = direct {
        return Some(id.to_string());
    }
    pk.get("rp")
        .and_then(|rp| rp.get("id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

/// Validates a WebAuthn Relying Party ID.
///
/// RP ID is server-controlled and must never be rewritten; rejecting malformed URLs
/// prevents confusing Credential Manager failures while preserving valid domains.
pub fn validate_rp_id_hostname(rp_id: &str) -> Result<(), String> {
    let trimmed = rp_id.trim();
    if trimmed.is_empty() {
        return Err("Invalid passkey RP ID: cannot be empty.".to_string());
    }
    if trimmed.len() > 253 {
        return Err("Invalid passkey RP ID: exceeds maximum hostname length.".to_string());
    }
    if trimmed.contains("://")
        || trimmed.contains('/')
        || trimmed.contains(':')
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err("Invalid passkey RP ID: expected a domain name, not a URL.".to_string());
    }
    if trimmed.starts_with('.') || trimmed.ends_with('.') || trimmed.contains("..") {
        return Err("Invalid passkey RP ID: malformed domain labels.".to_string());
    }
    for label in trimmed.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err("Invalid passkey RP ID: domain label out of bounds.".to_string());
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(
                "Invalid passkey RP ID: domain labels cannot start or end with a hyphen."
                    .to_string(),
            );
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("Invalid passkey RP ID: contains illegal hostname characters.".to_string());
        }
    }
    if trimmed
        .rsplit('.')
        .next()
        .is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("Invalid passkey RP ID: IP addresses are not valid RP IDs.".to_string());
    }
    Ok(())
}

/// Classifies Android Credential Manager / WebAuthn errors into clear user-facing guidance.
pub fn classify_passkey_error(
    error_kind: &str,
    raw_message: &str,
    simple_class_name: &str,
) -> String {
    match error_kind.trim().to_ascii_lowercase().as_str() {
        "cancelled" => "Passkey prompt was cancelled.".to_string(),
        "no_credential" => "No saved passkey found on this device for this domain.".to_string(),
        "credential_exception" => {
            let lower = raw_message.to_ascii_lowercase();
            let is_rp_association_error = lower.contains("rp id")
                || lower.contains("relying party")
                || lower.contains("securityerror")
                || lower.contains("associated url")
                || lower.contains("selected app")
                || lower.contains("security reasons");
            if is_rp_association_error {
                "The passkey provider rejected the app/domain association. Check that the server-provided RP ID is correct and that the domain is configured for this Android app.".to_string()
            } else if !raw_message.trim().is_empty() {
                raw_message.trim().to_string()
            } else if !simple_class_name.trim().is_empty() {
                format!("Passkey operation failed ({}).", simple_class_name.trim())
            } else {
                "Passkey operation failed.".to_string()
            }
        }
        _ => {
            if !raw_message.trim().is_empty() {
                raw_message.trim().to_string()
            } else {
                "Passkey operation failed.".to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_public_key_and_accepts_valid_rp_id() {
        let raw = r#"{"publicKey":{"challenge":"abc","rpId":"mailx.net"}}"#;
        let unwrapped = extract_and_validate_webauthn_options(raw).unwrap();
        assert!(unwrapped.contains("\"challenge\":\"abc\""));
        assert!(!unwrapped.contains("\"publicKey\""));

        let reg = r#"{"challenge":"xyz","rp":{"id":"auth.example.org","name":"Nythe"}}"#;
        assert!(extract_and_validate_webauthn_options(reg).is_ok());

        let optional_rp = r#"{"challenge":"xyz"}"#;
        assert!(extract_and_validate_webauthn_options(optional_rp).is_ok());
    }

    #[test]
    fn rejects_url_or_malformed_rp_ids() {
        let bad_url = r#"{"publicKey":{"rpId":"https://mailx.net"}}"#;
        assert!(extract_and_validate_webauthn_options(bad_url).is_err());

        let bad_port = r#"{"rp":{"id":"mailx.net:443"}}"#;
        assert!(extract_and_validate_webauthn_options(bad_port).is_err());

        let bad_path = r#"{"rpId":"mailx.net/login"}"#;
        assert!(extract_and_validate_webauthn_options(bad_path).is_err());

        assert!(validate_rp_id_hostname(".bad.example").is_err());
        assert!(validate_rp_id_hostname("bad..example").is_err());
        assert!(extract_and_validate_webauthn_options("not-json").is_err());
    }

    #[test]
    fn classifies_credential_manager_errors() {
        assert_eq!(
            classify_passkey_error("cancelled", "", "GetCredentialCancellationException"),
            "Passkey prompt was cancelled."
        );
        assert_eq!(
            classify_passkey_error("no_credential", "", "NoCredentialException"),
            "No saved passkey found on this device for this domain."
        );
        assert!(classify_passkey_error(
            "credential_exception",
            "SecurityError: invalid RP ID",
            "GetCredentialCustomException"
        )
        .contains("app/domain association"));
        assert_eq!(
            classify_passkey_error("credential_exception", "", "CustomErr"),
            "Passkey operation failed (CustomErr)."
        );
    }
}
