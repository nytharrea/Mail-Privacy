//! Security-sensitive form validators and input sanitizers owned by Rust.
//!
//! Centralizes validation rules for authentication, 2FA OTP entry, password changes,
//! password reset tokens, account deletion confirmations, encrypted backups, and
//! custom domain hostnames across all frontends.

/// Resolves the effective API base URL passed into the auth engine:
/// - Default mode (`use_custom_server == false`): returns `""` so Rust resolves its
///   built-in default relay host silently.
/// - Self-hosted mode (`use_custom_server == true`): returns trimmed user URL (or
///   `"https://"` placeholder so server URL validation surfaces a clear error if blank).
pub fn resolve_auth_base_url(use_custom_server: bool, raw_url: &str) -> String {
    if !use_custom_server {
        return String::new();
    }
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        "https://".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Extracts ASCII digits from arbitrary input (including clipboard pastes) clamped to `max_len`.
pub fn extract_digits_clamped(raw: &str, max_len: u32) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit())
        .take(max_len as usize)
        .collect()
}

/// Validates a 6-digit TOTP / email OTP code.
pub fn is_valid_six_digit_otp(raw: &str) -> bool {
    let t = raw.trim();
    t.len() == 6 && t.bytes().all(|b| b.is_ascii_digit())
}

/// Validates a basic email address shape for recipient/account forms.
pub fn is_valid_email_input(raw: &str) -> bool {
    let t = raw.trim();
    let Some((local, domain)) = t.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !t.chars().any(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Validates password change form fields.
pub fn can_submit_password_change(old_password: &str, new_password: &str) -> bool {
    !old_password.is_empty() && new_password.chars().count() >= 8
}

/// Validates password reset dialog steps (`step == 0`: request code, `step == 1`: confirm).
pub fn can_submit_password_reset(step: i32, email: &str, token: &str, new_password: &str) -> bool {
    if step == 0 {
        email.trim().contains('@')
    } else {
        token.trim().chars().count() == 32 && new_password.chars().count() >= 12
    }
}

/// Validates the two-phase permanent account deletion dialog.
pub fn can_submit_account_deletion(
    expected_otp: &str,
    has_password: bool,
    current_password: &str,
    confirm_code: &str,
) -> bool {
    let expected = expected_otp.trim();
    if expected.is_empty() {
        !has_password || !current_password.is_empty()
    } else {
        let entered = confirm_code.trim();
        entered.chars().count() == 8 && entered.eq_ignore_ascii_case(expected)
    }
}

/// Validates backup password strength for export (`>= 10` chars) or non-empty for restore.
pub fn can_submit_backup_password(password: &str, is_restore: bool) -> bool {
    if is_restore {
        !password.trim().is_empty()
    } else {
        password.chars().count() >= 10
    }
}

/// Validates custom domain dialog input (requires at least one dot and valid hostname chars).
pub fn can_submit_custom_domain(raw: &str) -> bool {
    let t = raw.trim().trim_end_matches('.');
    if t.is_empty() || t.len() > 253 || !t.contains('.') || t.starts_with('.') || t.contains("..") {
        return false;
    }
    let valid_labels = t.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    let numeric_tld = t
        .rsplit('.')
        .next()
        .is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()));
    valid_labels && !numeric_tld
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_base_url_and_digit_extraction_work() {
        assert_eq!(resolve_auth_base_url(false, "https://custom.io"), "");
        assert_eq!(resolve_auth_base_url(true, "  "), "https://");
        assert_eq!(
            resolve_auth_base_url(true, " https://relay.nythe.dev "),
            "https://relay.nythe.dev"
        );
        assert_eq!(extract_digits_clamped("code: 123-456 789", 6), "123456");
        assert!(is_valid_six_digit_otp("042918"));
        assert!(!is_valid_six_digit_otp("12345"));
        assert!(!is_valid_six_digit_otp("12a456"));
    }

    #[test]
    fn account_and_security_form_validators_enforce_bounds() {
        assert!(is_valid_email_input("ops@nythe.dev"));
        assert!(!is_valid_email_input("ops@localhost"));
        assert!(!is_valid_email_input("bad email@nythe.dev"));

        assert!(can_submit_password_change("old", "12345678"));
        assert!(!can_submit_password_change("", "12345678"));
        assert!(!can_submit_password_change("old", "short"));

        assert!(can_submit_password_reset(0, "a@b.c", "", ""));
        assert!(!can_submit_password_reset(0, "invalid", "", ""));
        assert!(can_submit_password_reset(
            1,
            "",
            "0123456789abcdef0123456789abcdef",
            "longpassword12"
        ));
        assert!(!can_submit_password_reset(1, "", "short", "longpassword12"));

        assert!(can_submit_account_deletion("", false, "", ""));
        assert!(!can_submit_account_deletion("", true, "", ""));
        assert!(can_submit_account_deletion("", true, "secret", ""));
        assert!(can_submit_account_deletion(
            "ABCD1234", true, "", "ABCD1234"
        ));
        assert!(!can_submit_account_deletion("ABCD1234", true, "", "SHORT"));

        assert!(can_submit_backup_password("tencharspw", false));
        assert!(!can_submit_backup_password("ninechars", false));
        assert!(can_submit_backup_password("x", true));
        assert!(!can_submit_backup_password("   ", true));

        assert!(can_submit_custom_domain("mail.nythe.dev"));
        assert!(!can_submit_custom_domain("localhost"));
        assert!(!can_submit_custom_domain(".nythe.dev"));
    }
}
