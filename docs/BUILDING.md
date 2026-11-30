# Building from Source

Nythe combines a **Rust core** (networking, encryption, state store, and offline security tools) with a **Jetpack Compose** Android UI connected over UniFFI.

---

## Prerequisites

- **Rust** `1.100.0` (pinned in `rust-toolchain.toml`) with Android targets (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, `i686-linux-android`)
- **`cargo-ndk`** and **`uniffi-bindgen`** (`0.32.2`)
- **JDK 27**, **Android SDK** (`compileSdk 37` / `targetSdk 36`), and **NDK `30.0.16248370`**

---

## 1. Run Rust Checks & Tests

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
cargo test --locked --workspace --all-features
```

---

## 2. Build Native Libraries & UniFFI Bindings

```bash
# Android shared library (add -t armeabi-v7a -t x86_64 -t x86 for multi-ABI builds)
cargo ndk -t arm64-v8a -o android-app/app/src/main/jniLibs \
  build --release --locked -p nythe-core --features "network,uniffi"

# Host library for running Android JVM unit tests live against Rust
cargo build --locked -p nythe-core --features "network,uniffi"

# Generate Kotlin UniFFI bindings (untracked by Git)
uniffi-bindgen generate \
  --library android-app/app/src/main/jniLibs/arm64-v8a/libnythe_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

> Keep Cargo release `strip` disabled so `uniffi-bindgen` can read component metadata from `libnythe_core.so`.

---

## 3. Test & Build the Android APK

```bash
cd android-app
./gradlew testDebugUnitTest assembleDebug --no-daemon
```

The Debug APK is written to `android-app/app/build/outputs/apk/debug/`.

---

## Signing a Release Build

Create `android-app/keystore.properties` (ignored by Git):

```properties
storeFile=/absolute/path/to/release.jks
storePassword=YOUR_STORE_PASSWORD
keyAlias=nythe
keyPassword=YOUR_KEY_PASSWORD
```

Then run:

```bash
cd android-app
./gradlew assembleRelease --no-daemon
```

---

## Versioning & Releases

Nythe uses Semantic Versioning (`MAJOR.MINOR.PATCH`) paired with a monotonic Android `versionCode` formula:

```text
versionCode = MAJOR * 100_000_000 + MINOR * 1_000_000 + PATCH * 10_000
```

| Channel | Trigger | `versionName` | `versionCode` |
|---|---|---|---|
| **Stable** (`Latest`) | Git tag `vX.Y.Z` or **Run workflow** in GitHub Actions | `X.Y.Z` (e.g. `0.6.0`) | Exact `baseVersionCode` (`6000000`) |
| **Pre-Release** *(optional)* | Git tag `vX.Y.Z-rc.N` / `-beta.N` | `X.Y.Z-rc.N` | Exact `baseVersionCode` |

- **Cutting a stable release (`vX.Y.Z`):**
  1. **1-click via GitHub Actions (Recommended):** Open **Actions → Nythe Android Release → Run workflow** and pick `bump`:
     - `current` — release the current version in `build.gradle.kts` (`v0.6.0`)
     - `patch` — automatically bump `0.6.0` → `0.6.1` (`6010000`)
     - `minor` — automatically bump `0.6.0` → `0.7.0` (`7000000`)
     - `major` — automatically bump `0.6.0` → `1.0.0` (`100000000`)
     - `auto` — infer `patch` / `minor` / `major` from Conventional Commits since the last `v*` tag
     After Rust & signed APK verification succeeds, CI commits the synced version files (`build.gradle.kts`, `Cargo.toml`, `Cargo.lock`, `docs/fdroid/dev.nythe.app.yml`), tags `vX.Y.Z`, generates categorized release notes, and publishes as **Latest**.
  2. **Or locally via CLI:**
     ```bash
     python3 scripts/bump-version.py patch   # or: minor | major | auto | 1.0.0 (--dry-run to preview)
     git commit -am "chore(release): release v0.6.1"
     git tag -a v0.6.1 -m "Nythe Android v0.6.1"
     git push origin main --follow-tags
     ```
  3. *(Optional)* Add a short `## [X.Y.Z]` Highlights section to `CHANGELOG.md`; `scripts/generate-release-notes.py` automatically merges it with every categorized commit since the previous `v*` tag, APK sizes, and `SHA256SUMS.txt` + signing cert verification.

For automated CI, tagged GitHub Releases, and reproducible F-Droid packaging, see `.github/workflows/` and [`docs/fdroid/dev.nythe.app.yml`](fdroid/dev.nythe.app.yml).
