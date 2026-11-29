<div align="center">

<img src="assets/branding/mailx-mark.png" alt="Mailx for Android" width="116" height="116" />

# Mailx for Android

**Your inbox. Your privacy.**

Create and manage private email aliases on Android to keep your real email address safe from spam, leaks, and trackers — built for [IVPN Mailx](https://github.com/ivpn/mailx).

[![Release](https://github.com/nytharrea/Mail-Privacy/actions/workflows/android-release.yml/badge.svg)](https://github.com/nytharrea/Mail-Privacy/releases)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-2ea44f.svg)](LICENSE)
[![Android 8.0+](https://img.shields.io/badge/Android-8.0%2B-3ddc84.svg)](https://github.com/nytharrea/Mail-Privacy/releases)
[![No Trackers](https://img.shields.io/badge/100%25%20FOSS-No%20Trackers%20%7C%20No%20Ads-1f6feb.svg)](docs/PRIVACY.md)

</div>

> [!NOTE]
> **Unofficial Client Notice:** **Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)) is an independent, community-built Android app for the open-source [IVPN Mailx](https://github.com/ivpn/mailx) service (`mailx.net` or your own self-hosted server). It is **not affiliated with, sponsored by, or endorsed by IVPN**.

---

## Screenshots

<div align="center">
<table>
  <tr>
    <td align="center" width="25%">
      <img src="assets/screenshots/aliases.png" alt="Aliases screen" width="210" /><br />
      <sub><b>Aliases &amp; Color Notes</b></sub>
    </td>
    <td align="center" width="25%">
      <img src="assets/screenshots/overview.png" alt="Privacy Overview screen" width="210" /><br />
      <sub><b>Privacy Overview</b></sub>
    </td>
    <td align="center" width="25%">
      <img src="assets/screenshots/settings.png" alt="Appearance and App Icons" width="210" /><br />
      <sub><b>Themes &amp; 5 App Icons</b></sub>
    </td>
    <td align="center" width="25%">
      <img src="assets/screenshots/splash.png" alt="Launch screen" width="210" /><br />
      <sub><b>Material 3 Launch</b></sub>
    </td>
  </tr>
</table>
</div>

---

## What You Can Do

- **Start Right in Your Aliases:** Launches straight into your alias list with instant search, filter chips, color-coded notes, and a one-tap **+** button — plus quick **Add Note** prompts so you always remember where you used an address.
- **Privacy Shield & Relay Overview:** Check your live **Privacy Shield** security score (2FA, Passkeys, Tracker Blocking, OpenPGP, Header Stripping, Custom Domains), 7-day / 90-day relay traffic, alias fleet stats, and quick tools in one clean dashboard.
- **Stop Spam & Trackers:** Pause, disable, or delete noisy aliases anytime. Turn on tracker stripping, decode removed spy-pixel reports locally, and manage forwarding rules or blocklists.
- **Reply & Send Privately:** Send emails *from* your aliases via `mailto:` links or selected text without ever exposing your real inbox.
- **Widgets & Quick Settings Tile:** Create a fresh alias right from your home screen or Android quick-settings shade, check privacy stats at a glance, or copy pinned aliases with one tap.
- **Make It Yours:** Switch between **5 custom app icons** (*IVPN Blue & Red*, *Turkish Turquoise*, *Ice Turquoise*, *Iznik Night*, *Classic Carbon*), **Dark / AMOLED Black / Light / Dynamic Wallpaper** themes, and **6 alias note colors**.
- **Full Account Control:** Manage verified recipients, custom domains & DNS setup, OpenPGP forwarding keys, 2FA, Passkeys, CSV import/export, and password-protected settings backups.

---

## Download & Install

1. Go to [**Releases**](https://github.com/nytharrea/Mail-Privacy/releases) and download the latest APK:
   - Most modern Android phones: `app-arm64-v8a-release.apk`
   - Not sure which one to pick? Download `app-universal-release.apk`
2. Open the APK on your phone to install *(optional: verify the download with `SHA256SUMS.txt`)*.

> An F-Droid build recipe is also included at [`docs/fdroid/net.mailx.android.yml`](docs/fdroid/net.mailx.android.yml).

---

## Getting Started

1. **Sign in** using your [mailx.net](https://mailx.net) account (Email & Password, 2FA, Passkey, or API Access Key) — or enter your own **self-hosted IVPN Mailx** server URL.
2. **Create or copy aliases** right from the **Aliases** start screen — or tap **Quick Create & Copy** in **Overview** whenever a website asks for your email address.
3. **Customize** your app icon, theme, note colors, and home-screen widgets under **Settings**.

---

## Privacy & Security

- **Zero Trackers, Zero Ads:** No analytics, no crash reporters, and no Google Play Services.
- **Encrypted on Your Device:** Your login credentials and settings are encrypted with Android's hardware-backed Keystore and never included in Android cloud backups.
- **Biometric App Lock & Encrypted Backups:** Lock the app with fingerprint/face unlock, block recents screenshots, and export password-protected local backups whenever you switch phones.
- **Offline Privacy Tools:** Tracker report decoding, OpenPGP key inspection, bounce diagnostics, and rule testing run locally on your device.

Read the plain-language privacy guide in [**docs/PRIVACY.md**](docs/PRIVACY.md).

---

## Credits & Special Thanks

Mailx for Android would not exist without the open-source email-privacy community:

- **[IVPN Mailx (`ivpn/mailx`)](https://github.com/ivpn/mailx)** (`GPL-3.0`) — Full credit for creating and open-sourcing the **Mailx** email-aliasing server, API, and web platform that this Android client connects to.
- **Special Thanks to [addy.io for Android (`anonaddy/addy-android`)](https://github.com/anonaddy/addy-android)** (`MIT`) — Thank you for inspiring key mobile ergonomics including alias-watch notifications, `mailto:` reverse-alias sending, encrypted configuration backups, opt-in launcher search shortcuts, compact alias lists, and home-screen widgets.
- **Special Thanks to [SimpleLogin for Android (`simple-login/Simple-Login-Android`)](https://github.com/simple-login/Simple-Login-Android)** (`Apache-2.0`) — Thank you for inspiring fast one-tap alias creation, clean alias notes, reverse-alias & recipient flows, and open-source mobile privacy design.

All source code, UI screens, and icon artwork in this repository are original implementations written specifically for Mailx for Android. See [`NOTICE`](NOTICE) and [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) for license details.

---

## Building from Source

Interested in inspecting the code or compiling your own APK? See [**docs/BUILDING.md**](docs/BUILDING.md).

---

## License

Licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)** — see [`LICENSE`](LICENSE).
