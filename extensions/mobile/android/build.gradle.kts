// Plugins are declared once here and applied per module. Every version comes
// from gradle/libs.versions.toml, which is also the dependency allowlist.
buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        // Why: the Android plugin compiles Kotlin itself and otherwise asks
        // for its own floor release of the Kotlin Gradle plugin; the catalog's
        // pin (kotlin, repeated in shared/toolchain.env) is the one used.
        classpath(libs.kotlin.gradle.plugin)
    }
}

plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.library) apply false
    alias(libs.plugins.detekt) apply false
    alias(libs.plugins.ktlint) apply false
}
