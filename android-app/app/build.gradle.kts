import java.util.Properties
import java.io.FileInputStream

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties()
if (keystorePropertiesFile.exists()) {
    FileInputStream(keystorePropertiesFile).use { keystoreProperties.load(it) }
}

android {
    namespace = "net.mailx.android"
    compileSdk = 37
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "net.mailx.android"
        minSdk = 26
        targetSdk = 36
        // SemVer versionCode scheme: MAJOR * 100_000_000 + MINOR * 1_000_000 + PATCH * 10_000
        // Nightly CI builds pass -PmailxVersionCode=<base - 10_000 + offset> (strictly below stable)
        // and -PmailxVersionName=<base>-nightly.<run>+<sha>
        val baseVersionCode = 6000000
        val baseVersionName = "0.6.0"
        val ciVersionCode = (project.findProperty("mailxVersionCode") as? String)?.toIntOrNull()
        val ciVersionName = (project.findProperty("mailxVersionName") as? String)?.takeIf { it.isNotBlank() }
        versionCode = ciVersionCode ?: baseVersionCode
        versionName = ciVersionName ?: baseVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "armeabi-v7a", "x86_64", "x86")
            isUniversalApk = true
        }
    }

    signingConfigs {
        create("release") {
            val storeFilePath = keystoreProperties.getProperty("storeFile")
            if (keystorePropertiesFile.exists() && !storeFilePath.isNullOrBlank()) {
                val storePass = keystoreProperties.getProperty("storePassword").orEmpty()
                val keyPass = keystoreProperties.getProperty("keyPassword")?.takeIf { it.isNotBlank() } ?: storePass
                storeFile = file(storeFilePath)
                storePassword = storePass
                keyAlias = keystoreProperties.getProperty("keyAlias").orEmpty()
                keyPassword = keyPass
                enableV1Signing = false
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            if (keystorePropertiesFile.exists()) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
        debug {
            applicationIdSuffix = ".debug"
            isDebuggable = true
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    testOptions {
        unitTests.all { test ->
            test.systemProperty(
                "jna.library.path",
                rootProject.file("../target/debug").absolutePath
            )
        }
    }
}

configurations.configureEach {
    resolutionStrategy.force(
        "androidx.compose.material3:material3:1.5.0",
        "androidx.compose.material3:material3-window-size-class:1.5.0",
        "androidx.compose.material3:material3-adaptive-navigation-suite:1.5.0"
    )
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2026.09.00")
    implementation(composeBom)

    implementation("androidx.core:core-ktx:1.19.1")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.11.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.11.0")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.11.0")
    implementation("androidx.activity:activity-compose:1.13.0")

    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    debugImplementation("androidx.compose.ui:ui-tooling")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.animation:animation")

    // Jetpack Compose Material 3 Expressive stable release.
    implementation("androidx.compose.material3:material3:1.5.0")
    implementation("androidx.compose.material3:material3-window-size-class:1.5.0")
    implementation("androidx.compose.material3:material3-adaptive-navigation-suite:1.5.0")
    implementation("androidx.compose.material3.adaptive:adaptive")
    implementation("androidx.graphics:graphics-shapes:1.1.0")


    implementation("androidx.credentials:credentials:1.6.0")

    // Encrypted DataStore: JSON payload protected by Tink AES-256-GCM.
    implementation("androidx.datastore:datastore-core:1.3.0")
    implementation("com.google.crypto.tink:tink-android:1.24.0")
    implementation("androidx.biometric:biometric:1.1.0")
    implementation("androidx.work:work-runtime-ktx:2.12.0")
    implementation("androidx.appsearch:appsearch:1.1.0")
    implementation("androidx.appsearch:appsearch-platform-storage:1.1.0")
    implementation("androidx.concurrent:concurrent-futures-ktx:1.3.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    // UniFFI's generated Kotlin bindings call the Rust shared library through JNA.
    // Use the Android AAR variant so its native dispatch libraries are packaged.
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20260814")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test:runner:1.7.0")

    compileOnly("com.google.errorprone:error_prone_annotations:2.53.0")
    compileOnly("com.google.code.findbugs:jsr305:3.0.2")
}
