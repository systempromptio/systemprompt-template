// The Android app of the mobile flavour: the app (:app), the Rune host that
// draws every screen, and :bindings, which packages the native code and the
// Kotlin it is called through: the shared Rust library with its generated
// Kotlin, and the host library with Rune's Kotlin activity, both built by
// ../shared/build-android.sh before Gradle runs.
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
        // follows the crate in core/Cargo.lock (bindings/build.gradle.kts).
        maven {
            url = uri("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/")
            content {
                includeGroup("org.rustls")
            }
        }
    }
}

rootProject.name = "mobile"

include(":app")
include(":bindings")
