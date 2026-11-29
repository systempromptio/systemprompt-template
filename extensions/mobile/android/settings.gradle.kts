// The Android app of the mobile flavour: the app (:app), the design module
// (:design), the feature contract (:feature:api), sign-in and the shell's home
// (:feature:sign-in, :feature:home), one module per opt-in feature under
// feature/, and the shared Rust library with its generated Kotlin (:bindings),
// which also packages as an AAR.
pluginManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
        // Why: the Kotlin half of the system certificate verifier the shared
        // Rust library uses is published here and nowhere else. Its version
        // follows the crate in core/Cargo.lock (app/build.gradle.kts).
        maven {
            url = uri("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/")
            content {
                includeGroup("org.rustls")
            }
        }
    }
}

rootProject.name = "mobile"

// The opt-in features this build includes: the Gradle property
// mobile.features, else the MOBILE_FEATURES the Rust library step was given
// (shared/env.sh), else all. It must name the same features the shared
// library was built with: a feature module calls its slice of the generated
// Kotlin, which exists only when that slice was compiled in.
val optInFeatures = listOf("chat", "runs", "approvals", "inbox", "documents", "preferences")
val requestedFeatures = (
    providers.gradleProperty("mobile.features").orNull
        ?: providers.environmentVariable("MOBILE_FEATURES").orNull
        ?: "all"
    ).trim()
val mobileFeatures = if (requestedFeatures == "all") {
    optInFeatures
} else {
    requestedFeatures.split(',').map { it.trim() }.filter { it.isNotEmpty() }
}
require(mobileFeatures.isNotEmpty() && mobileFeatures.all { it in optInFeatures }) {
    "mobile.features is '$requestedFeatures'; it is all or a comma-separated list of $optInFeatures"
}
gradle.extra["mobile.features"] = optInFeatures.filter { it in mobileFeatures }

include(":app")
include(":design")
include(":feature:api")
include(":feature:sign-in")
include(":feature:home")
mobileFeatures.forEach { include(":feature:$it") }
// The shared Rust library and its generated Kotlin (shared/build-android.sh).
include(":bindings")
