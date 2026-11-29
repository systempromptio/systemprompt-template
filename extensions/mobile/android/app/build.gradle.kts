import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.detekt)
    alias(libs.plugins.ktlint)
}

android {
    namespace = "io.systemprompt.mobile"
    compileSdk = libs.versions.compileSdk.get().toInt()
    buildToolsVersion = libs.versions.buildTools.get()
    // Why: the Android plugin strips debug information from the shared Rust
    // library (from :bindings) with this NDK's tools when it packages the app.
    ndkVersion = libs.versions.ndk.get()

    defaultConfig {
        applicationId = "io.systemprompt.mobile"
        minSdk = libs.versions.minSdk.get().toInt()
        targetSdk = libs.versions.targetSdk.get().toInt()
        versionCode = libs.versions.appVersionCode.get().toInt()
        versionName = libs.versions.appVersionName.get()
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // Why: the sealed-credential tests prove the credential survives a
        // process restart, so every instrumented test runs in a process of
        // its own (the orchestrator), and the app's data stays between them.
        testInstrumentationRunnerArguments["clearPackageData"] = "false"
    }

    testOptions {
        execution = "ANDROIDX_TEST_ORCHESTRATOR"
    }

    // The hosts the shared library may reach over plain HTTP (its
    // CleartextPolicy): the development instance in the debug build (the
    // emulator's view of this machine, and the device's own loopback over adb
    // reverse); none in the release build.
    buildTypes {
        getByName("debug") {
            buildConfigField("String", "CLEARTEXT_HOSTS", "\"10.0.2.2,127.0.0.1,localhost\"")
        }
        getByName("release") {
            buildConfigField("String", "CLEARTEXT_HOSTS", "\"\"")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        // The app's version, which it reports to the shared library.
        buildConfig = true
    }

    // Why: design/ and feature/<group>/ are the directories the design and
    // feature modules will own. Until each is a module, :app compiles their
    // sources, so the code already lives where the iOS project keeps its
    // Design/ and Features/ groups. The generated bindings are the :bindings
    // module.
    sourceSets {
        getByName("main") {
            kotlin.directories.add("../design/src/main/kotlin")
            kotlin.directories.add("../feature/sign-in/src/main/kotlin")
            res.directories.add("../feature/sign-in/src/main/res")
        }
        getByName("test") {
            kotlin.directories.add("../feature/sign-in/src/test/kotlin")
        }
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
    source.setFrom("src", "../design/src", "../feature")
}

ktlint {
    version.set(libs.versions.ktlint.get())
    android.set(true)
    ignoreFailures.set(false)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.lifecycle.viewmodel)

    // The shared Rust library and the Kotlin generated from it.
    implementation(project(":bindings"))

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)

    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestUtil(libs.androidx.test.orchestrator)
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
}
