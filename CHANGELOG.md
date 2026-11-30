# Changelog

All notable user-facing highlights for stable Nythe Android releases are curated here.
During GitHub Releases, `scripts/generate-release-notes.py` combines the matching version's
Highlights below with the full categorized Git commit changelog since the previous release tag.

## [0.6.0]
- **First Stable Release of Nythe (`dev.nythe.app`):** Full graduation from nightly builds with clean in-place upgrade over previous `0.6.0-nightly.*` installs (`versionCode 6000000`).
- **Icon-Synced AMOLED Theme Studio:** 5 switchable launcher icons paired with 5 WCAG 2.1 AA/AAA 60-30-10 color palettes (*Turkish Turquoise*, *Nythe Blue*, *Ice Turquoise*, *Iznik Night*, *Classic Carbon*), live preview sheet, and 6 alias note colors.
- **Streamlined Privacy Overview & Aliases:** Compact 3-metric KPI strip, tabular-nums monospace counters, high-contrast split-domain alias rows, inline copy confirmation, and smart scroll-collapsing `+ New Alias` button.
- **Inline Recipient Addition & OTP Verification:** Add and verify new forwarding email addresses with a 6-digit OTP directly from **Settings → Default Recipient** without leaving the sheet.
- **1-Tap Privacy Rule Templates & Modular Rust Core:** Curated offline privacy rule templates, Rust-powered UI schemas/validators/crypto, and expanded Mock HTTP & `MockTransport` security test coverage.
