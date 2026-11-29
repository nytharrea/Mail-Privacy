# ADR 0008: Rust-dominant application store, workflows, and presenters

Status: accepted, 2026-11-29 (extends [ADR 0003](0003-typed-rust-core-and-uniffi-boundary.md) and [ADR 0007](0007-typed-alias-rows-and-rust-rule-ownership.md))

## Context

Even after [ADR 0003](0003-typed-rust-core-and-uniffi-boundary.md) and [ADR 0007](0007-typed-alias-rows-and-rust-rule-ownership.md) moved navigation and alias rows behind UniFFI, significant application logic remained duplicated in Kotlin: `MailxViewModel` managed optimistic mutations and domain hydration, Kotlin implemented `MAILXBKP` v1 backup encryption and restore planning, Android widgets/QS Tile/Autofill/Alias Watch each orchestrated their own storage and HTTP workflows, and UI helpers computed DNS/PGP/bounce/ring presentations. Meanwhile, `AppShell.kt` remained an extra Kotlin mapping wrapper around `MailxCore`.

## Decision

- **`crates/mailx-runtime/src/store.rs` (`AppStore`):** Owns the complete application state (`AppSnapshot`), hydration from `SecureStorePort`, filtering/pagination, optimistic mutations with rollback, theme & alias-note-color preferences, and typed API orchestration.
- **`crates/mailx-security/src/backup_codec.rs`:** Owns `MAILXBKP` v1 wire encryption/decryption (`ring` PBKDF2-HMAC-SHA256 310k + AES-256-GCM + 41-byte AAD) and the atomic settings restore planner.
- **`crates/mailx-runtime/src/workflows.rs`:** Owns headless OS workflows for Quick Alias Widget, Privacy Stats Widget, Pinned Aliases Widget, Quick Settings Tile, Autofill classification/ranking, Alias Watch polling, and Reverse-Alias bootstrap directly over `SecureStorePort`.
- **`crates/mailx-runtime/src/presenters.rs`:** Owns pure typed presentations (DNS setup cards, PGP inspection, MTA bounce analysis, rule simulation, TOTP/QR/NATO, activity ring geometry).
- **`rust-core/src/uniffi_store.rs` & `uniffi_records.rs`:** Expose `MailxAppEngine` and strongly typed records directly to Kotlin. `AppShell.kt` is deleted; `UiAlias.kt` typealiases generated UniFFI records directly; `MailxViewModel` is reduced to a thin coroutine + `StateFlow` observer.
- **Host JVM unit tests against real Rust:** `android-app/app/build.gradle.kts` binds `jna.library.path` to `../target/debug` so JVM security tests execute directly against compiled `libmailx_core.so`.

## Consequences

- Rust genuinely constitutes the majority of the codebase (`60%+` Rust vs. `39%` Kotlin with zero `.gitattributes` overrides), and all business/security invariants are unit-tested once in Rust rather than duplicated across languages.
- Kotlin stays focused strictly on Android lifecycle, permissions, Jetpack Compose Carbon Slate v3 rendering, Credential Manager Passkeys, and hardware-backed Android Keystore + Tink DataStore.
