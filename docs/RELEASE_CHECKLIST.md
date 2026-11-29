# Release Verification Checklist

Automated CI verifies formatting, Clippy (`-D warnings` across both feature sets), Rust workspace tests (`--all-features` and `--no-default-features`), Android JVM unit tests running live against `libmailx_core.so`, Debug/AndroidTest APKs, Signed 4-ABI + Universal Release APKs, and 16 KB ELF + `zipalign` checks.

Complete these physical-device checks before publishing public release binaries:

---

## 1. Installation, Cold Start & Visual Identity
- [ ] Download the signed `app-arm64-v8a-release.apk` (or `app-universal-release.apk`) and verify its digest against `SHA256SUMS.txt`.
- [ ] Cold-start the app: verify the Material 3 opening splash shows the clean envelope first and then sweeps the diagonal slash into the active brand icon before transitioning cleanly, and verify `libmailx_core.so` loads via UniFFI/JNA with zero crashes.
- [ ] Under **Settings → Appearance & Display → App Icon**, confirm **IVPN Blue & Red** is selected by default, switch across all 5 launcher icons (`IVPN Blue & Red`, `Turkish Turquoise`, `Ice Turquoise`, `Iznik Night`, `Classic Carbon`), verify the home-screen launcher icon and **Preview** splash replay update cleanly, and confirm Android 13+ monochrome themed icon rendering.
- [ ] Verify Dark, AMOLED Pure Black, Light, and Accent Palette switching (`Monochrome`, `Swiss Cobalt`, `Warm Copper`) persists across restart.
- [ ] Under **Settings → Appearance & Display → Alias Note Color**, verify all 6 note colors update alias descriptions live and survive app restart.
- [ ] Verify alias rows show green/red status dots (no `"Active"`/`"Disabled"` text), colored badges for aliases with notes, and muted trash icon + strikethrough styling for deleted aliases in **Trash**.
- [ ] Verify **Send from Alias** (`ReverseAliasSendBottomSheet`) lists only active, non-deleted standard aliases.

## 2. Authentication & Live API Flows
- [ ] **Access Key Lite:** Sign in via API access key — verify aliases list, create, toggle, pin, edit description, and delete work while web-session-only controls stay cleanly gated.
- [ ] **Full Web Session:** Sign in with Email + Password (+ TOTP if enabled) or Passkey — verify Recipients, Custom Domains, DNS checks, Rules, Blocklist, Account/2FA/Passkeys, CSV, and Diagnostics load and mutate cleanly.
- [ ] Trigger biometric App Lock and verify Android 13+ recents screenshot blocking.

## 3. Secure Storage, Backups & Process Death
- [ ] Force-stop and reopen the app: verify the active session restores from hardware-backed Keystore (StrongBox/TEE) + Tink encrypted DataStore.
- [ ] Export and re-import an encrypted `MAILXBKP` v1 settings backup (confirming theme, selected app icon, and alias note color restore while biometric lock and AppSearch opt-in remain device-local).
- [ ] Sign out, force-stop, and reopen: verify credentials remain wiped.
- [ ] Optional connected-device instrumentation test: `./gradlew connectedDebugAndroidTest` (verifies `SecureStorageDeviceSecurityTest` hardware key level and `EncryptedBackupCodecTest`).

## 4. Native Android Integrations
- [ ] Add **Quick Alias**, **Privacy Stats**, and **Pinned Aliases** widgets; verify Quick Alias creates an alias cleanly with **no synthetic `"Widget (...)"` description** and copies it to clipboard.
- [ ] Add the **Quick Alias** Quick Settings tile and verify alias creation + copy with no auto-note.
- [ ] Share a `mailto:` link or highlighted email address into **Send with Mailx** (`ReverseAliasSendActivity`).

## 5. Attribution & Licensing Disclosure
- [ ] Confirm release notes state that **Mailx for Android** (`nytharrea/Mail-Privacy`) is an unofficial `GPL-3.0-only` client not affiliated with IVPN, addy.io, or SimpleLogin.
