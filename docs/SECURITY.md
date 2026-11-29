# Security & Privacy Model

This document consolidates the security architecture, cryptographic design, Android hardening controls, and FOSS guarantees of **Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)).

---

## 1. Threat Model & Core Guarantees

- **Zero Telemetry & 100% FOSS:** No Google Play Services (`com.google.android.gms`), no Firebase, no crash reporters, no analytics SDKs, no ads, and no bundled third-party fonts. `dependenciesInfo` is disabled for both APKs and App Bundles.
- **Truthful Scope:** Mailx for Android is an API client for an email-aliasing relay service, not a general-purpose email inbox. Local analyzers (OpenPGP inspection, MTA bounce parsing, rule simulation, tracker-report `#fragment` decoding) operate completely offline with zero network calls.
- **OS CSPRNG Only:** Every random alias suffix, word/passphrase selection, UUID, backup salt, and AES-GCM nonce is sourced from the OS CSPRNG via `getrandom` with rejection sampling ([ADR 0001](adr/0001-os-csprng-for-all-randomness.md)).

---

## 2. Network & Credential Policy (`mailx-network`)

Enforced in Rust ([ADR 0002](adr/0002-network-host-and-credential-policy.md)):

- **HTTPS Only:** Non-HTTPS URLs are rejected except exact loopback hosts (`127.0.0.1`, `[::1]`, `localhost`) for local testing. Android additionally sets `android:usesCleartextTraffic="false"`.
- **Origin-Bound Credentials:** Access keys and session tokens are sent **only** to the exact host configured by the user. Redirects to a different origin are blocked so authorization material cannot leak.
- **Public-Endpoint Stripping:** Public routes never receive authentication headers.
- **Access Key Lite Route Gating:** When signed in with an API Access Key rather than a full Email/Passkey Web Session, web-session-only endpoints are rejected pre-flight in Rust.
- **Single-Flight Refresh & Bounded Responses:** Concurrent 401 token refreshes coalesce into a single flight; responses exceeding **10 MiB** are rejected; all requests enforce bounded timeouts.
- **TLS Verification:** Strict `rustls` certificate and hostname verification with `webpki-roots`. Host-scoped SPKI pinning remains intentionally deferred until a verified pin-rotation runbook is tested on physical devices ([ADR 0006](adr/0006-certificate-pinning-and-rotation-policy.md)).
- **Log Redaction:** `HttpRequest` and `HttpResponse` `Debug` implementations redact `Authorization`, `Proxy-Authorization`, `Cookie`, and `Set-Cookie` headers and omit payloads.

---

## 3. Encrypted On-Device Storage (`SecurePrefsManager`)

- **Container:** App-private Android Preferences DataStore (`mailx_secure_store.bin`) accessed exclusively via pure async `Flow` / `suspend` transactions — zero synchronous `runBlocking` wrappers.
- **Encryption:** Serialized payload is authenticated and encrypted with **Google Tink AES-256-GCM**.
- **Hardware-Backed Master Key:** The Tink keyset is wrapped by an **Android Keystore** AES-256-GCM master key:
  - Fresh installs on Android 9+ request a **StrongBox** hardware key when supported.
  - When StrongBox is unavailable, the app falls back to a **hardware-backed TEE** key.
  - **Software-backed master keys are rejected (fail closed).**
  - Existing installs retain their provisioned hardware key so encrypted storage remains readable across upgrades.
- **Durability:** Writes serialize through a single DataStore writer; session authentication and backup-restore flows wait on explicit persistence barriers before reporting success.
- **Memory Hygiene:** Session secrets and backup KDF outputs in Rust use `SecretString` and `Zeroizing<[u8; 32]>` buffers that zeroize on drop and compare in constant time.

---

## 4. Encrypted Settings Backup (`MAILXBKP` v1)

Implemented in `crates/mailx-security/src/backup_codec.rs` using `ring`:

| Parameter | Value |
|---|---|
| Wire Header | `MAILXBKP` magic + version `1` + 16-byte CSPRNG salt + 12-byte CSPRNG nonce + 4-byte iteration count (41-byte AAD) |
| KDF | PBKDF2-HMAC-SHA256 (`310,000` iterations, `Zeroizing<[u8; 32]>` derived key) |
| AEAD Cipher | AES-256-GCM authenticated over the full 41-byte header AAD |
| Restore Policy | Atomic restore planner strictly validates schema & keys; biometric lock and AppSearch opt-in flags are intentionally excluded from restore so backups cannot weaken local device privacy controls |

---

## 5. Android Manifest & Release Hardening Audit

| Control | Configuration |
|---|---|
| Cloud & D2D Backup | `android:allowBackup="false"`, `android:fullBackupContent="false"`, and `data_extraction_rules.xml` explicitly excludes `root`, `file`, `database`, `sharedpref`, and `external` for both `<cloud-backup>` and `<device-transfer>` |
| Cleartext Traffic | `android:usesCleartextTraffic="false"` |
| Permissions | Strictly limited to `INTERNET`, `POST_NOTIFICATIONS`, and `USE_BIOMETRIC` |
| Recents Protection | `setRecentsScreenshotEnabled(false)` on Android 13+ when App Lock is active |
| Exported Components | `MainActivity` (`LAUNCHER`, `trackers-report` deep link, `text/plain` share); `ReverseAliasSendActivity` (`mailto:` `SENDTO` & `PROCESS_TEXT`); `MailxAutofillService` (`BIND_AUTOFILL_SERVICE`); `QuickAliasTileService` (`BIND_QUICK_SETTINGS_TILE`); AppWidgets (`QuickAliasWidgetProvider` validates `EXTRA_APPWIDGET_ID` against active widget IDs). `AutofillCreateAliasActivity`, `StopAliasWatchReceiver`, and `PinnedAliasesWidgetService` are `exported="false"` |
| Release Build & Signing | R8 minification + resource shrinking, ProGuard strips `Log.v/d/i`, APK Signature Scheme **v2 + v3** (`enableV1Signing = false`), 16 KB ELF LOAD alignment + 16 KB `zipalign` verified across all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) and universal APK |
| Logging Scan | Zero `println!`/`eprintln!`/`dbg!` in production Rust crates; zero `Log.v/d/i`/`println`/`printStackTrace` in production Kotlin |

---

## 6. Device-Level Verification

Automated CI verifies Rust cryptography, network policy, backup round-trips, and Android JVM security unit tests live against `libmailx_core.so`, but CI cannot prove a physical handset's hardware Keystore tier. Before shipping public releases, run physical-device verification per [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) (`getMasterKeySecurityLevel()`, StrongBox/TEE behavior, process death, and corrupted-ciphertext fail-closed handling).
