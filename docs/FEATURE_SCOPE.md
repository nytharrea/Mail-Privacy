# Mailx Android feature scope

## Keep and polish

These capabilities already exist in the Android source and Rust/JNI runtime; the redesign keeps their existing behavior:

- Alias lifecycle: create (including 1-tap Quick Create & Copy), search, filter (including High Spam & Catch-all), pin, pause, restore, delete, and bulk actions.
- Recipients and custom domains, including OpenPGP key inspection (RFC-4880) and DNS checks.
- Rules (with offline Rust rule simulator) and blocklist management.
- Reverse-alias sending and wildcard generation.
- Account, subscription banners, access keys (with strict Access Key Lite route gating), TOTP (RFC-6238), Passkeys, and Step-Up Authentication (`80001`).
- CSV import/export, offline trackers-report `#fragment` deep-link decoding, and MTA bounce diagnostics (RFC-3463).
- Native Android integration: `MailxAutofillService`, Quick Settings tile, Launcher shortcut, and Carbon Slate v3 home-screen widgets.

## Do not add as if supported

The official IVPN Mailx source is a relay/alias service with API, web client and mailserver components. This Android app is an independent API client, not a general-purpose mailbox. Do not add an inbox, message search, mailbox sync, push mail reading, or claims of end-to-end mailbox encryption unless the upstream service exposes and documents those capabilities.

Addy-only features such as username collections, labels, or subscription-specific workflows should not be copied into Mailx until an equivalent IVPN Mailx API contract exists.

## Product principle

Prefer a smaller, truthful interface over decorative controls that imply unsupported server behavior. Any new feature must have:
1. a documented upstream API contract or an explicitly local-only implementation;
2. a Rust domain/use-case implementation where it affects business logic;
3. tests for validation and failure states;
4. a clear UI state for loading, empty, offline and server-error conditions.
