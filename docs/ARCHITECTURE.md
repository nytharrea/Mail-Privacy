# Architecture

## Current architecture

The Rust core is split into seven Cargo crates: six capability crates and the `mailx-core` facade. The Android application keeps Kotlin and Jetpack Compose for presentation and for Android platform integration (lifecycle, permissions, system UI, widgets, Credential Manager, Keystore/Tink). Rust owns application state, session lifecycle, domain rules, security logic and the service client. The facade preserves the native library name `libmailx_core.so`.

| Crate | Responsibility | Main contents |
|---|---|---|
| `mailx-domain` | Domain types and pure domain operations | models, subscription banners, alias engine & autofill ranking, CSV, 0-indexed telemetry, tracker DB, catalog |
| `mailx-utils` | Shared low-level helpers and secret handling | validation/encoding helpers, OS-CSPRNG random helpers, path-segment encoding, `SecretString` |
| `mailx-security` | Local Mailx security inspection & engines | RFC-4880 OpenPGP armor/packet inspector, DNS record builder/validator, RFC-3463 MTA bounce diagnostics, RFC-6238 TOTP (RustCrypto HMAC-SHA1), rules simulator, secure-store key validation |
| `mailx-network` | Mailx HTTP client | transport abstraction, host/credential policy, Access Key Lite route guard, authentication, step-up auth (`80001`), API requests, single-flight token refresh |
| `mailx-application` | Application use cases and API action orchestration | controller and action endpoint mapping |
| `mailx-runtime` | Runtime state and composition of local capabilities | typed app-shell state machine (`app_shell`, `core` with `SessionCapability`), overview snapshot builder, trackers deep-link decoder, skeleton runtime |
| `mailx-core` | Android FFI facade | single UniFFI boundary (`MailxCore` object, `SecureStorePort` callback interface, and UniFFI-exported local helpers) |

## Dependency direction

Dependencies are intentionally acyclic:

- `mailx-domain` depends on nothing in the workspace.
- `mailx-utils` depends on `mailx-domain`.
- `mailx-security` depends only on `mailx-domain`.
- `mailx-network` depends on `mailx-domain` and `mailx-utils`.
- `mailx-application` depends on `mailx-domain`, `mailx-network` and `mailx-utils`.
- `mailx-runtime` depends on `mailx-domain`, `mailx-security` and `mailx-utils`.
- `mailx-core` is the outer facade and composes every other crate.

Domain, security, runtime and network crates must not depend on Android or UniFFI. Only `mailx-core` knows about the FFI layer; keep that glue thin and do not place business rules in it.

## Boundary between Kotlin and Rust

A single **UniFFI** boundary (`uniffi 0.32.2`, Kotlin bindings via JNA) connects Kotlin and Rust. The legacy handwritten JNI layer (`jni_bridge.rs`, `external fun`, `System.loadLibrary`, and the `jni` crate) has been completely removed:

- **Stateful core (`MailxCore`).** A process-scoped UniFFI object owning app-shell navigation state (`Route`, `Sheet`, `SessionCapability`, `authenticated`, `can_go_back`, `revision`), active session state (`SecretString` credentials + shared `MailxClient`), `SecureStorePort` persistence, `OverviewSnapshot` computation, autofill suggestion resolution, trackers deep-link decoding, step-up authentication, and authenticated API orchestration. Details: [UNIFFI.md](UNIFFI.md).
- **Stateless local helpers.** Local analysis, validation, CSV, TOTP, PGP, MTA bounce analysis, and rule simulation helpers are exposed via `#[uniffi::export]` top-level functions in `rust-core/src/uniffi_api.rs`.
- **Kotlin entry points.** `AppShell.kt` manages the process-scoped `MailxCore` lifecycle, attaches `AndroidSecureStoreAdapter`, and dispatches blocking network calls on `Dispatchers.IO`. `MailxRustBridge.kt` adapts UniFFI calls for ViewModel, workers, `MailxAutofillService`, and widgets.

## App shell

`mailx-runtime::app_shell` is a pure state machine: `AppState::reduce(event) -> Result<AppState, AppError>`.

