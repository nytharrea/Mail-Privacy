<div align="center">

<img src="assets/branding/mailx-mark.png" alt="Mailx for Android — IVPN Blue and Turkish Red Emblem" width="120" height="120" />

# Mailx for Android

**Your inbox. Your privacy.**

An independent, Rust-core open-source Android client for the [IVPN Mailx](https://github.com/ivpn/mailx) email-aliasing service.

[![CI](https://github.com/nytharrea/Mail-Privacy/actions/workflows/ci.yml/badge.svg)](https://github.com/nytharrea/Mail-Privacy/actions/workflows/ci.yml)
[![Release](https://github.com/nytharrea/Mail-Privacy/actions/workflows/android-release.yml/badge.svg)](https://github.com/nytharrea/Mail-Privacy/actions/workflows/android-release.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-2ea44f.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%201.100%20%2B%20UniFFI-dea584.svg)](docs/ARCHITECTURE.md)
[![Android](https://img.shields.io/badge/Android-8.0%2B%20(API%2026%E2%80%9336)-3ddc84.svg)](docs/BUILD.md)
[![100% FOSS](https://img.shields.io/badge/FOSS-Zero%20GMS%20%7C%20Zero%20Trackers-1f6feb.svg)](docs/SECURITY.md)

</div>

> [!NOTE]
> **Unofficial Client Notice:** **Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)) is an independent community client built against the public API of the open-source [IVPN Mailx](https://github.com/ivpn/mailx) server (hosted at `mailx.net` or self-hosted). It is **not affiliated with, sponsored by, or endorsed by IVPN**.

---

## Highlights

- **Rust-Dominant Core (`60%+` Rust):** Domain logic, reactive application state store (`AppStore`), HTTP networking, `MAILXBKP` v1 backup encryption, headless widget/tile workflows, and local security analyzers live in seven audited Cargo crates exposed over a single typed **UniFFI `0.32.2`** boundary (`libmailx_core.so`).
- **Carbon Slate v3 & Expressive Material 3 UI:** Calm, high-contrast Jetpack Compose interface with **Monochrome Ivory**, **Swiss Cobalt**, **Warm Copper**, **AMOLED Pure Black**, **Light**, and Android 12+ **Dynamic Wallpaper** themes — featuring an animated **Material 3 opening splash** (envelope reveal → diagonal crimson slash sweep), **5 switchable launcher icons** (*IVPN Blue & Red* default, *Turkish Turquoise*, *Ice Turquoise*, *Iznik Night*, *Classic Carbon*) plus Android 13+ monochrome theming, **6 selectable alias note colors**, and clean **green/red status dots** (and muted trash icons for deleted aliases).
- **100% FOSS & Privacy-First:** Zero Google Play Services (`com.google.android.gms`), zero analytics or crash-reporting SDKs, zero bundled third-party fonts, `allowBackup="false"`, and hardware-backed **Android Keystore (StrongBox/TEE) + Tink AES-256-GCM** encrypted DataStore.

---

## Features

### Alias Lifecycle & Daily Flow
- **Aliases-First Overview & Configurable Start Screen:** Compact clickable KPI pills (`Active`, `Pinned`, `Fwd`, `Blk`), one-tap **Quick Create & Copy** with an instant **`Add Note`** snackbar action, pinned/active aliases above the fold, and interactive 7D/90D **Relay Analytics** below — or boot straight into **Aliases** via *Settings → Appearance & Display → Start Screen*.
- **Scannable Alias Rows:** Green/red active/disabled status dots, muted trash icons + strikethrough styling for deleted aliases, optional pin indicator, customizable color-coded alias descriptions (6 WCAG-AA/AAA presets under *Settings → Appearance & Display → Alias Note Color* + 1-tap note presets), forward/block counters, and swipe gestures to pin or toggle.
- **Full Management:** Search, filter (Active, Disabled, Pinned, High Spam, Catch-all, Wildcard, Paused, Trash), snooze/pause timers, restore/forget, bulk actions, wildcard generator, reverse-alias sender, and CSV import/export.

### Relay Controls & Offline Privacy Tools
- **Account & Routing:** Manage verified recipients, custom domains, DNS configuration checks, routing rules, blocklists, access keys, TOTP 2FA, and Passkeys (with Step-Up Auth `80001`).
- **Offline Rust Security Analyzers:**
  - **OpenPGP Key Inspector** (RFC-4880 ASCII-armored key parsing & diagnostics)
  - **MTA Bounce & Delivery Analyzer** (RFC-3463 enhanced status codes)
  - **Routing Rule Simulator** (offline match & action preview)
  - **Trackers Report Decoder** (local `#fragment` deep-link decoding for `mailx.net/trackers-report`)
  - **RFC-6238 TOTP & QR Matrix Generator** and **NATO Phonetic Spelling** helper

### Native Android Integration
- **Switchable Launcher Icons & Animated Splash:** Pick between 5 native Adaptive Icons under *Settings → Appearance & Display → App Icon* (backed by `<activity-alias>` components and synced via encrypted backups) with a 3-phase Material 3 opening splash animation and on-demand replay preview.
- **Home-Screen Widgets & Quick Settings Tile:** Quick Alias widget (clean alias creation with no noisy auto-notes), Privacy Stats widget, Pinned Aliases widget, and a Quick Settings tile.
- **Share & Send Intents:** Handle `mailto:` links and selected email text (`PROCESS_TEXT`) to compose directly via reverse alias.
- **Alias Watch & Opt-In Search:** WorkManager periodic watch notifications for forwarded-email increases, plus strictly opt-in Android AppSearch & launcher shortcuts.

---

## Architecture

Rust owns the application skeleton, state machine, domain logic, cryptography, and HTTP client across seven acyclic Cargo crates; Kotlin/Compose is strictly the thin Android presentation and OS platform shell.

```mermaid
flowchart LR
    subgraph Android["Android / Kotlin Shell (Jetpack Compose)"]
        UI["Carbon Slate v3 UI<br/>(Screens, Sheets, Widgets)"]
        VM["MailxViewModel<br/>(StateFlow Observer)"]
        OS["OS Surfaces<br/>(Widgets, QS Tile, WorkManager, Intents)"]
        KS["SecurePrefsManager<br/>(Keystore StrongBox/TEE + Tink)"]
    end

    subgraph FFI["Single Typed Boundary"]
        UNI["UniFFI 0.32.2<br/>(libmailx_core.so via JNA)"]
    end

    subgraph Rust["Rust Workspace (7 Crates)"]
        CORE["mailx-core"]
        RT["mailx-runtime<br/>(AppStore, Workflows, Presenters)"]
        APP["mailx-application"]
        NET["mailx-network<br/>(rustls HTTPS, Host Policy)"]
        SEC["mailx-security<br/>(MAILXBKP v1, PGP, DNS, TOTP, MTA)"]
        DOM["mailx-domain + mailx-utils<br/>(Entities, Alias Engine, CSPRNG)"]
    end

    UI --> VM --> UNI
    OS --> UNI
    UNI <--> KS
    UNI --> CORE --> RT
    RT --> APP --> NET
    RT --> SEC --> DOM
    NET --> DOM
```

| Layer | Directory | Responsibility |
|---|---|---|
| **Domain & Utils** | `crates/mailx-domain`, `crates/mailx-utils` | Canonical entities, alias filter/sort/chip engine, alias-watch diffing, CSV engine, OS-CSPRNG generators, `SecretString`, QR encoder |
| **Security & Crypto** | `crates/mailx-security` | `MAILXBKP` v1 encrypted backups (PBKDF2-HMAC-SHA256 310k + AES-256-GCM via `ring`), OpenPGP inspector, DNS validator, MTA bounce parser, TOTP, rule simulator |
| **Network & Use Cases** | `crates/mailx-network`, `crates/mailx-application` | HTTPS-only `ureq` + `rustls` client, strict host & same-origin redirect policy, Access Key Lite pre-flight gating, single-flight 401 refresh |
| **Runtime Engine** | `crates/mailx-runtime` | Complete `AppStore` state & optimistic mutations with rollback, headless OS workflows (widgets, tile, watch, reverse-alias), typed presenters |
| **FFI Facade** | `rust-core` (`mailx-core`) | Typed UniFFI surface (`MailxAppEngine`, `AppSnapshotRecord`, `SecureStorePort`, `uniffi_*` helpers) |
| **Android Shell** | `android-app/app` | Jetpack Compose Carbon Slate v3 UI, thin `MailxViewModel`, Keystore/Tink DataStore adapter, Widgets, QS Tile, Credential Manager Passkeys |

Deep dives: [Architecture](docs/ARCHITECTURE.md) · [UniFFI Contract](docs/UNIFFI.md) · [Security Model](docs/SECURITY.md)

---

## Installation

### GitHub Releases (Recommended)
1. Download the signed APK matching your device ABI (usually `app-arm64-v8a-release.apk`, or `app-universal-release.apk`) and `SHA256SUMS.txt` from [Releases](https://github.com/nytharrea/Mail-Privacy/releases).
2. Verify integrity before installing:
   ```bash
   sha256sum -c SHA256SUMS.txt --ignore-missing
   ```

### F-Droid
A reproducible FOSS build recipe is maintained at [`docs/fdroid/net.mailx.android.yml`](docs/fdroid/net.mailx.android.yml) (`GPL-3.0-only`, zero GMS, `dependenciesInfo` disabled).

---

## Building from Source

Toolchain versions are pinned for reproducible builds (`Rust 1.100.0`, `JDK 27`, `Gradle 9.9.2`, `AGP 9.5.3`, `compileSdk 37` / `targetSdk 36`, `NDK 30.0.16248370`). See [docs/BUILD.md](docs/BUILD.md) for full setup and signing details.

### 1. Verify the Rust workspace
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
cargo test --locked --workspace --all-features
```

### 2. Cross-compile `libmailx_core.so` & generate UniFFI Kotlin bindings
```bash
# Android native library (add -t armeabi-v7a -t x86_64 -t x86 for multi-ABI builds)
cargo ndk -t arm64-v8a -o android-app/app/src/main/jniLibs \
  build --release --locked -p mailx-core --features "network,uniffi"

# Host library for Android JVM unit tests (loaded via jna.library.path)
cargo build --locked -p mailx-core --features "network,uniffi"

# Generate untracked Kotlin UniFFI bindings
uniffi-bindgen generate \
  --library android-app/app/src/main/jniLibs/arm64-v8a/libmailx_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

### 3. Run Android unit tests & assemble Debug APK
```bash
cd android-app
./gradlew testDebugUnitTest assembleDebug --no-daemon
```

---

## Documentation

| Document | Contents |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Seven-crate Rust-dominant design, acyclic dependency rules, Kotlin/Rust ownership boundaries |
| [`docs/UNIFFI.md`](docs/UNIFFI.md) | Typed UniFFI `0.32.2` API surface, `SecureStorePort` security contract, binding generation |
| [`docs/SECURITY.md`](docs/SECURITY.md) | Threat model, network/host policy, Keystore+Tink encrypted DataStore, `MAILXBKP` v1 crypto, release manifest & FOSS audit |
| [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md) | Carbon Slate v3 visual language, Envelope-Slash emblem, 5 launcher icon palettes, animated Material 3 splash, color/contrast tokens |
| [`docs/FEATURES.md`](docs/FEATURES.md) | Capability matrix (Web Session vs. Access Key Lite vs. Offline) and truthful product scope |
| [`docs/BUILD.md`](docs/BUILD.md) | Pinned Rust/Android toolchain, CI/Release workflows, 16 KB ELF alignment, signing & live smoke test setup |
| [`docs/UPSTREAM.md`](docs/UPSTREAM.md) | Tracking `ivpn/mailx` API compatibility without wholesale repository merges |
| [`docs/CREDITS.md`](docs/CREDITS.md) | Full licensing, upstream references, and acknowledgments for IVPN Mailx, addy.io, and SimpleLogin |
| [`docs/RELEASE_CHECKLIST.md`](docs/RELEASE_CHECKLIST.md) | Physical-device verification checklist prior to publishing releases |
| [`docs/adr/`](docs/adr/) | Architectural Decision Records (`ADR 0001` – `ADR 0008`) |

---

## Credits & Inspiration

Mailx for Android is built with gratitude to the open-source email-privacy community:

- **[IVPN Mailx (`ivpn/mailx`)](https://github.com/ivpn/mailx)** (`GPL-3.0`) — The open-source email-aliasing server, API, web client, and mailserver that this independent Android client connects to.
- **[addy.io for Android (`anonaddy/addy-android`)](https://github.com/anonaddy/addy-android)** (`MIT`) — Major UX and Android-platform inspiration, including alias-watching notifications, `mailto:` / selected-text reverse-alias sending, encrypted configuration backup/restore workflows, opt-in Android AppSearch & launcher shortcuts, compact alias lists, bottom-sheet editing, and home-screen widgets.
- **[SimpleLogin for Android (`simple-login/Simple-Login-Android`)](https://github.com/simple-login/Simple-Login-Android)** (`Apache-2.0`) — Major mobile email-aliasing UX inspiration, including streamlined quick-alias creation, reverse-alias & mailbox/recipient management flows, custom-domain & alias-note presentation, and transparent open-source Android client practices.

All Rust crates, Kotlin/Compose UI code, and Carbon Slate v3 iconography in this repository are original works written specifically for Mailx; no source code, icons, or proprietary artwork were copied from IVPN, addy.io, or SimpleLogin. Full details and third-party dependency licenses are maintained in [`docs/CREDITS.md`](docs/CREDITS.md), [`NOTICE`](NOTICE), and [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

---

## License

This project is free software licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)** — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
