# Credits, Inspiration & Licensing

## Project License

**Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)) is free and open-source software licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)**. See [`LICENSE`](../LICENSE) and [`NOTICE`](../NOTICE).

---

## Unofficial Client & Non-Affiliation Notice

This application is an independent community project created and maintained at <https://github.com/nytharrea/Mail-Privacy>. It is **not affiliated with, sponsored by, or endorsed by IVPN, addy.io, or SimpleLogin**. Do not represent builds from this repository as official products of those organizations or reuse their trademarks or logos without permission.

---

## Upstream & Open-Source Ecosystem Credits

We warmly credit the open-source projects whose APIs, mobile UX patterns, and privacy engineering made this client possible:

### 1. IVPN Mailx — Upstream Service & API Reference
- **Repository:** <https://github.com/ivpn/mailx>
- **License:** `GPL-3.0`
- **Role:** Provides the open-source Mailx email-aliasing server, HTTP API contract, web client, mailserver, and browser extension that this Android client integrates with. No IVPN server or web source files were copied into this repository.

### 2. addy.io for Android (`anonaddy/addy-android`) — Android UX & Workflow Inspiration
- **Repository:** <https://github.com/anonaddy/addy-android>
- **License:** `MIT`
- **Acknowledged inspiration:**
  - Compact alias list presentation, five-section navigation ergonomics, and bottom-sheet alias inspection/editing patterns
  - **Alias Watch** background polling and actionable notifications for forwarded-email increases
  - **`mailto:` and selected-text (`PROCESS_TEXT`)** reverse-alias sending flows
  - **Encrypted local configuration backup & restore** UX concepts
  - **Opt-in Android AppSearch & dynamic launcher shortcuts**
  - Home-screen widget concepts (Quick Alias, Privacy Stats, Pinned Aliases)
- **Implementation note:** All corresponding logic in Mailx for Android is written from scratch in Rust (`mailx-domain`, `mailx-security`, `mailx-runtime`) and Jetpack Compose (`android-app`). No source code, XML layouts, or icon assets were copied from `addy-android`.

### 3. SimpleLogin for Android (`simple-login/Simple-Login-Android`) — Mobile Aliasing UX Inspiration
- **Repository:** <https://github.com/simple-login/Simple-Login-Android>
- **License:** `Apache-2.0`
- **Acknowledged inspiration:**
  - Fast, low-friction alias creation and instant clipboard-copy ergonomics on mobile
  - Android Autofill service workflows for generating and filling aliases directly in browsers and apps
  - Clear mailbox/recipient assignment, custom-domain management, and scannable alias note workflows
  - Transparent, F-Droid-friendly open-source Android client practices
- **Implementation note:** All Rust crates, Kotlin/Compose UI components, autofill heuristics, and iconography in Mailx for Android are original clean-room implementations. No source code or visual assets were copied from `Simple-Login-Android`.

---

## Third-Party Libraries & Original Assets

All Rust dependencies (locked in `Cargo.lock`), Android/Kotlin dependencies (declared in `android-app/app/build.gradle.kts`), and original Carbon Slate v3 / `Mailx Line` artwork notices are listed in [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md).
