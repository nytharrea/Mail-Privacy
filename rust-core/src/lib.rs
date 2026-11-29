// Stable Android-facing facade. Domain and feature modules live in focused crates.
pub use nythe_application::controller;
pub use nythe_domain::{
    alias_engine, alias_watch, brand, catalog, charts, csv_engine, deep_links, entities, icons,
    models, telemetry, theme, tracker_db, validators,
};
pub use nythe_network::{client, NytheClient, NytheError};
pub use nythe_runtime::{presenters, screen_presenters, skeleton, store, ui_schemas, workflows};
pub use nythe_security::{
    backup_codec, dns_security, mta_diagnostics, pgp_inspector, rules_engine, secure_store,
    totp_engine, webauthn,
};
pub use nythe_utils::{secret, utils, SecretString};

pub use nythe_domain::models::*;
pub use nythe_runtime::skeleton::{
    analyze_mta_bounce_log, compute_overview_snapshot, compute_seven_day_telemetry,
    decode_and_audit_trackers, decode_trackers_snapshot, filter_and_sort_aliases,
    format_aliases_csv_export, generate_totp_token, get_skeleton_info, inspect_openpgp_key_armor,
    parse_aliases_csv_import, simulate_rule_evaluation, NytheSkeletonRuntime, OverviewSnapshot,
    TrackersReportSnapshot,
};
pub use nythe_utils::utils::{
    build_aliases_query_path, decode_trackers_report, encode_nato_phonetic, encode_qr_matrix,
    generate_random_suffix, generate_reverse_alias, generate_wildcard_on_the_fly,
    validate_access_key,
};

pub use nythe_runtime::app_shell;
pub use nythe_runtime::NytheCore;

#[cfg(feature = "uniffi")]
pub mod uniffi_api;
#[cfg(feature = "uniffi")]
pub mod uniffi_records;
#[cfg(feature = "uniffi")]
pub mod uniffi_store;
#[cfg(feature = "uniffi")]
pub mod uniffi_ui;

#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!();

#[cfg(feature = "uniffi")]
pub mod secure_store_port;
