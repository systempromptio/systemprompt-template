import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// The app: one activity over Rune's (dev.rune.RuneActivity) that loads the
// one native library, plus the platform services the host reaches through Kotlin.
// Every native library and every Kotlin source it does not own comes from
// :bindings (../shared/build-android.sh builds them first).
plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.detekt)
    alias(libs.plugins.ktlint)
}

// The version code follows the version name (MAJOR * 1000000 + MINOR * 1000 +
// PATCH), so a release the instance serves always installs over an older one.
val appVersionName = libs.versions.appVersionName.get()
val appVersionCode = appVersionName.split('.').let { parts ->
    require(parts.size == 3 && parts.all { part -> part.toIntOrNull()?.let { it in 0..999 } == true }) {
        "appVersionName is '$appVersionName'; it is MAJOR.MINOR.PATCH with each part 0 to 999"
    }
    parts[0].toInt() * 1_000_000 + parts[1].toInt() * 1_000 + parts[2].toInt()
}

// The release signing input: the four MOBILE_ANDROID_* environment variables,
// else the untracked keystore.properties beside settings.gradle.kts (storeFile,
// storePassword, keyAlias, keyPassword; storeFile relative to that file).
// scripts/mobile/release-keystore.sh writes a throwaway one. With neither,
// the debug build is unaffected and a release package refuses to build.
val signingFile = rootProject.file("keystore.properties")
val signingProperties = Properties().apply {
    if (signingFile.isFile) signingFile.inputStream().use { load(it) }
}

fun signingValue(environment: String, property: String): String? =
    providers.environmentVariable(environment).orNull?.takeIf { it.isNotBlank() }
        ?: signingProperties.getProperty(property)?.takeIf { it.isNotBlank() }

val releaseStore = signingValue("MOBILE_ANDROID_KEYSTORE", "storeFile")?.let { rootProject.file(it) }
val releaseStorePassword = signingValue("MOBILE_ANDROID_KEYSTORE_PASSWORD", "storePassword")
val releaseKeyAlias = signingValue("MOBILE_ANDROID_KEY_ALIAS", "keyAlias")
val releaseKeyPassword = signingValue("MOBILE_ANDROID_KEY_PASSWORD", "keyPassword")
val releaseSigned = releaseStore?.isFile == true &&
    releaseStorePassword != null && releaseKeyAlias != null && releaseKeyPassword != null

