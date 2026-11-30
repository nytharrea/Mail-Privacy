# Privacy & Security

Nythe is built to protect your inbox without collecting anything about you.

---

## What Data Leaves Your Device?

- **Only your chosen email-alias server:** The app connects **only** over HTTPS (`https://`) to the hosted or self-hosted email-alias server URL you configure.
- **No third-party servers:** Zero analytics, zero crash reporting, zero advertising SDKs, zero Google Play Services, and zero external font downloads.
- **Strict redirects:** Your credentials are never forwarded to another domain if a server redirects unexpectedly.

---

## How Your Data Is Protected on Your Phone

- **Hardware-Backed Encryption:** Tokens, API keys, and cached alias data are stored inside an AES-256-GCM encrypted store wrapped by Android Keystore (StrongBox / TEE when available on your device).
- **No Cloud Auto-Backup:** Android cloud backup is disabled (`allowBackup="false"`), so sensitive session keys are never silently uploaded to Google Drive.
- **Biometric App Lock & Screen Protection:** You can require your fingerprint, face unlock, or device PIN whenever reopening the app or opening the Reverse-Alias Send dialog. Screen capture and recents previews are blocked with `FLAG_SECURE` across Android 8+ (plus `setRecentsScreenshotEnabled(false)` on Android 13+), and copied secrets/aliases are marked sensitive on Android 13+.
- **Password-Protected Local Backups:** Export your settings into an encrypted local backup file (`NYTHEBKP`) protected with your own passphrase (minimum 10 characters). When restoring on a new phone, biometric lock and system search remain off until you explicitly re-enable them.
- **Offline Privacy Tools:** Decoding tracker-report links, inspecting OpenPGP keys, checking DNS templates, analyzing bounce logs, and testing routing rules all happen locally on your device.

---

## Permissions Explained

| Permission | Why It Is Requested | Optional? |
|---|---|---|
| **Internet** | Connect to your email-alias server to sync aliases, recipients, domains, and rules | Required |
| **Notifications** *(Android 13+)* | Alert you when a watched alias receives new forwarded emails | Optional (only if you enable Alias Watch) |
| **Biometrics** | Unlock the app with fingerprint/face when App Lock is turned on | Optional |

- **System Search & Shortcuts** (*Settings → Alias System Search & Shortcuts*) is **off by default** so alias addresses are never exposed to Android's system search unless you opt in. Turning it off wipes all indexed aliases immediately.

---

## Independence Notice

**Nythe** (`dev.nythe.app`) is an independent, `GPL-3.0-only` open-source community client. It is not affiliated with, sponsored by, or endorsed by any third-party email service provider.
