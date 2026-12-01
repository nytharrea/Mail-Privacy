//! Password-protected Nythe backup container (`NYTHEBKP` v1) and settings export/restore
//! planner owned by Rust.
//!
//! Binary container format (100% wire-compatible with legacy Kotlin `EncryptedBackupCodec`):
//! `magic(8: "NYTHEBKP") | version(1: 0x01) | iterations(4: BE u32) | salt(16) | nonce(12) | AES-256-GCM ciphertext+tag`
//! The entire 41-byte header is bound as AES-GCM Additional Authenticated Data (AAD),
//! preventing silent downgrade or tampering of format, version, or KDF iteration count.

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fmt;
use std::num::NonZeroU32;
use zeroize::Zeroizing;

pub const BACKUP_MAGIC: &[u8; 8] = b"NYTHEBKP";
pub const BACKUP_CONTAINER_VERSION: u8 = 1;
pub const BACKUP_SCHEMA_FORMAT: &str = "nythe-android-settings";
pub const BACKUP_SCHEMA_VERSION: i64 = 1;
pub const DEFAULT_PBKDF2_ITERATIONS: u32 = 310_000;
pub const MIN_PBKDF2_ITERATIONS: u32 = 100_000;
pub const MAX_PBKDF2_ITERATIONS: u32 = 1_000_000;
pub const MIN_PASSWORD_CHARS: usize = 10;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;
pub const HEADER_LEN: usize = 8 + 1 + 4 + SALT_LEN + NONCE_LEN; // 41 bytes
pub const MAX_BACKUP_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_WATCHED_ALIASES: usize = 25;
pub const DEFAULT_API_BASE_URL: &str = "https://api.mailx.net";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupPolicy {
    pub max_backup_bytes: u64,
    pub min_password_chars: u32,
    pub max_bytes_error: String,
    pub password_too_short_error: String,
    pub invalid_password_error: String,
    pub auth_failed_error: String,
}

pub fn backup_policy() -> BackupPolicy {
    BackupPolicy {
        max_backup_bytes: MAX_BACKUP_BYTES as u64,
        min_password_chars: MIN_PASSWORD_CHARS as u32,
        max_bytes_error: "Backup exceeds 16 MiB".to_string(),
        password_too_short_error: format!(
            "Backup password must contain at least {MIN_PASSWORD_CHARS} characters"
        ),
        invalid_password_error: "Invalid backup password".to_string(),
        auth_failed_error: "Backup authentication failed".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupCodecError {
    PasswordTooShort,
    InvalidFormat(String),
    AuthenticationFailed,
    CryptoFailure(String),
}

impl fmt::Display for BackupCodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PasswordTooShort => write!(
                f,
                "Backup password must contain at least {MIN_PASSWORD_CHARS} characters"
            ),
            Self::InvalidFormat(msg) => f.write_str(msg),
            Self::AuthenticationFailed => {
                f.write_str("Backup authentication failed (incorrect password or tampered data)")
            }
            Self::CryptoFailure(msg) => write!(f, "Backup cryptographic operation failed: {msg}"),
        }
    }
}

impl std::error::Error for BackupCodecError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupPrefValue {
    Text(String),
    Bool(bool),
    Int(i32),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupPrefEntry {
    pub key: String,
    pub value: BackupPrefValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupRestorePlan {
    pub entries: Vec<BackupPrefEntry>,
    pub restored_session: bool,
    pub watched_count: u32,
}

fn derive_aes256_key(
    password: &str,
    salt: &[u8],
    iterations: u32,
) -> Result<Zeroizing<[u8; 32]>, BackupCodecError> {
    let iter_nz = NonZeroU32::new(iterations)
        .ok_or_else(|| BackupCodecError::InvalidFormat("Invalid backup KDF parameters".into()))?;
    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iter_nz,
        salt,
        password.as_bytes(),
        key.as_mut(),
    );
    Ok(key)
}

/// Encrypts a UTF-8 JSON payload into a `NYTHEBKP` v1 binary container using
/// PBKDF2-HMAC-SHA256 (310,000 iterations) and AES-256-GCM with authenticated header AAD.
pub fn encrypt_backup_container(
    payload_json: &str,
    password: &str,
) -> Result<Vec<u8>, BackupCodecError> {
    encrypt_backup_container_with_iterations(payload_json, password, DEFAULT_PBKDF2_ITERATIONS)
}

pub fn encrypt_backup_container_with_iterations(
    payload_json: &str,
    password: &str,
    iterations: u32,
) -> Result<Vec<u8>, BackupCodecError> {
    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(BackupCodecError::PasswordTooShort);
    }
    if !(MIN_PBKDF2_ITERATIONS..=MAX_PBKDF2_ITERATIONS).contains(&iterations) {
        return Err(BackupCodecError::InvalidFormat(
            "Invalid backup KDF parameters".into(),
        ));
    }
    if payload_json.len() + HEADER_LEN + TAG_LEN > MAX_BACKUP_BYTES {
        return Err(BackupCodecError::InvalidFormat(
            "Backup payload exceeds maximum size".into(),
        ));
    }

