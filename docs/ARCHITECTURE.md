# Architecture

**Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)) is a **Rust-dominant** Android application. Rust owns the canonical domain model, reactive application state store, API client and orchestration, encrypted backup cryptography, headless OS workflows, autofill field classification & ranking, and pure presenters across seven acyclic Cargo crates. Kotlin and Jetpack Compose act strictly as a thin Android presentation and OS platform-integration shell.

```mermaid
flowchart TD
    subgraph Kotlin["Android / Kotlin Shell"]
        UI["Jetpack Compose UI (Carbon Slate v3)"]
        VM["MailxViewModel (StateFlow Observer)"]
        OS["Widgets · QS Tile · Autofill · WorkManager · Intents"]
        STORE["SecurePrefsManager (Keystore StrongBox/TEE + Tink)"]
    end

    subgraph Boundary["Single Typed FFI Boundary"]
        UNI["UniFFI 0.32.2 · libmailx_core.so (JNA)"]
    end

    subgraph Rust["Rust Workspace (7 Crates)"]
        CORE["mailx-core (UniFFI Facade)"]
        RT["mailx-runtime (AppStore, Workflows, Presenters)"]
        APP["mailx-application (Use Cases & Endpoint Orchestration)"]
        NET["mailx-network (ureq + rustls, Host & Auth Policy)"]
        SEC["mailx-security (MAILXBKP v1, PGP, DNS, TOTP, MTA, Rules)"]
        UTIL["mailx-utils (CSPRNG, SecretString, QR, Encoding)"]
        DOM["mailx-domain (Entities, Alias Engine, Telemetry, CSV)"]
    end

    UI --> VM --> UNI
    OS --> UNI
    UNI <-->|"SecureStorePort"| STORE
    UNI --> CORE --> RT
    RT --> APP --> NET
    RT --> SEC --> DOM
    RT --> UTIL --> DOM
    APP --> NET --> UTIL
    APP --> DOM
    NET --> DOM
```

---

## Crate Responsibilities

| Crate | Responsibility | Key Modules |
|---|---|---|
| `mailx-domain` | Canonical domain entities & pure transformations | `entities` (`Alias`, `Recipient`, `Rule`, `BlocklistItem`, `DnsConfig`, `DiagnosticLog`, `UserAccount`, `AccountDefaults`, `ThemePreferences`, `AliasNoteColorSpec`, `AliasCreateDraft`, `AutofillFieldSignals`), `alias_engine`, `alias_watch`, `csv_engine`, `telemetry`, `tracker_db`, `catalog` |
| `mailx-utils` | Shared low-level helpers & secret primitives | OS-CSPRNG generators ([ADR 0001](adr/0001-os-csprng-for-all-randomness.md)), RFC/path encoding, QR matrix generation (`qrcode-rs`), zeroizing `SecretString` |
| `mailx-security` | Local security analysis & backup crypto | `backup_codec` (`MAILXBKP` v1 PBKDF2-HMAC-SHA256 310k + AES-256-GCM + 41-byte AAD via `ring` & atomic restore planner), OpenPGP RFC-4880 inspector, DNS validator, MTA RFC-3463 bounce analyzer, RFC-6238 TOTP, rule simulator, secure-store key validation |
| `mailx-network` | Hardened Mailx HTTP client | Transport abstraction, HTTPS & host/credential policy ([ADR 0002](adr/0002-network-host-and-credential-policy.md)), Access Key Lite pre-flight route guard, step-up auth (`80001`), single-flight 401 refresh, strict 10 MiB body limit |
| `mailx-application` | Use-case & endpoint orchestration | Typed request/response mapping and Mailx API controller actions |
| `mailx-runtime` | Application state store, headless workflows & presenters | `store` (`AppStore` + `AppSnapshot`, hydration, filtering, pagination, optimistic mutations & rollback, theme/note-color persistence), `workflows` (Quick Widget, Privacy Stats Widget, Pinned Aliases Widget, QS Tile, Autofill classification & ranking, Alias Watch polling, Reverse-Alias bootstrap), `presenters` (DNS cards, PGP, bounce, TOTP, QR, NATO, activity ring geometry, rule simulation), `app_shell` |
| `mailx-core` | Android FFI facade (`libmailx_core.so`) | Single UniFFI `0.32.2` boundary (`MailxAppEngine`, `MailxCore`, `SecureStorePort`, typed records & top-level `uniffi_*` functions) |

---

## Acyclic Dependency Direction

- `mailx-domain` depends on no other workspace crate.
- `mailx-utils` and `mailx-security` depend only on `mailx-domain`.
- `mailx-network` depends on `mailx-domain` and `mailx-utils`.
- `mailx-application` depends on `mailx-domain`, `mailx-network`, and `mailx-utils`.
- `mailx-runtime` depends on `mailx-domain`, `mailx-security`, `mailx-utils`, and optionally `mailx-network` + `mailx-application` under the `network` feature.
- `mailx-core` is the sole crate aware of UniFFI; business logic must never live in the FFI glue layer.

---

## Kotlin / Rust Boundary

A single **UniFFI `0.32.2`** boundary (generated Kotlin bindings over JNA; zero handwritten JNI) connects the layers — see [UNIFFI.md](UNIFFI.md) and [ADR 0008](adr/0008-rust-dominant-application-store.md):

1. **`MailxAppEngine` (`rust-core/src/uniffi_store.rs`):** Process-scoped UniFFI object owning the complete `AppStore` — navigation shell (`Route`, `Sheet`, `SessionCapability`, `authenticated`, `can_go_back`, `revision`), typed domain slices (`aliases`, `alias_page`, `overview`, `recipients`, `custom_domains`, `rules`, `blocklist`, `diagnostic_logs`, `user_account`, `defaults`, `theme`), active session secrets (`SecretString`), optimistic mutations with rollback, and persistence through `SecureStorePort`.
2. **Headless OS Workflows:** Widgets (`QuickAliasWidgetProvider`, `PrivacyStatsWidgetProvider`, `PinnedAliasesWidgetService`), Quick Settings tile (`QuickAliasTileService`), `MailxAutofillService`, `AutofillCreateAliasActivity`, `ReverseAliasSendActivity`, `AliasWatchWorker`, and `EncryptedBackupCodec`/`MailxBackupRepository` invoke Rust directly via `SecureStorePort` without duplicating business rules in Kotlin.
3. **Thin Kotlin Observer (`MailxViewModel`):** Holds a single `StateFlow<AppSnapshotRecord>`, dispatches blocking `MailxAppEngine` calls on `Dispatchers.IO`, and bridges Android Credential Manager Passkey prompts. `UiAlias.kt` typealiases UniFFI records directly (`typealias UiAlias = AliasDetailRecord`, etc.).

---

## Storage & Ownership Invariants

- **Rust owns:** canonical entities, state transitions, optimistic rollback, validation, `MAILXBKP` v1 crypto, local security analyzers, autofill heuristics/ranking, headless OS workflows, and HTTP networking.
- **Kotlin owns:** Android lifecycle, permissions, Jetpack Compose Carbon Slate v3 rendering, system surfaces (Autofill, Widgets, QS Tile, WorkManager, Intents), Credential Manager Passkey UI, and hardware-backed Android Keystore + Tink AES-256-GCM DataStore (`SecurePrefsManager`).
- **Keystore boundary:** `AndroidSecureStoreAdapter` implements `SecureStorePort`. Rust validates every storage key before crossing FFI and drops mutex guards before invoking any foreign callback. See [SECURITY.md](SECURITY.md).
