# Changelog

All notable user-facing highlights for stable Nythe Android releases are curated here.
During GitHub Releases, `scripts/generate-release-notes.py` combines the matching version's
Highlights below with the full categorized Git commit changelog since the previous release tag.

## [0.7.0]
- **Security Hardening (Rust Core & Android):** Fixed UTF-8 deep-link percent-decoding panic, enforced strict OpenPGP CRC24 and public-key packet validation (rejecting secret keys), redacted sensitive `UserAccount` fields in `Debug` output, zeroized decrypted backup buffers, hardened backup server URL checks, and added `FLAG_SECURE`, `EXTRA_IS_SENSITIVE` clipboard flags, and biometric gating on Reverse-Alias Send.
- **Runtime, Concurrency & Cache Integrity:** Added non-blocking `RwLock` snapshot cache in `NytheAppEngine`, serialized concurrent session token rotations without holding the session mutex, preserved multi-page alias caches during widget refreshes, and cleared all persisted user defaults and widget state on logout.
- **Android Flows, Rules & Core Validators:** Wired Alias Watch end-to-end with network/notification guards, added immediate `rehydrateAfterRestore` after encrypted backup restore, live 1-second Rust RFC-6238 TOTP countdown, `SetupScreen` snackbar host, debug launcher icon namespace fix, RFC 3463 MTA catalog integration, inactive rule enforcement, normalized activity ring geometry, destructive delete confirmations, and CSV formula-injection protection.

## [0.6.0]
- **First Stable Release of Nythe (`dev.nythe.app`):** Full graduation from nightly builds with clean in-place upgrade over previous `0.6.0-nightly.*` installs (`versionCode 6000000`).
- **Icon-Synced AMOLED Theme Studio:** 5 switchable launcher icons paired with 5 WCAG 2.1 AA/AAA 60-30-10 color palettes (*Turkish Turquoise*, *Nythe Blue*, *Ice Turquoise*, *Iznik Night*, *Classic Carbon*), live preview sheet, and 6 alias note colors.
- **Streamlined Privacy Overview & Aliases:** Compact 3-metric KPI strip, tabular-nums monospace counters, high-contrast split-domain alias rows, inline copy confirmation, and smart scroll-collapsing `+ New Alias` button.
- **Inline Recipient Addition & OTP Verification:** Add and verify new forwarding email addresses with a 6-digit OTP directly from **Settings → Default Recipient** without leaving the sheet.
- **1-Tap Privacy Rule Templates & Modular Rust Core:** Curated offline privacy rule templates, Rust-powered UI schemas/validators/crypto, and expanded Mock HTTP & `MockTransport` security test coverage.