    let rng = SystemRandom::new();
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rng.fill(&mut salt)
        .map_err(|_| BackupCodecError::CryptoFailure("CSPRNG salt failure".into()))?;
    rng.fill(&mut nonce_bytes)
        .map_err(|_| BackupCodecError::CryptoFailure("CSPRNG nonce failure".into()))?;

    let mut header = [0u8; HEADER_LEN];
    header[0..8].copy_from_slice(BACKUP_MAGIC);
    header[8] = BACKUP_CONTAINER_VERSION;
    header[9..13].copy_from_slice(&iterations.to_be_bytes());
    header[13..29].copy_from_slice(&salt);
    header[29..41].copy_from_slice(&nonce_bytes);

    let key_bytes = derive_aes256_key(password, &salt, iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| BackupCodecError::CryptoFailure("AES-256-GCM key init failed".into()))?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = payload_json.as_bytes().to_vec();
    key.seal_in_place_append_tag(nonce, Aad::from(&header), &mut in_out)
        .map_err(|_| BackupCodecError::CryptoFailure("AES-256-GCM seal failed".into()))?;

    let mut out = Vec::with_capacity(HEADER_LEN + in_out.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(&in_out);
    Ok(out)
}

/// Validates and decrypts a `NYTHEBKP` v1 container, returning the authenticated JSON string.
pub fn decrypt_backup_container(
    container: &[u8],
    password: &str,
) -> Result<String, BackupCodecError> {
    if container.len() < HEADER_LEN + TAG_LEN || container.len() > MAX_BACKUP_BYTES {
        return Err(BackupCodecError::InvalidFormat(
            "Invalid or oversized backup".into(),
        ));
    }

    let header = &container[0..HEADER_LEN];
    if &header[0..8] != BACKUP_MAGIC {
        return Err(BackupCodecError::InvalidFormat("Not a Nythe backup".into()));
    }
    if header[8] != BACKUP_CONTAINER_VERSION {
        return Err(BackupCodecError::InvalidFormat(
            "Unsupported backup version".into(),
        ));
    }
    let iterations = u32::from_be_bytes([header[9], header[10], header[11], header[12]]);
    if !(MIN_PBKDF2_ITERATIONS..=MAX_PBKDF2_ITERATIONS).contains(&iterations) {
        return Err(BackupCodecError::InvalidFormat(
            "Invalid backup KDF parameters".into(),
        ));
    }

    let salt = &header[13..29];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    nonce_bytes.copy_from_slice(&header[29..41]);

    let key_bytes = derive_aes256_key(password, salt, iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| BackupCodecError::CryptoFailure("AES-256-GCM key init failed".into()))?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut buf = Zeroizing::new(container[HEADER_LEN..].to_vec());
    let plaintext = key
        .open_in_place(nonce, Aad::from(header), &mut buf)
        .map_err(|_| BackupCodecError::AuthenticationFailed)?;

    let text = String::from_utf8(plaintext.to_vec()).map_err(|_| {
        BackupCodecError::InvalidFormat("Backup plaintext is not valid UTF-8".into())
    })?;

    // Verify the decrypted payload is a valid JSON object before handing it up.
    let parsed: Value = serde_json::from_str(&text).map_err(|_| {
        BackupCodecError::InvalidFormat("Backup plaintext is not valid JSON".into())
    })?;
    if !parsed.is_object() {
        return Err(BackupCodecError::InvalidFormat(
            "Backup payload must be a JSON object".into(),
        ));
    }
    Ok(text)
}

fn is_safe_backup_base_url(url: &str) -> bool {
    if !url.starts_with("https://") || url.len() > 2048 {
        return false;
    }
    if url.bytes().any(|b| b <= 0x20 || b == 0x7F || b == b'\\')
        || url.contains('?')
        || url.contains('#')
    {
        return false;
    }
    let after_scheme = &url["https://".len()..];
    let authority = after_scheme.split('/').next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = if authority.starts_with('[') {
        match authority.find(']') {
            Some(end) => &authority[1..end],
            None => return false,
        }
    } else {
        authority.split(':').next().unwrap_or("")
    };
    !host.is_empty()
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b':')
}

