# Architecture

## Current architecture

The repository is **Rust-first and Rust-dominant**: Rust owns the domain model, application state store, API orchestration, encrypted backup crypto, headless OS workflows, autofill classification & ranking, and pure presenters across seven Cargo crates. Kotlin and Jetpack Compose remain strictly a thin Android presentation and OS platform-integration shell (lifecycle, permissions, system UI, widgets, Credential Manager, Keystore/Tink). The facade preserves the native library name `libmailx_core.so`.

| Crate | Responsibility | Main contents |
|---|---|---|
| `mailx-domain` | Canonical domain entities & pure operations | `entities` (`Recipient`, `Rule`, `BlocklistItem`, `DnsConfig`, `DiagnosticLog`, `UserAccount`, `AccountDefaults`, `ThemePreferences`, `AliasCreateDraft`, `AutofillFieldSignals`), `models`, `alias_engine`, `alias_watch`, `csv_engine`, `telemetry`, `tracker_db`, `catalog` |
| `mailx-utils` | Shared low-level helpers and secret handling | validation/encoding helpers, OS-CSPRNG random helpers, path-segment encoding, `SecretString` |
| `mailx-security` | Local security inspection, engines & encrypted backup codec | `backup_codec` (`MAILXBKP` v1 PBKDF2-HMAC-SHA256 310k + AES-256-GCM + AAD via `ring` & strict restore planner), RFC-4880 OpenPGP armor/packet inspector, DNS record builder/validator, RFC-3463 MTA bounce diagnostics, RFC-6238 TOTP, rules simulator, secure-store key validation |
| `mailx-network` | Mailx HTTP client | transport abstraction, host/credential policy, Access Key Lite route guard, authentication, step-up auth (`80001`), API requests, single-flight token refresh |
| `mailx-application` | Application use cases and API action orchestration | controller and action endpoint mapping |
| `mailx-runtime` | Complete Rust-owned application engine, workflows & presenters | `store` (`AppStore` + `AppSnapshot` owning hydration, filtering, pagination, optimistic mutations & rollback, settings, account/2FA/passkeys/CSV), `workflows` (headless OS workflows for widgets, QS tile, autofill planner, alias watch polling, reverse-alias bootstrap), `presenters` (typed DNS cards, PGP, bounce, TOTP, QR, NATO, activity ring geometry, rule simulator, security posture), `app_shell`, `skeleton` |
| `mailx-core` | Android FFI facade | single UniFFI boundary (`MailxAppEngine`, `MailxCore`, `SecureStorePort`, typed records & top-level `uniffi_*` helpers) |

## Dependency direction

Dependencies are intentionally acyclic:

- `mailx-domain` depends on nothing in the workspace.
- `mailx-utils` depends on `mailx-domain`.
- `mailx-security` depends only on `mailx-domain`.
- `mailx-network` depends on `mailx-domain` and `mailx-utils`.
- `mailx-application` depends on `mailx-domain`, `mailx-network` and `mailx-utils`.
- `mailx-runtime` depends on `mailx-domain`, `mailx-security`, `mailx-utils`, and optionally `mailx-network` + `mailx-application` (under the `network` feature).
- `mailx-core` is the outer facade and composes every other crate.

Domain, security, runtime and network crates must not depend on Android or UniFFI. Only `mailx-core` knows about the FFI layer; keep that glue thin and do not place business rules in it.

## Boundary between Kotlin and Rust

A single **UniFFI** boundary (`uniffi 0.32.2`, Kotlin bindings via JNA) connects Kotlin and Rust:

- **Primary Application Engine (`MailxAppEngine`).** A process-scoped UniFFI object in `rust-core/src/uniffi_store.rs` owning the entire `AppStore`: app-shell navigation state (`Route`, `Sheet`, `SessionCapability`, `authenticated`, `can_go_back`, `revision`), typed domain state (`aliases`, `recipients`, `custom_domains`, `rules`, `blocklist`, `diagnostic_logs`, `user_account`, `defaults`, `theme`, `overview`, `alias_page`), active session state (`SecretString` + `MailxClient`), `SecureStorePort` persistence, optimistic mutations with rollback, and all typed API actions. Details: [UNIFFI.md](UNIFFI.md).
- **Headless OS Workflows & Backup Codec.** Widgets (`QuickAliasWidgetProvider`, `PrivacyStatsWidgetProvider`, `PinnedAliasesWidgetService`), Quick Settings tile (`QuickAliasTileService`), `MailxAutofillService`, `AutofillCreateAliasActivity`, `ReverseAliasSendActivity`, `AliasWatchWorker`, and `EncryptedBackupCodec`/`MailxBackupRepository` all call Rust directly over `SecureStorePort` (`AndroidSecureStoreAdapter`) with zero duplicated business logic in Kotlin.
- **Thin Kotlin Observer (`MailxViewModel`).** Collects `AppSnapshotRecord` into a single `StateFlow`, dispatches blocking Rust engine calls on `Dispatchers.IO`, and bridges Android Credential Manager Passkey UI. `UiAlias.kt` aliases UniFFI records directly (`typealias UiAlias = AliasDetailRecord`, etc.).

## Ownership rules

- Rust owns canonical domain models, application state, optimistic mutations, validation, cryptography (`MAILXBKP` v1), local security analysis, autofill heuristics/ranking, headless OS workflows, and HTTP transport.
- Kotlin owns Android lifecycle, permissions, Compose Carbon Slate v3 rendering, Android system surfaces (AutofillService, AppWidgetProvider, TileService, WorkManager), Credential Manager Passkey UI, and Keystore/Tink encrypted DataStore (`SecurePrefsManager`).
- ViewModels observe Rust snapshots and forward user intent; they do not pack API JSON payloads or duplicate domain logic.
- Sensitive values must not be logged. Credentials stay in the hardware-backed Keystore/Tink DataStore path and `SecretString` / `Zeroizing` buffers in Rust memory.

## Randomness, secrets and network policy

- All randomness comes from the operating-system CSPRNG ([ADR 0001](adr/0001-os-csprng-for-all-randomness.md)).
- Credentials are sent only to the host the user entered, over HTTPS, with same-origin redirects only, strict 10 MiB response-size rejection, Access Key Lite pre-flight route gating, public-endpoint credential stripping, and single-flight 401 token refresh ([ADR 0002](adr/0002-network-host-and-credential-policy.md)).
- TLS relies on strict `rustls` certificate and hostname verification ([ADR 0006](adr/0006-certificate-pinning-and-rotation-policy.md)).
- `SecretString` and backup KDF keys (`Zeroizing<[u8; 32]>`) zeroize on drop.

## Storage boundary

Encrypted preferences and Android Keystore remain in the Android layer (`SecurePrefsManager` using pure DataStore `Flow` + `suspend`, Tink AES-256-GCM, and hardware-backed Android Keystore). `AndroidSecureStoreAdapter` implements the foreign `SecureStorePort` UniFFI callback interface and is passed to `MailxAppEngine` and headless Rust workflows so Rust reads, persists, rotates, and clears state through Keystore-backed storage without exposing business logic to Kotlin.

## Validation

The reusable `rust-checks` workflow runs `cargo fmt --check`, Clippy with `-D warnings` (both `--all-features` and `--no-default-features`), and the full workspace + integration test suite on the toolchain pinned in `rust-toolchain.toml`. The Android jobs cross-compile the UniFFI native library, verify 16 KB ELF alignment, generate the Kotlin bindings, and run Gradle (`testDebugUnitTest`, `assembleDebugAndroidTest`, Debug and Signed Release builds).
