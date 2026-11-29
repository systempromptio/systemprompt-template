// The Android spike: one app module that packages the Rust host
// (extensions/ui/hosts/android) with Rune's Kotlin activity and view. It is a
// project of its own so the mobile app's build is not touched; build.sh runs
// it with the mobile app's Gradle wrapper and its version pins.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "ui-android-spike"