android {
    namespace = "io.systemprompt.mobile"
    compileSdk = libs.versions.compileSdk.get().toInt()
    buildToolsVersion = libs.versions.buildTools.get()
    // Why: the Android plugin strips debug information from the native
    // libraries (from :bindings) with this NDK's tools when it packages them.
    ndkVersion = libs.versions.ndk.get()

    defaultConfig {
        applicationId = "io.systemprompt.mobile"
        minSdk = libs.versions.minSdk.get().toInt()
        targetSdk = libs.versions.targetSdk.get().toInt()
        versionCode = appVersionCode
        versionName = appVersionName
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // Why: the sealed-credential tests prove the credential survives a
        // process restart, so every instrumented test runs in a process of
        // its own (the orchestrator), and the app's data stays between them.
        testInstrumentationRunnerArguments["clearPackageData"] = "false"
    }

    testOptions {
        execution = "ANDROIDX_TEST_ORCHESTRATOR"
    }

    signingConfigs {
        if (releaseSigned) {
            create("release") {
                storeFile = releaseStore
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    // The hosts beyond loopback the shared library may reach over plain HTTP
    // (its CleartextPolicy): the emulator's view of this machine in the debug
    // build; none in the release build, which the library refuses to open
    // with any. Loopback (the device's own, over adb reverse) is always
    // reachable.
    buildTypes {
        getByName("debug") {
            buildConfigField("String", "CLEARTEXT_HOSTS", "\"10.0.2.2\"")
            // Why: the emulator is shared between several working copies; a
            // debug build may install beside the others under its own id
            // (-Pmobile.applicationIdSuffix=.lane). Release builds never do.
            providers.gradleProperty("mobile.applicationIdSuffix").orNull?.let { applicationIdSuffix = it }
        }
        getByName("release") {
            buildConfigField("String", "CLEARTEXT_HOSTS", "\"\"")
            if (releaseSigned) signingConfig = signingConfigs.getByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Why: the launcher icon and the window's colours come from the theme
    // source, read where themegen writes them (extensions/ui/generated/android),
    // so there is no copy to drift.
    sourceSets {
        getByName("main") {
            res.directories.add(rootProject.file("../../ui/generated/android").path)
        }
    }

    buildFeatures {
        // The app's version, which it reports to the shared library
        // (AppFacts.app_version), and the cleartext hosts.
        buildConfig = true
    }

    lint {
        warningsAsErrors = true
        abortOnError = true
        checkDependencies = true
        // Why: the pins move deliberately (shared/toolchain.env and the
        // catalog), not because a newer release or API level exists.
        disable += setOf("GradleDependency", "NewerVersionAvailable", "AndroidGradlePluginVersion", "OldTargetApi")
        // Why: a library's bundled lint checks built against an older lint
        // API are skipped by lint itself; that is the library's to fix.
        disable += "ObsoleteLintCustomCheck"
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_17
        allWarningsAsErrors = true
    }
}

detekt {
    buildUponDefaultConfig = true
    config.setFrom(rootProject.file("config/detekt/detekt.yml"))
    source.setFrom("src")
}

ktlint {
    version.set(libs.versions.ktlint.get())
    android.set(true)
    ignoreFailures.set(false)
}

dependencies {
    // The native library, the Kotlin generated from it and
    // Rune's Kotlin host.
    implementation(project(":bindings"))
    // The process lifecycle the app drives App.foreground() and background() from.
    implementation(libs.androidx.lifecycle.process)
    // The browser sign-in's sheet (a Custom Tab).
    implementation(libs.androidx.browser)
    // The pairing-code scanner: the camera's frames and the QR decoder.
    implementation(libs.androidx.camera.camera2)
    implementation(libs.androidx.camera.lifecycle)
    implementation(libs.androidx.camera.view)
    implementation(libs.zxing.core)

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)

    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.core)
    androidTestUtil(libs.androidx.test.orchestrator)
}

// Why: a native library left in src/main/jniLibs (an older layout wrote it there) is packaged ahead of the ones
// :bindings builds, so the app then fails with UnsatisfiedLinkError against a stale surface; refuse it here.
val staleNativeLibraries = file("src/main/jniLibs").walkTopDown().filter { it.isFile && it.extension == "so" }.toList()
if (staleNativeLibraries.isNotEmpty()) {
    throw GradleException(
        "remove extensions/mobile/android/app/src/main/jniLibs: its native libraries " +
            "(${staleNativeLibraries.joinToString { it.name }}) shadow the ones :bindings builds " +
            "(UnsatisfiedLinkError at run time)"
    )
}

// A release package is signed or not built: without the signing input the
// plugin would leave an unsigned APK that no device installs.
val releaseSigningPresent = tasks.register("releaseSigningPresent") {
    val signed = releaseSigned
    doLast {
        check(signed) {
            "the release build has no signing input: set MOBILE_ANDROID_KEYSTORE, " +
                "MOBILE_ANDROID_KEYSTORE_PASSWORD, MOBILE_ANDROID_KEY_ALIAS and MOBILE_ANDROID_KEY_PASSWORD, " +
                "or write extensions/mobile/android/keystore.properties " +
                "(scripts/mobile/release-keystore.sh makes a throwaway one)"
        }
    }
}
tasks.matching { it.name == "packageRelease" }.configureEach { dependsOn(releaseSigningPresent) }

androidComponents {
    // Why: the release build's own JVM test proves it reads no launch arguments
    // (src/testRelease); the plugin builds host tests for debug alone otherwise.
    beforeVariants(selector().withBuildType("release")) { variant ->
        variant.hostTests[com.android.build.api.variant.HostTestBuilder.UNIT_TEST_TYPE]?.enable = true
    }
}
