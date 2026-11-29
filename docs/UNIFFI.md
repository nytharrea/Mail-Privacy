# UniFFI boundary

## What is exposed

`rust-core/src/uniffi_store.rs`, `rust-core/src/uniffi_records.rs`, and `rust-core/src/uniffi_api.rs` define the typed Kotlin-facing FFI surface over `uniffi 0.32.2`. Every domain entity, application snapshot, workflow outcome, backup codec error, and presenter view is strongly typed across the boundary.

| Rust item | Kotlin shape | Notes |
|---|---|---|
| `MailxAppEngine` (object) | `MailxAppEngine()` | Process-scoped Rust application engine owning `AppStore`; created in `MailxViewModel` and closed in `onCleared()` |
| `AppSnapshotRecord` (record) | data class | Complete reactive app snapshot (`shell`, `aliases`, `aliasPage`, `overview`, `filter`, `defaults`, `theme`, `recipients`, `customDomains`, `dnsConfig`, `dnsChecks`, `rules`, `blocklist`, `diagnosticLogs`, `userAccount`, `accessKeys`, `passkeys`, `announcements`) |
| `ActionOutcomeRecord` (record) | data class | Standard mutation/query result carrying updated `AppSnapshotRecord`, `ok`, `toast`, `error`, `requiresTotp`, `requiresStepUp`, `createdText` |
| `SecureStorePort` (foreign trait) | interface | Implemented by `AndroidSecureStoreAdapter` (Tink AES-256-GCM + Android Keystore DataStore) |
| `uniffiRead*` / `uniffiRun*` workflows | top-level functions | Headless OS workflows for Quick Widget, Privacy Stats Widget, Pinned Aliases Widget, Quick Settings Tile, Autofill (`uniffiClassifyAutofillField`, `uniffiReadAutofillFillPlan`), Alias Watch Worker, and Reverse-Alias bootstrap |
| `uniffiEncryptBackupContainer` / `uniffiDecryptBackupContainer` / `uniffiBuildSettingsBackupJson` / `uniffiPlanSettingsBackupRestore` | top-level functions | Wire-compatible `MAILXBKP` v1 crypto (PBKDF2-HMAC-SHA256 310k + AES-256-GCM + 41-byte AAD) and strict restore planner |
| Typed presenters & draft builders | top-level functions | `uniffiRuleCatalog`, `uniffiDnsSetupCards`, `uniffiInspectPgpKey`, `uniffiAnalyzeBounce`, `uniffiSimulateRuleTyped`, `uniffiTotpPreview`, `uniffiQrMatrix`, `uniffiReverseAlias`, `uniffiWildcardAddress`, `uniffiBuildAliasCreateJson`, `uniffiActivityRingSegments`, `uniffiFormatGroupedInt`, `uniffiNatoPhoneticPairs` |
| `MailxCore` (object) | `MailxCore()` | Lower-level shell/session facade retained for direct contract parity |

On the Kotlin side, `ui/model/UiAlias.kt` aliases the generated UniFFI records directly (`typealias UiAlias = AliasDetailRecord`, etc.), and `ui/viewmodel/MailxViewModel.kt` is a thin coroutine/StateFlow observer over `MailxAppEngine`.

## Generated package and file

`rust-core/uniffi.toml` sets the Kotlin package to `net.mailx.android.core.uniffi` and the library name to `mailx_core`. The generated Kotlin lives in `android-app/app/src/main/java/net/mailx/android/core/uniffi/mailx_core.kt`. It is produced in CI, ignored by Git, and must not be committed.

Manual equivalent:

```bash
cargo ndk -t arm64-v8a -o android-app/app/src/main/jniLibs \
  build --release -p mailx-core --features "network,uniffi"
uniffi-bindgen generate --library android-app/app/src/main/jniLibs/arm64-v8a/libmailx_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

Keep Cargo release `strip` disabled: `uniffi-bindgen` reads component metadata from the compiled library.

## Android requirements

- JNA (`net.java.dev.jna:jna` AAR) loads `libmailx_core.so` at runtime.
- `proguard-rules.pro` keeps `net.mailx.android.core.uniffi.**` and the JNA classes.
- Generated bindings must be present before running Gradle compile/test/assemble tasks.

## Security contract for `SecureStorePort`

Android implements `SecureStorePort` with hardware-backed Android Keystore + Tink AEAD (`AndroidSecureStoreAdapter`). Keys are validated in Rust (`mailx-security::secure_store::validate_secure_store_key`) before crossing to Kotlin, and Rust drops mutex locks before invoking any foreign callback. Sensitive tokens and keys stay in Keystore/Tink and `SecretString` / `Zeroizing` buffers in Rust memory and are never logged.
