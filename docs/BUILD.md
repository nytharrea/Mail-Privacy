# Build Environment & CI Workflows

All toolchains and dependencies are pinned so local builds and GitHub Actions produce identical results ([ADR 0004](adr/0004-reproducible-toolchain-and-ci.md)).

---

## Pinned Toolchain

| Component | Version | Source of Truth |
|---|---|---|
| Rust compiler (`rustfmt`, `clippy`) | `1.100.0` | `rust-toolchain.toml` |
| UniFFI | `0.32.2` | `Cargo.toml` / `Cargo.lock` |
| JDK (Gradle runtime) | Eclipse Temurin `27` | `.github/workflows/ci.yml`, `android-release.yml` |
| Android Java bytecode target | Java `21` | `android-app/app/build.gradle.kts` |
| Gradle Wrapper | `9.9.2` | `android-app/gradle/wrapper/gradle-wrapper.properties` |
| Android Gradle Plugin (AGP) | `9.5.3` | `android-app/build.gradle.kts` |
| Kotlin Compose Compiler Plugin | `2.4.21` | `android-app/build.gradle.kts` |
| Compose BOM | `2026.09.00` (Material 3 `1.5.0`) | `android-app/app/build.gradle.kts` |
| Android SDK | `compileSdk 37`, `targetSdk 36`, `minSdk 26` | `android-app/app/build.gradle.kts` |
| Android Build Tools / NDK | `37.0.0` / `30.0.16248370` | `android-app/app/build.gradle.kts` |

> **Why `compileSdk 37` with `targetSdk 36`?** AndroidX Core (`1.19.1`) and Activity (`1.13.0`) compile against API 37 while keeping runtime behavioral compatibility anchored to stable Android 16 (`targetSdk 36`).
>
> **Why JDK 27 runtime with Java 21 bytecode?** Gradle 9.9.x runs cleanly on JDK 27 while Android's `sourceCompatibility`/`targetCompatibility` stays on Java 21 until D8/R8 and desugaring are fully validated on newer bytecode levels.

---

## Local Build & Verification

### 1. Rust Workspace Checks
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked --workspace --no-default-features
```

### 2. Native Android Library + Host JVM Test Library + UniFFI Bindings
```bash
# Cross-compile Android native library (add -t armeabi-v7a -t x86_64 -t x86 as needed)
cargo ndk -t arm64-v8a -o android-app/app/src/main/jniLibs \
  build --release --locked -p mailx-core --features "network,uniffi"

# Build host shared library for Gradle JVM unit tests (target/debug/libmailx_core.so)
cargo build --locked -p mailx-core --features "network,uniffi"

# Generate Kotlin UniFFI bindings (untracked by Git)
uniffi-bindgen generate \
  --library android-app/app/src/main/jniLibs/arm64-v8a/libmailx_core.so \
  --language kotlin --no-format --out-dir android-app/app/src/main/java
```

### 3. Android Unit Tests & APK Build
```bash
cd android-app
./gradlew testDebugUnitTest assembleDebug assembleDebugAndroidTest --no-daemon
```

### 4. 16 KB ELF Alignment Check
`scripts/check-elf-alignment.sh` validates that every `.so` (including Rust's `libmailx_core.so` and JNA's `libjnidispatch.so`) has 16 KB-aligned `LOAD` segments:

```bash
./scripts/check-elf-alignment.sh android-app/app/src/main/jniLibs
./scripts/check-elf-alignment.sh android-app/app/build/outputs/apk/debug/
```

---

## `Cargo.lock` Maintenance

`Cargo.lock` is committed and verified with `--locked`. If manifest dependencies change, update the lockfile locally (`cargo update --workspace` or `cargo check`) or trigger the manual **Update Cargo.lock** workflow in GitHub Actions.

---

## GitHub Actions Workflows

| Workflow | Trigger | What It Does |
|---|---|---|
| `ci.yml` | push, PR, manual | Runs `rust-checks`, cross-compiles `arm64-v8a` + `x86_64` Rust libs, builds host `libmailx_core.so`, generates UniFFI bindings, verifies 16 KB ELF alignment, runs 18 JVM unit tests + `assembleDebug` + `assembleDebugAndroidTest`; optional emulator smoke test (`run_emulator`) |
| `android-release.yml` | push to `main`/`master`, tags, manual | Gated on `rust-checks`; builds all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) + universal signed APK (v2+v3), verifies 16 KB ELF & `zipalign`, publishes APKs + `SHA256SUMS.txt` |
| `rust-checks.yml` | reusable (called by CI & Release) | `cargo fmt --check`, Clippy `-D warnings` (both feature sets), full Rust test suite |
| `update-cargo-lock.yml` | manual | Refreshes and commits `Cargo.lock` |
| `audit.yml` | weekly, manual, dependency changes | Advisory `cargo audit` |
| `live-smoke.yml` | manual | Runs ignored live-API integration tests against a dedicated test account |

Reusable actions live in `.github/actions/`:
- `setup-rust` — installs the exact toolchain pinned in `rust-toolchain.toml` plus requested Android targets.
- `generate-uniffi-bindings` — resolves the locked `uniffi` version from `cargo metadata --all-features`, caches `uniffi-bindgen`, and generates `mailx_core.kt`.

---

## Secrets Configuration

### Release Signing (`android-release.yml`)
Configure these repository secrets (the workflow fails intentionally if absent — no fallback signing key is ever used):
- `KEYSTORE_BASE64`
- `KEYSTORE_PASSWORD`
- `KEY_ALIAS`
- `KEY_PASSWORD` *(optional; defaults to `KEYSTORE_PASSWORD`)*

### Live Smoke Tests (`live-smoke.yml`)
- Secret: `MAILX_LIVE_ACCESS_KEY` (dedicated test account access key).
- Optional variable: `MAILX_LIVE_BASE_URL` for a non-default server.
- Leave `allow_mutation` off for read-only verification; enable only on a disposable test account.
