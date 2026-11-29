// One application module. The Kotlin host is Rune's own source at the pin,
// compiled from the checkout cargo resolved (Gradle property rune.android.src,
// set by build.sh), so the activity and the Rust side always come from the
// same rev. The native libraries are build.sh's output under build/jniLibs.
// Why: the Android plugin's built-in Kotlin asks for its floor release of the
// Kotlin Gradle plugin; the mobile app's pin (2.4.21) is the one this machine
// and the mobile build already resolve, so the spike lifts it to the same.
buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21")
    }
}

plugins {
    id("com.android.application") version "9.5.3"
}

val runeAndroidSrc = providers.gradleProperty("rune.android.src").orNull
    ?: error("rune.android.src is unset: run build.sh, which resolves Rune's checkout")

android {
    namespace = "io.systemprompt.ui.spike"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "io.systemprompt.ui.spike"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.70.0"
    }

    sourceSets {
        getByName("main") {
            kotlin.directories.add(runeAndroidSrc)
            jniLibs.directories.add(layout.buildDirectory.dir("jniLibs").get().asFile.path)
        }
    }
}
