# Building from Source

Mailx for Android combines a **Rust core** (networking, encryption, state store, and offline security tools) with a **Jetpack Compose** Android UI connected over UniFFI.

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
  build --release --locked -p mailx-core --features "network,uniffi"

# Host library for running Android JVM unit tests live against Rust
cargo build --locked -p mailx-core --features "network,uniffi"

# Generate Kotlin UniFFI bindings (untracked by Git)
uniffi-bindgen generate \
  --library android-app/app/src/main/jniLibs/arm64-v8a/libmailx_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

> Keep Cargo release `strip` disabled so `uniffi-bindgen` can read component metadata from `libmailx_core.so`.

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
keyAlias=mailx
keyPassword=YOUR_KEY_PASSWORD
```

Then run:

```bash
cd android-app
./gradlew assembleRelease --no-daemon
```

For automated CI, tagged GitHub Releases, and reproducible F-Droid packaging, see `.github/workflows/` and [`docs/fdroid/net.mailx.android.yml`](fdroid/net.mailx.android.yml).