fn opt_str(obj: &serde_json::Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => default.to_string(),
    }
}

fn opt_bool(obj: &serde_json::Map<String, Value>, key: &str, default: bool) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => default,
        },
        _ => default,
    }
}

fn opt_i32(obj: &serde_json::Map<String, Value>, key: &str, default: i32) -> i32 {
    match obj.get(key) {
        Some(Value::Number(n)) => n.as_i64().map(|v| v as i32).unwrap_or(default),
        Some(Value::String(s)) => s.trim().parse::<i32>().unwrap_or(default),
        _ => default,
    }
}

/// Builds the canonical `nythe-android-settings` v1 JSON backup payload from the encrypted
/// preference store snapshot. Session credentials are excluded unless explicitly opted in.
pub fn build_settings_backup_json(
    stored_snapshot_json: &str,
    include_session: bool,
) -> Result<String, BackupCodecError> {
    let stored_val: Value = if stored_snapshot_json.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(stored_snapshot_json).map_err(|e| {
            BackupCodecError::InvalidFormat(format!("Invalid preference snapshot JSON: {e}"))
        })?
    };
    let stored = stored_val.as_object().ok_or_else(|| {
        BackupCodecError::InvalidFormat("Preference snapshot must be a JSON object".into())
    })?;

    let mut root = serde_json::Map::new();
    root.insert("format".into(), Value::String(BACKUP_SCHEMA_FORMAT.into()));
    root.insert("version".into(), Value::from(BACKUP_SCHEMA_VERSION));

    let settings = json!({
        "baseUrl": opt_str(stored, "base_url", DEFAULT_API_BASE_URL),
        "defaultDomain": opt_str(stored, "default_domain", "mailx.net"),
        "defaultRecipient": opt_str(stored, "default_recipient", ""),
        "defaultFormat": opt_str(stored, "default_format", "words"),
        "defaultFromName": opt_str(stored, "default_from_name", ""),
        "blockTrackers": opt_bool(stored, "block_trackers", false),
        "removeHeader": opt_bool(stored, "remove_header", false),
        "logIssues": opt_bool(stored, "log_issues", false),
        "unsubscribeBehaviour": opt_i32(stored, "unsubscribe_behaviour", 0),
        "darkModeMode": opt_i32(stored, "dark_mode_v3_mode", 1),
        "dynamicColorEnabled": opt_bool(stored, "dynamic_color_v6_enabled", false),
        "amoledDarkEnabled": opt_bool(stored, "amoled_dark_v3_enabled", false),
        "accentPalette": opt_str(stored, "accent_palette_v3", "monochrome"),
        "aliasNoteColor": opt_str(stored, "alias_note_color_v1", "sky"),
        "startTab": opt_str(stored, "start_tab_v1", "aliases"),
        "appIcon": opt_str(stored, "app_icon_v1", "nythe_crimson"),
        "expressiveMotionEnabled": opt_bool(stored, "expressive_motion_v6_enabled", true),
        "reducedMotionEnabled": opt_bool(stored, "reduced_motion_v1_enabled", false),
        "biometricEnabled": opt_bool(stored, "biometric_enabled", false),
        "blockScreenshotsEnabled": opt_bool(stored, "block_screenshots_enabled", true),
        "aliasWatchEnabled": opt_bool(stored, "alias_watch_enabled", false),
        "watchedAliasIdsJson": opt_str(stored, "watched_alias_ids", "[]"),
        "aliasSearchEnabled": opt_bool(stored, "alias_search_enabled", false),
    });
    root.insert("settings".into(), settings);

    if include_session {
        root.insert(
            "session".into(),
            json!({
                "accessKey": opt_str(stored, "access_key", ""),
                "bearerToken": opt_str(stored, "bearer_token", ""),
                "accountEmail": opt_str(stored, "account_email", ""),
            }),
        );
    }

    serde_json::to_string(&Value::Object(root))
        .map_err(|e| BackupCodecError::InvalidFormat(format!("Failed to serialize backup: {e}")))
}

