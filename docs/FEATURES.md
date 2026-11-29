# Features & Capability Scope

Mailx for Android is designed around a **truthful interface**: every visible control maps either to a documented [IVPN Mailx](https://github.com/ivpn/mailx) server API endpoint or to a clearly local, offline Rust capability.

---

## Capability Matrix

| Capability | Web Session (Email / Passkey) | Access Key Lite | Offline / Local Rust |
|---|:---:|:---:|:---:|
| Alias CRUD, search, filter, sort, pin, toggle, delete | Full | Full | Cached read |
| One-tap Quick Create & Copy (random / words / UUID) | Full | Full | Local CSPRNG preview |
| Color-coded alias notes (6 presets) & green/red status dots | Full | Full | Full |
| Snooze / pause alias, restore from Trash, bulk actions | Full | Gated where API-restricted | — |
| Wildcard address generator & Reverse-Alias builder | Full | Full | Local generation |
| 7-day & 90-day Relay Analytics charts | 7D + 90D | Cached totals | Cached totals |
| Verified Recipients, Custom Domains & DNS record checks | Full | Locked (pre-flight gated) | DNS record builder |
| Routing Rules & Blocklist management | Full | Locked (pre-flight gated) | Offline Rule Simulator |
| Account, Subscription banners, 2FA (TOTP), Passkeys, Access Keys, CSV | Full | Locked (pre-flight gated) | TOTP preview / CSV parser |
| Delivery & MTA Bounce Logs | Full | Locked (pre-flight gated) | RFC-3463 Bounce Analyzer |
| OpenPGP Key Inspector (RFC-4880) | — | — | Full offline |
| Trackers Report `#fragment` Decoder | — | — | Full offline |
| `MAILXBKP` v1 Encrypted Settings Backup / Restore | Full | Full | Full offline |
| Widgets, Quick Settings Tile, Alias Watch, `mailto:` Reverse-Alias | Full | Alias actions | Offline cached read |

---

## Native Android Integrations

- **Switchable Launcher Icons & Animated Splash:** Five Adaptive Icons (*IVPN Blue & Red* default, *Turkish Turquoise*, *Ice Turquoise*, *Iznik Night*, *Classic Carbon*) switchable under *Settings → Appearance & Display → App Icon* via `<activity-alias>`, plus Android 13+ monochrome theming and a 3-phase Material 3 opening splash animation with Reduced Motion support.
- **Home-Screen Widgets (Carbon Slate v3):**
  - *Quick Alias Widget* — one-tap create & copy (no noisy `"Widget (...)"` synthetic note) + copy last alias.
  - *Privacy Stats Widget* — live forwarded / blocked / active telemetry summary.
  - *Pinned Aliases Widget* — scrollable list of pinned aliases for instant tap-to-copy.
- **Quick Settings Tile (`QuickAliasTileService`):** One-tap alias creation and clipboard copy from the Android notification shade with no auto-generated note clutter.
- **`mailto:` & Text Selection (`ReverseAliasSendActivity`):** Tap any `mailto:` link or highlight an email address (`PROCESS_TEXT`) to compose through a Mailx reverse alias.
- **Alias Watch (`AliasWatchWorker`):** Periodic WorkManager check (up to 25 watched aliases) with actionable notifications when forwarded-message counts rise.
- **Opt-In System Search & Shortcuts:** Strictly off by default; when enabled, indexes active aliases into Android AppSearch and dynamic launcher shortcuts, and wipes them completely when toggled off.

---

## Intentionally Out of Scope

- **Not a general-purpose email client:** IVPN Mailx is an email-aliasing relay, not a hosted IMAP/JMAP mailbox. This app will not fabricate an inbox, message reader, push email sync, or claims of end-to-end mailbox storage unless upstream IVPN Mailx exposes and documents those APIs.
- **No non-existent upstream features:** Service-specific features from other alias providers (such as username collections or provider-exclusive billing flows) are never added unless an equivalent IVPN Mailx API contract exists.
- **Deferred post-v1 items:** Host-scoped certificate pinning ([ADR 0006](adr/0006-certificate-pinning-and-rotation-policy.md)), cooperative async UniFFI request cancellation, full multi-language localization, Glance widget migration, and Baseline Profiles.