- Routes: `Home`, `Aliases`, `Recipients`, `Rules`, `Settings`.
- Session capabilities: `FullWeb` (Email/Passkey cookie session) vs `AccessKeyLite` (upstream API Access Key, which gates web-only sheets `Account`, `Diagnostics`, `StepUpAuth` and flags restricted routes).
- Sheets: a typed kind per bottom sheet (13 kinds, including `StepUpAuth`). Sheet payloads such as the alias being managed stay in Kotlin; Rust tracks only which kind is open.
- Navigation and sheets require authentication. Signing out resets the route to `Home`, resets capability, and closes any sheet.
- `Back` follows Android's fixed start-destination rule: close the open sheet first, otherwise return to `Home`, otherwise the event is rejected and the system handles Back.
- Every accepted event increments `revision`; rejected events change nothing.

Compose renders the mirrored state (`currentTab`, `activeSheet`, `sessionCapability`, `canGoBack`) and forwards user intent as events. The ViewModel does not decide whether a transition is legal.

## Ownership rules

- Rust owns canonical business rules, domain validation, deterministic transformations, local analysis, shell state, active session state and API client behavior.
- Kotlin owns Android lifecycle, permissions, system UI, AutofillService, widgets, Keystore/Tink encryption, and Carbon Slate v3 rendering.
- ViewModels adapt Rust results to UI state; they must not become a second business-logic implementation.
- The FFI layer is a boundary only. Do not put business rules in it.
- Network calls must not run on the main thread. Calls are bounded by timeouts; cooperative cancellation is future work.
- Sensitive values must not be logged. Credentials stay in the hardware-backed Keystore/Tink DataStore path and `SecretString` in Rust memory.

## Randomness, secrets and network policy

- All randomness comes from the operating-system CSPRNG ([ADR 0001](adr/0001-os-csprng-for-all-randomness.md)).
- Credentials are sent only to the host the user entered, over HTTPS, with same-origin redirects only, strict 10 MiB response-size rejection, Access Key Lite pre-flight route gating, public-endpoint credential stripping, and single-flight 401 token refresh ([ADR 0002](adr/0002-network-host-and-credential-policy.md)).
- TLS relies on strict `rustls` certificate and hostname verification; certificate pinning is intentionally deferred until a full rotation and recovery plan is in place ([ADR 0006](adr/0006-certificate-pinning-and-rotation-policy.md)).
- `SecretString` zeroizes on drop and compares in constant time.

## Storage boundary

Encrypted preferences and Android Keystore remain in the Android layer (`SecurePrefsManager` using pure DataStore `Flow` + `suspend`, Tink AES-256-GCM, and hardware-backed Android Keystore). `AndroidSecureStoreAdapter` implements the foreign `SecureStorePort` UniFFI callback interface and is attached to `MailxCore` at startup so Rust can restore, persist, rotate, and clear session credentials without exposing raw keys to Kotlin UI logic.

## Offline-first boundary

Local-only analysis (RFC-4880 PGP key inspection, RFC-6238 TOTP preview, RFC-3463 MTA bounce diagnostics, local rule simulation, reverse-alias/wildcard generation, and offline trackers-report `#fragment` decoding) stays usable without network access. Server-backed operations (authentication, alias CRUD, recipients, rules and delivery telemetry) expose explicit loading, stale-data and offline/error states. Do not imply that a server mutation succeeded until the server confirms it.

## Validation

The reusable `rust-checks` workflow runs `cargo fmt --check`, Clippy with `-D warnings` (all features and no default features) and the full test suite on the toolchain pinned in `rust-toolchain.toml`. The CI and release workflows both call it, and the release is gated by it. The Android jobs cross-compile the UniFFI native library, verify 16 KB ELF alignment for the Rust libraries and for every library inside the built APKs, generate the Kotlin bindings and run Gradle (`testDebugUnitTest`, `assembleDebugAndroidTest`, Debug and Signed Release builds). A passing build is still not a substitute for testing installation, login, lifecycle, offline behavior and FFI calls on a device; see [STATUS.md](STATUS.md) for the verification checklist.