/// Validates a decrypted backup payload before any preference mutation occurs and produces
/// the exact ordered set of durable preference writes to commit atomically.
pub fn plan_settings_backup_restore(
    payload_json: &str,
    current_snapshot_json: &str,
    restore_session: bool,
) -> Result<BackupRestorePlan, BackupCodecError> {
    let payload: Value = serde_json::from_str(payload_json)
        .map_err(|_| BackupCodecError::InvalidFormat("Unsupported backup format".into()))?;
    let root = payload
        .as_object()
        .ok_or_else(|| BackupCodecError::InvalidFormat("Unsupported backup format".into()))?;

    let format = root.get("format").and_then(Value::as_str).unwrap_or("");
    let version = root.get("version").and_then(Value::as_i64).unwrap_or(0);
    if format != BACKUP_SCHEMA_FORMAT || version != BACKUP_SCHEMA_VERSION {
        return Err(BackupCodecError::InvalidFormat(
            "Unsupported backup format".into(),
        ));
    }

    let settings = root
        .get("settings")
        .and_then(Value::as_object)
        .ok_or_else(|| BackupCodecError::InvalidFormat("Missing settings".into()))?;

    let base_url = opt_str(settings, "baseUrl", "").trim().to_string();
    if !is_safe_backup_base_url(&base_url) {
        return Err(BackupCodecError::InvalidFormat("Invalid server URL".into()));
    }

    let watched_raw = opt_str(settings, "watchedAliasIdsJson", "[]");
    let watched_val: Value = serde_json::from_str(&watched_raw)
        .map_err(|_| BackupCodecError::InvalidFormat("Invalid watched aliases list".into()))?;
    let watched_arr = watched_val
        .as_array()
        .ok_or_else(|| BackupCodecError::InvalidFormat("Invalid watched aliases list".into()))?;
    if watched_arr.len() > MAX_WATCHED_ALIASES {
        return Err(BackupCodecError::InvalidFormat(
            "Too many watched aliases".into(),
        ));
    }
    for item in watched_arr {
        match item.as_str() {
            Some(id) if !id.trim().is_empty() && id.len() <= 128 => {}
            _ => {
                return Err(BackupCodecError::InvalidFormat(
                    "Invalid watched alias ID entry".into(),
                ));
            }
        }
    }

    let session_obj = if restore_session {
        let s = root
            .get("session")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                BackupCodecError::InvalidFormat("This backup has no session credentials".into())
            })?;
        Some(s)
    } else {
        None
    };

    let current_val: Value =
        serde_json::from_str(current_snapshot_json).unwrap_or_else(|_| json!({}));
    let current_default_domain = current_val
        .as_object()
        .map(|m| opt_str(m, "default_domain", "mailx.net"))
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "mailx.net".to_string());

    let watched_normalized = serde_json::to_string(&watched_val).unwrap_or_else(|_| "[]".into());
    let watched_count = watched_arr.len() as u32;
    let alias_watch_enabled = opt_bool(settings, "aliasWatchEnabled", false) && watched_count > 0;

    let mut entries = vec![
        BackupPrefEntry {
            key: "base_url".into(),
            value: BackupPrefValue::Text(base_url),
        },
        BackupPrefEntry {
            key: "default_domain".into(),
            value: BackupPrefValue::Text(opt_str(
                settings,
                "defaultDomain",
                &current_default_domain,
            )),
        },
        BackupPrefEntry {
            key: "default_recipient".into(),
            value: BackupPrefValue::Text(opt_str(settings, "defaultRecipient", "")),
        },
        BackupPrefEntry {
            key: "default_format".into(),
            value: BackupPrefValue::Text(opt_str(settings, "defaultFormat", "words")),
        },
        BackupPrefEntry {
            key: "default_from_name".into(),
            value: BackupPrefValue::Text(opt_str(settings, "defaultFromName", "")),
        },
        BackupPrefEntry {
            key: "block_trackers".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "blockTrackers", false)),
        },
        BackupPrefEntry {
            key: "remove_header".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "removeHeader", false)),
        },
        BackupPrefEntry {
            key: "log_issues".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "logIssues", false)),
        },
        BackupPrefEntry {
            key: "unsubscribe_behaviour".into(),
            value: BackupPrefValue::Int(opt_i32(settings, "unsubscribeBehaviour", 0)),
        },
        BackupPrefEntry {
            key: "dark_mode_v3_mode".into(),
            value: BackupPrefValue::Int(opt_i32(settings, "darkModeMode", -1)),
        },
        BackupPrefEntry {
            key: "dynamic_color_v6_enabled".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "dynamicColorEnabled", false)),
        },
        BackupPrefEntry {
            key: "amoled_dark_v3_enabled".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "amoledDarkEnabled", false)),
        },
        BackupPrefEntry {
            key: "accent_palette_v3".into(),
            value: BackupPrefValue::Text(opt_str(settings, "accentPalette", "monochrome")),
        },
        BackupPrefEntry {
            key: "alias_note_color_v1".into(),
            value: BackupPrefValue::Text(opt_str(settings, "aliasNoteColor", "sky")),
        },
        BackupPrefEntry {
            key: "start_tab_v1".into(),
            value: BackupPrefValue::Text(opt_str(settings, "startTab", "aliases")),
        },
        BackupPrefEntry {
            key: "app_icon_v1".into(),
            value: BackupPrefValue::Text(opt_str(settings, "appIcon", "nythe_crimson")),
        },
        BackupPrefEntry {
            key: "expressive_motion_v6_enabled".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "expressiveMotionEnabled", true)),
        },
        BackupPrefEntry {
            key: "reduced_motion_v1_enabled".into(),
            value: BackupPrefValue::Bool(opt_bool(settings, "reducedMotionEnabled", false)),
        },
        // Security invariant: never auto-enable biometric lock on a newly restored device.
        BackupPrefEntry {
            key: "biometric_enabled".into(),
            value: BackupPrefValue::Bool(false),
        },
        BackupPrefEntry {
            key: "watched_alias_ids".into(),
            value: BackupPrefValue::Text(watched_normalized),
        },
        // Security invariant: never restore stale watch baselines; wait for a fresh poll.
        BackupPrefEntry {
            key: "previous_watched_aliases".into(),
            value: BackupPrefValue::Text("[]".into()),
        },
        BackupPrefEntry {
            key: "alias_watch_enabled".into(),
            value: BackupPrefValue::Bool(alias_watch_enabled),
        },
        // Security invariant: search index requires an explicit new opt-in on this device.
        BackupPrefEntry {
            key: "alias_search_enabled".into(),
            value: BackupPrefValue::Bool(false),
        },
    ];

    if let Some(session) = session_obj {
        entries.push(BackupPrefEntry {
            key: "access_key".into(),
            value: BackupPrefValue::Text(opt_str(session, "accessKey", "").trim().to_string()),
        });
        entries.push(BackupPrefEntry {
            key: "bearer_token".into(),
            value: BackupPrefValue::Text(opt_str(session, "bearerToken", "").trim().to_string()),
        });
        entries.push(BackupPrefEntry {
            key: "account_email".into(),
            value: BackupPrefValue::Text(opt_str(session, "accountEmail", "").trim().to_string()),
        });
    }

    Ok(BackupRestorePlan {
        entries,
        restored_session: session_obj.is_some(),
        watched_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST_ITERS: u32 = 100_000;

    #[test]
    fn round_trip_encrypt_and_decrypt_preserves_json_payload() {
        let payload =
            r#"{"format":"nythe-android-settings","version":1,"settings":{"theme":"system"}}"#;
        let container = encrypt_backup_container_with_iterations(
            payload,
            "correct horse battery staple",
            FAST_ITERS,
        )
        .unwrap();
        assert_eq!(&container[0..8], BACKUP_MAGIC);
        assert_eq!(container[8], BACKUP_CONTAINER_VERSION);
        assert_eq!(
            u32::from_be_bytes([container[9], container[10], container[11], container[12]]),
            FAST_ITERS
        );

        let decrypted =
            decrypt_backup_container(&container, "correct horse battery staple").unwrap();
        assert_eq!(decrypted, payload);
    }

    #[test]
    fn short_password_is_rejected() {
        let err = encrypt_backup_container_with_iterations(r#"{"ok":true}"#, "short", FAST_ITERS)
            .unwrap_err();
        assert_eq!(err, BackupCodecError::PasswordTooShort);
    }

    #[test]
    fn wrong_password_fails_gcm_authentication() {
        let container = encrypt_backup_container_with_iterations(
            r#"{"ok":true}"#,
            "very-long-password",
            FAST_ITERS,
        )
        .unwrap();
        let err = decrypt_backup_container(&container, "not-the-password").unwrap_err();
        assert_eq!(err, BackupCodecError::AuthenticationFailed);
    }

    #[test]
    fn tampered_magic_header_is_rejected_as_invalid_format() {
        let mut container = encrypt_backup_container_with_iterations(
            r#"{"ok":true}"#,
            "very-long-password",
            FAST_ITERS,
        )
        .unwrap();
        container[0] = 0;
        let err = decrypt_backup_container(&container, "very-long-password").unwrap_err();
        assert!(matches!(err, BackupCodecError::InvalidFormat(_)));
    }

    #[test]
    fn tampered_authenticated_salt_byte_fails_aead_tag() {
        let mut container = encrypt_backup_container_with_iterations(
            r#"{"ok":true}"#,
            "very-long-password",
            FAST_ITERS,
        )
        .unwrap();
        container[15] ^= 0x01;
        let err = decrypt_backup_container(&container, "very-long-password").unwrap_err();
        assert_eq!(err, BackupCodecError::AuthenticationFailed);
    }

    #[test]
    fn unsupported_version_and_out_of_range_kdf_iterations_are_rejected() {
        let mut container = encrypt_backup_container_with_iterations(
            r#"{"ok":true}"#,
            "very-long-password",
            FAST_ITERS,
        )
        .unwrap();
        container[8] = 2;
        assert!(matches!(
            decrypt_backup_container(&container, "very-long-password"),
            Err(BackupCodecError::InvalidFormat(_))
        ));
        container[8] = 1;
        container[9..13].copy_from_slice(&50u32.to_be_bytes());
        assert!(matches!(
            decrypt_backup_container(&container, "very-long-password"),
            Err(BackupCodecError::InvalidFormat(_))
        ));
    }

    #[test]
    fn export_and_restore_plan_respect_security_invariants() {
        let stored = json!({
            "base_url": "https://api.mailx.net",
            "default_domain": "zeropost.net",
            "default_recipient": "me@example.com",
            "default_format": "random",
            "block_trackers": true,
            "biometric_enabled": true,
            "alias_search_enabled": true,
            "alias_watch_enabled": true,
            "watched_alias_ids": "[\"a1\",\"a2\"]",
            "bearer_token": "cookie:secret",
            "account_email": "me@example.com"
        })
        .to_string();

        let no_session_payload = build_settings_backup_json(&stored, false).unwrap();
        assert!(!no_session_payload.contains("cookie:secret"));

        // Requesting session restore from a settings-only backup must fail.
        assert!(matches!(
            plan_settings_backup_restore(&no_session_payload, "{}", true),
            Err(BackupCodecError::InvalidFormat(_))
        ));

        let with_session_payload = build_settings_backup_json(&stored, true).unwrap();
        let plan = plan_settings_backup_restore(&with_session_payload, "{}", true).unwrap();
        assert!(plan.restored_session);
        assert_eq!(plan.watched_count, 2);

        let find = |k: &str| {
            plan.entries
                .iter()
                .find(|e| e.key == k)
                .map(|e| e.value.clone())
        };
        assert_eq!(
            find("biometric_enabled"),
            Some(BackupPrefValue::Bool(false))
        );
        assert_eq!(
            find("alias_search_enabled"),
            Some(BackupPrefValue::Bool(false))
        );
        assert_eq!(
            find("previous_watched_aliases"),
            Some(BackupPrefValue::Text("[]".into()))
        );
        assert_eq!(
            find("alias_watch_enabled"),
            Some(BackupPrefValue::Bool(true))
        );
        assert_eq!(
            find("bearer_token"),
            Some(BackupPrefValue::Text("cookie:secret".into()))
        );
    }

    #[test]
    fn restore_rejects_non_https_base_url_and_excess_watched_aliases() {
        let bad_url = json!({
            "format": BACKUP_SCHEMA_FORMAT,
            "version": 1,
            "settings": { "baseUrl": "http://api.mailx.net" }
        })
        .to_string();
        assert!(matches!(
            plan_settings_backup_restore(&bad_url, "{}", false),
            Err(BackupCodecError::InvalidFormat(_))
        ));

        let too_many: Vec<String> = (0..26).map(|i| format!("id_{i}")).collect();
        let bad_watch = json!({
            "format": BACKUP_SCHEMA_FORMAT,
            "version": 1,
            "settings": {
                "baseUrl": "https://api.mailx.net",
                "watchedAliasIdsJson": serde_json::to_string(&too_many).unwrap()
            }
        })
        .to_string();
        assert!(matches!(
            plan_settings_backup_restore(&bad_watch, "{}", false),
            Err(BackupCodecError::InvalidFormat(_))
        ));
    }

    #[test]
    fn encrypt_decrypt_rejects_short_password_wrong_password_and_tampered_bytes() {
        let payload = r#"{"format":"nythe-android-backup","version":1}"#;
        assert!(matches!(
            encrypt_backup_container(payload, "short"),
            Err(BackupCodecError::PasswordTooShort)
        ));

        let encrypted = encrypt_backup_container_with_iterations(
            payload,
            "strong-passphrase-2026!",
            MIN_PBKDF2_ITERATIONS,
        )
        .unwrap();
        assert_eq!(
            decrypt_backup_container(&encrypted, "strong-passphrase-2026!").unwrap(),
            payload
        );
        assert!(matches!(
            decrypt_backup_container(&encrypted, "wrong-passphrase-2026!!"),
            Err(BackupCodecError::AuthenticationFailed)
        ));

        let mut tampered_header = encrypted.clone();
        tampered_header[15] ^= 0x01; // flip bit in PBKDF2 salt (authenticated via AAD)
        assert!(matches!(
            decrypt_backup_container(&tampered_header, "strong-passphrase-2026!"),
            Err(BackupCodecError::AuthenticationFailed)
        ));

        let mut tampered_tag = encrypted.clone();
        let last = tampered_tag.len() - 1;
        tampered_tag[last] ^= 0x80;
        assert!(matches!(
            decrypt_backup_container(&tampered_tag, "strong-passphrase-2026!"),
            Err(BackupCodecError::AuthenticationFailed)
        ));

        let mut bad_version = encrypted.clone();
        bad_version[8] = 99;
        assert!(matches!(
            decrypt_backup_container(&bad_version, "strong-passphrase-2026!"),
            Err(BackupCodecError::InvalidFormat(_))
        ));

        assert!(matches!(
            decrypt_backup_container(&encrypted[..20], "strong-passphrase-2026!"),
            Err(BackupCodecError::InvalidFormat(_))
        ));
    }

    #[test]
    fn build_backup_handles_empty_snapshot_and_omits_session_by_default() {
        let raw = build_settings_backup_json("", false).unwrap();
        let val: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(val["format"], BACKUP_SCHEMA_FORMAT);
        assert_eq!(val["version"], BACKUP_SCHEMA_VERSION);
        assert!(val.get("session").is_none());
        assert_eq!(val["settings"]["baseUrl"], DEFAULT_API_BASE_URL);
        assert_eq!(val["settings"]["defaultDomain"], "mailx.net");

        let plan = plan_settings_backup_restore(&raw, "{}", false).unwrap();
        assert!(!plan.restored_session);
        assert_eq!(plan.watched_count, 0);
        assert!(!plan.entries.iter().any(|e| e.key == "bearer_token"));
        assert!(plan.entries.iter().any(|e| {
            e.key == "app_icon_v1"
                && matches!(e.value, BackupPrefValue::Text(ref v) if v == "nythe_crimson")
        }));
    }

    #[test]
    fn app_icon_round_trips_through_encrypted_backup() {
        let snap = json!({
            "base_url": "https://api.mailx.net",
            "default_domain": "mailx.net",
            "app_icon_v1": "turkish_turquoise",
            "start_tab_v1": "aliases"
        })
        .to_string();
        let plain = build_settings_backup_json(&snap, false).unwrap();
        let enc = encrypt_backup_container_with_iterations(
            &plain,
            "nythe-backup-passphrase-2026!",
            MIN_PBKDF2_ITERATIONS,
        )
        .unwrap();
        let dec = decrypt_backup_container(&enc, "nythe-backup-passphrase-2026!").unwrap();
        let plan = plan_settings_backup_restore(&dec, "{}", false).unwrap();
        assert!(plan.entries.iter().any(|e| {
            e.key == "app_icon_v1"
                && matches!(e.value, BackupPrefValue::Text(ref v) if v == "turkish_turquoise")
        }));
    }
}
