# Design System & Visual Identity — Carbon Slate v3

Mailx for Android uses the **Carbon Slate v3** visual language: high-contrast matte carbon surfaces (`90%` neutral canvas), restrained typographic hierarchy, semantic telemetry signals (`8% / 2%` color budget), and zero decorative clutter.

---

## Brand Identity & Launcher Icon

- **Product Name:** Mailx *(independent, unofficial client for IVPN Mailx)*
- **Slogan:** **Your inbox. Your privacy.**
- **Emblem:** Sculpted Carbon Vault Shield enclosing an architectural inner hairline bevel, a desaturated **Emerald Privacy Seal** diamond (`#63CFA2`), and a solid Carbon Ivory (`#ECEEF2`) relay envelope with negative-space flap chevron.
- **Launch & Lock Consistency:** The Android adaptive icon (`ic_mailx_web_mark.xml`, `ic_launcher_background.xml`), monochrome themed icon (`ic_mailx_web_monochrome.xml`), Android 12+ splash screen (`ic_mailx_splash_mark.xml`, `values-v31/themes.xml`), and Compose [`MailxBrandEmblem`](../android-app/app/src/main/java/net/mailx/android/ui/components/MailxBrandEmblem.kt) share the exact same `108×108` coordinate geometry so startup, biometric Vault Lock, and Setup screens stay pixel-aligned.
- **Master Artwork:** `assets/branding/mailx-mark.svg` and `assets/branding/mailx-mark.png`.

---

## Surfaces & Accent Palettes

Defined in [`Color.kt`](../android-app/app/src/main/java/net/mailx/android/ui/theme/Color.kt) and verified for WCAG AA/AAA contrast by `ThemeContrastUnitTest`:

### Surface Modes
- **Carbon Slate Dark (Default):** `#0D0E11` canvas, `#14161B`–`#2B303B` matte elevation tiers, `#ECEEF2` primary text.
- **Pure Black AMOLED:** `#000000` true OLED canvas with `#0C0D10`–`#242832` cards.
- **Carbon Slate Light:** `#F6F7F9` cool paper canvas, `#FFFFFF` / `#EFF1F5` cards, `#13161C` ink.

### User-Selectable Accent Palettes
| Palette | Key | Dark Primary | Light Primary |
|---|---|---|---|
| **Monochrome Ivory** *(default)* | `monochrome` | `#E6E9F0` | `#181B22` |
| **Swiss Cobalt** | `cobalt` | `#82A4FF` | `#2B50D8` |
| **Warm Copper** | `copper` | `#EB9E71` | `#A64818` |
| **Dynamic Wallpaper** *(Android 12+)* | toggle | System Material You accent | System Material You accent |

---

## Alias Row Signifiers

Alias rows (`AliasCard.kt`) are engineered for rapid visual scanning without redundant prose:

### 1. Active / Disabled / Trash Status Indicators
- **Active alias:** Vivid green dot (`#2ED573` dark / `#15803D` light) — no `"Active"` text label.
- **Disabled alias:** Vivid red dot (`#EF5350` dark / `#C62828` light) — no `"Disabled"` text label.
- **Deleted (Trash) alias:** Muted gray trash icon (`MailxIcons.Trash`) with dimmed, struck-through address and muted note pill — never displays pre-deletion green/red active dots.
- **Special state tags** appear inline only when actionable: `DNS issue`, `High spam`, `Paused Xd`, `Wildcard`, `Catch-all`.
- When an alias has no pin, description, special tag, or forward/block count, the secondary line collapses so the monospace address centers vertically inside the `62 dp` row.

### 2. Color-Coded Alias Descriptions (User-Selectable)
When an alias has a description/note, it renders as a compact tinted pill (`15%` background surface + high-contrast text). Users can pick their preferred note color under **Settings → Appearance & Display → Alias Note Color** (persisted in Rust `ThemePreferences` and included in `MAILXBKP` v1 encrypted backups):

| Color | Key | Dark Hex | Light Hex |
|---|---|---|---|
| **Sky** *(default)* | `sky` | `#7DC3F5` | `#0D5CA8` |
| **Amber** | `amber` | `#F0C66B` | `#8A5A00` |
| **Violet** | `violet` | `#BCA6FA` | `#5B40B0` |
| **Emerald** | `emerald` | `#63CFA2` | `#126E4B` |
| **Rose** | `rose` | `#F490A4` | `#B61F3B` |
| **Copper** | `copper` | `#EB9E71` | `#A64818` |

---

## Typography, Iconography & Motion

- **Typography:** Android system sans-serif for UI prose and system monospace (`tnum` tabular numerals, `>= 12 sp`) for alias addresses and counters — zero bundled font files.
- **Iconography:** Custom **`Mailx Line`** vector icon set (`ic_mx_*.xml` and `MailxIcons.kt`) — zero `material-icons-extended` bloat.
- **Navigation & Sheets:** Five stable top-level destinations (**Overview**, **Aliases**, **Recipients**, **Rules**, **Settings**) owned by Rust's `app_shell` state machine. Creation, inspection, filtering, wildcard generation, and reverse-alias sending use bottom sheets.
- **Accessibility & Motion:** `48 dp` minimum touch targets on interactive row controls and color swatches; optional Expressive Spring Motion and a strict **Reduced Motion** switch that snaps transitions to zero-duration without losing state clarity.

---

## UX Inspiration

Compact alias rows, bottom-sheet editors, quick creation flows, and Android utility ergonomics were inspired by the open-source mobile email-privacy community — notably [addy.io for Android](https://github.com/anonaddy/addy-android) and [SimpleLogin for Android](https://github.com/simple-login/Simple-Login-Android). All Carbon Slate v3 tokens, layouts, and `Mailx Line` icons are original works; see [CREDITS.md](CREDITS.md).
