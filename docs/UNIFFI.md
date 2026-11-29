# UniFFI Boundary

Mailx connects Kotlin and Rust through a **single UniFFI `0.32.2` boundary** (`libmailx_core.so` via JNA). All legacy handwritten JNI code (`jni_bridge.rs`, `external fun`, `System.loadLibrary`, and the `jni` crate) has been removed.

---

## Exported Surface

Defined across `rust-core/src/uniffi_store.rs`, `rust-core/src/uniffi_records.rs`, `rust-core/src/uniffi_api.rs`, and `rust-core/src/secure_store_port.rs`:

| Rust Item | Kotlin Shape | Purpose |
|---|---|---|
| `MailxAppEngine` (object) | `MailxAppEngine()` | Process-scoped Rust engine owning `AppStore`; instantiated by `MailxViewModel` and closed in `onCleared()` |
| `AppSnapshotRecord` (record) | `data class` | Immutable reactive snapshot (`shell`, `aliases`, `aliasPage`, `overview`, `filter`, `defaults`, `theme`, `recipients`, `customDomains`, `dnsConfig`, `dnsChecks`, `rules`, `blocklist`, `diagnosticLogs`, `userAccount`, `accessKeys`, `passkeys`, `announcements`) |
| `ActionOutcomeRecord` (record) | `data class` | Standard action result carrying the updated `AppSnapshotRecord`, `ok`, `toast`, `error`, `requiresTotp`, `requiresStepUp`, `createdText` |
| `SecureStorePort` (foreign trait) | `interface` | Implemented by `AndroidSecureStoreAdapter` over Keystore + Tink AES-256-GCM DataStore |
| `uniffiRead*` / `uniffiRun*` workflows | top-level functions | Headless OS workflows for Quick Alias Widget, Privacy Stats Widget, Pinned Aliases Widget, Quick Settings Tile, Autofill (`uniffiClassifyAutofillField`, `uniffiReadAutofillFillPlan`), Alias Watch Worker, and Reverse-Alias bootstrap |
| `uniffiEncryptBackupContainer` / `uniffiDecryptBackupContainer` / `uniffiBuildSettingsBackupJson` / `uniffiPlanSettingsBackupRestore` | top-level functions | Wire-compatible `MAILXBKP` v1 crypto (PBKDF2-HMAC-SHA256 310k + AES-256-GCM + 41-byte AAD) and atomic restore planner |
| Typed presenters & catalogs | top-level functions | `uniffiAliasNoteColorCatalog`, `uniffiRuleCatalog`, `uniffiDnsSetupCards`, `uniffiInspectPgpKey`, `uniffiAnalyzeBounce`, `uniffiSimulateRuleTyped`, `uniffiTotpPreview`, `uniffiQrMatrix`, `uniffiReverseAlias`, `uniffiWildcardAddress`, `uniffiBuildAliasCreateJson`, `uniffiActivityRingSegments`, `uniffiFormatGroupedInt`, `uniffiNatoPhoneticPairs` |
| `MailxCore` (object) | `MailxCore()` | Lower-level shell/session facade retained for direct contract parity |

On the Kotlin side, `android-app/app/src/main/java/net/mailx/android/ui/model/UiAlias.kt` aliases the generated records directly (`typealias UiAlias = AliasDetailRecord`, etc.), eliminating parallel Kotlin DTO mapping layers.

---

## Generated Bindings & Build Commands

`rust-core/uniffi.toml` sets the Kotlin package to `net.mailx.android.core.uniffi` and the library name to `mailx_core`. Generated code is written to:

```text
android-app/app/src/main/java/net/mailx/android/core/uniffi/mailx_core.kt
```

This file is ignored by Git and generated automatically in CI (`.github/actions/generate-uniffi-bindings`). Manual generation:

```bash
# 1. Cross-compile Android .so
cargo ndk -t arm64-v8a -o android-app/app/src/main/jniLibs \
  build --release --locked -p mailx-core --features "network,uniffi"

# 2. Build host .so so Gradle JVM unit tests execute live against Rust
cargo build --locked -p mailx-core --features "network,uniffi"

# 3. Generate Kotlin UniFFI bindings
uniffi-bindgen generate \
  --library android-app/app/src/main/jniLibs/arm64-v8a/libmailx_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

> **Important:** Keep Cargo `[profile.release]` `strip` disabled. `uniffi-bindgen` extracts component metadata directly from the compiled shared library; stripping removes that metadata.

---

## Android Packaging & JVM Testing

- **Runtime:** `net.java.dev.jna:jna:5.19.1@aar` packages `libjnidispatch.so` for all Android ABIs.
- **JVM Unit Tests:** `android-app/app/build.gradle.kts` adds `testImplementation("net.java.dev.jna:jna:5.19.1")` and configures `jna.library.path` to `../target/debug`, allowing JVM security tests (`SecureStorageSecurityUnitTest`) to execute live against the compiled Rust core.
- **R8 / ProGuard:** `android-app/app/proguard-rules.pro` preserves `net.mailx.android.core.uniffi.**` and JNA dispatch classes.

---

## `SecureStorePort` Security Contract

1. Every storage key is validated in Rust (`mailx_security::secure_store::validate_secure_store_key`) before crossing into Kotlin.
2. Rust releases all internal mutex locks prior to invoking any `SecureStorePort` callback, preventing lock-inversion deadlocks across FFI.
3. Sensitive credentials remain in Keystore-wrapped Tink DataStore on disk and in `SecretString` / `Zeroizing` buffers in Rust memory, and are never logged.
