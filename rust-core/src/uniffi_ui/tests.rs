use super::*;

#[test]
fn uniffi_ui_exports_return_complete_catalogs_and_tokens() {
    assert_eq!(uniffi_core_fifty_one_icon_keys().len(), 51);
    assert_eq!(uniffi_icon_catalog().len(), 74);
    assert!(uniffi_icon_spec("NytheMark".into()).is_some());

    let dark = uniffi_resolve_theme_tokens(true, false, "monochrome".into());
    assert_eq!(dark.colors.surface, 0xFF0D0E11);
    let amoled = uniffi_resolve_theme_tokens(true, true, "cobalt".into());
    assert_eq!(amoled.colors.surface, 0xFF000000);
    assert!(uniffi_wcag_contrast_ratio(dark.colors.on_surface, dark.colors.surface) >= 4.5);

    assert_eq!(uniffi_accent_palette_catalog().len(), 5);
    assert_eq!(
        uniffi_accent_palette_for_app_icon("turkish_turquoise".into()),
        "turkish_turquoise"
    );
    assert_eq!(
        uniffi_accent_palette_for_app_icon("nythe_crimson".into()),
        "nythe_blue"
    );
    assert_eq!(uniffi_privacy_rule_templates().len(), 3);
    assert_eq!(uniffi_app_icon_palette_catalog().len(), 5);
    assert_eq!(uniffi_typography_scale().len(), 17);
    assert_eq!(uniffi_brand_emblem_geometry().viewport_size, 108.0);
    assert_eq!(uniffi_splash_choreography().emblem_size_dp, 116.0);
    assert_eq!(uniffi_access_key_expiry_options().len(), 5);
    assert_eq!(uniffi_alias_sort_options().len(), 7);
    assert_eq!(uniffi_alias_filter_dialog_options().len(), 8);
    assert_eq!(uniffi_pause_duration_units().len(), 3);
    assert_eq!(uniffi_dark_mode_options().len(), 3);
    assert_eq!(uniffi_default_alias_format_options().len(), 3);
    assert_eq!(
        uniffi_totp_otpauth_uri("".into(), "u@e.co".into(), "JBSWY3DP".into()),
        "otpauth://totp/Nythe:u%40e.co?secret=JBSWY3DP&issuer=Nythe"
    );
}
