# Third-Party Licenses & Notices

**Mailx for Android** ([`nytharrea/Mail-Privacy`](https://github.com/nytharrea/Mail-Privacy)) is licensed under **GPL-3.0-only** ([`LICENSE`](LICENSE)). It bundles no proprietary binaries, no Google Play Services (`com.google.android.gms`), no analytics or telemetry SDKs, and no bundled font files (UI typography uses Android system sans-serif and monospace fonts).

Because `android-app/app/build.gradle.kts` excludes duplicate `/META-INF/{AL2.0,LGPL2.1}` files during APK packaging, third-party open-source attributions are documented here and in [`NOTICE`](NOTICE).

## Android & Kotlin Dependencies (`android-app/app/build.gradle.kts`)

| Dependency | License |
|---|---|
| AndroidX / Jetpack Compose / Material 3 / DataStore / Biometric / WorkManager / AppSearch / Credentials (`androidx.*`) | Apache-2.0 |
| Kotlin Standard Library & Coroutines (`org.jetbrains.kotlinx`) | Apache-2.0 |
| Google Tink (`com.google.crypto.tink:tink-android`) | Apache-2.0 |
| Java Native Access (`net.java.dev.jna:jna`) | Apache-2.0 / LGPL-2.1 (used under Apache-2.0) |

## Rust Workspace Dependencies (locked in `Cargo.lock`)

| Dependency | License |
|---|---|
| `uniffi` (`0.32.2`) | MPL-2.0 |
| `ring` (`0.17`) | Apache-2.0 / ISC / OpenSSL-style (per `ring` `LICENSE`) |
| `serde` & `serde_json` | MIT OR Apache-2.0 |
| `ureq` & `rustls` / `webpki-roots` | MIT OR Apache-2.0 / ISC |
| RustCrypto (`hmac`, `sha1`, `zeroize`) | MIT OR Apache-2.0 |
| `getrandom` | MIT OR Apache-2.0 |
| `qrcode-rs` | MIT OR Apache-2.0 |

## Original Brand & Icon Assets

- Adaptive launcher icons (`ic_launcher_fg_*.xml`, `ic_launcher_bg_*.xml`, `ic_launcher_monochrome.xml`), splash mark (`ic_mailx_splash_mark.xml`), Compose vector emblem (`MailxBrandEmblem.kt`), notification glyph (`ic_stat_mailx.xml`), widget glyph (`ic_widget_shield.xml`), brand master (`assets/branding/mailx-mark.svg`, `assets/branding/mailx-mark.png`), and all `Mailx Line` UI icons (`ic_mx_*.xml` and `MailxIcons.kt`) are original works distributed under **GPL-3.0-only**.

## Ecosystem Credits & Inspiration

See [`README.md`](README.md#credits--special-thanks) for upstream API references and UX/workflow acknowledgments for [IVPN Mailx](https://github.com/ivpn/mailx) (`GPL-3.0`), [addy.io for Android](https://github.com/anonaddy/addy-android) (`MIT`), and [SimpleLogin for Android](https://github.com/simple-login/Simple-Login-Android) (`Apache-2.0`).
