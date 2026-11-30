//! UniFFI bindings for Rust-owned UI design tokens, vector icons, brand emblem
//! geometry, chart layout, option catalogs, and typed screen presenters.

mod design;
mod presenters;
mod schemas;

#[cfg(test)]
mod tests;

pub use design::*;
pub use presenters::*;
pub use schemas::*;

use crate::uniffi_api::SubscriptionBanner;
use crate::uniffi_records::{
    AccountDefaultsRecord, AliasDetailRecord, RecipientRecord, ThemePreferencesRecord,
    UserAccountRecord,
};
use nythe_domain::{entities, models};

pub(super) fn banner_to_domain(b: SubscriptionBanner) -> models::SubscriptionBanner {
    match b {
        SubscriptionBanner::None => models::SubscriptionBanner::None,
        SubscriptionBanner::GracePeriod { active_until } => {
            models::SubscriptionBanner::GracePeriod { active_until }
        }
        SubscriptionBanner::LimitedAccess { active_until } => {
            models::SubscriptionBanner::LimitedAccess { active_until }
        }
        SubscriptionBanner::PendingDelete { terminated_at } => {
            models::SubscriptionBanner::PendingDelete { terminated_at }
        }
        SubscriptionBanner::Outage => models::SubscriptionBanner::Outage,
    }
}

pub(super) fn alias_record_to_domain(a: AliasDetailRecord) -> models::Alias {
    models::Alias {
        id: a.id,
        name: a.name,
        description: a.description,
        recipients: a.recipients,
        from_name: a.from_name,
        enabled: a.enabled,
        pinned: a.pinned,
        wildcard: a.wildcard,
        origin: a.origin,
        paused_until: (!a.paused_until.is_empty()).then_some(a.paused_until),
        created_at: (!a.created_at.is_empty()).then_some(a.created_at),
        updated_at: (!a.updated_at.is_empty()).then_some(a.updated_at),
        deleted_at: (!a.deleted_at.is_empty()).then_some(serde_json::Value::String(a.deleted_at)),
        stats: models::AliasStats {
            forwards: a.forwards.max(0) as i64,
            blocks: a.blocks.max(0) as i64,
            replies: a.replies.max(0) as i64,
            sends: a.sends.max(0) as i64,
        },
        is_custom_domain: a.is_custom_domain,
        is_domain_verified: Some(a.is_domain_verified),
        is_domain_enabled: a.is_domain_enabled,
    }
}

pub(super) fn recipient_record_to_domain(r: RecipientRecord) -> entities::Recipient {
    entities::Recipient {
        id: r.id,
        created_at: r.created_at,
        email: r.email,
        is_active: r.is_active,
        pgp_key: r.pgp_key,
        pgp_enabled: r.pgp_enabled,
        pgp_inline: r.pgp_inline,
    }
}

pub(super) fn defaults_record_to_domain(d: AccountDefaultsRecord) -> entities::AccountDefaults {
    entities::AccountDefaults {
        default_domain: d.default_domain,
        default_recipient: d.default_recipient,
        default_format: d.default_format,
        default_from_name: d.default_from_name,
        available_domains: d.available_domains,
        available_recipients: d.available_recipients,
        block_trackers: d.block_trackers,
        remove_header: d.remove_header,
        log_issues: d.log_issues,
        unsubscribe_behaviour: d.unsubscribe_behaviour,
    }
}

pub(super) fn theme_record_to_domain(t: ThemePreferencesRecord) -> entities::ThemePreferences {
    entities::ThemePreferences {
        dark_mode_mode: t.dark_mode_mode,
        dynamic_color_enabled: t.dynamic_color_enabled,
        amoled_dark_enabled: t.amoled_dark_enabled,
        accent_palette_key: t.accent_palette_key,
        alias_note_color_key: t.alias_note_color_key,
        start_tab_key: t.start_tab_key,
        app_icon_key: t.app_icon_key,
        expressive_motion_enabled: t.expressive_motion_enabled,
        reduced_motion_enabled: t.reduced_motion_enabled,
    }
}

pub(super) fn account_record_to_domain(a: UserAccountRecord) -> entities::UserAccount {
    entities::UserAccount {
        id: a.id,
        created_at: a.created_at,
        email: a.email,
        is_active: a.is_active,
        totp_enabled: a.totp_enabled,
        has_password: a.has_password,
        sub_status: a.sub_status,
        sub_active_until: a.sub_active_until,
        sub_tier: a.sub_tier,
        totp_setup_secret: a.totp_setup_secret,
        totp_setup_uri: a.totp_setup_uri,
        totp_backup_codes: a.totp_backup_codes,
        newly_created_access_key_token: a.newly_created_access_key_token,
        delete_account_otp: a.delete_account_otp,
    }
}
