// The theme, the tokens and the component set every screen is drawn from
// (README.md). It depends on Compose alone: never on a feature, never on the
// bindings.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.detekt)
    alias(libs.plugins.ktlint)
}

val themeResources: File = rootProject.file("../../ui/generated/android")

android {
    namespace = "io.systemprompt.mobile.design"
    compileSdk = libs.versions.compileSdk.get().toInt()
    buildToolsVersion = libs.versions.buildTools.get()

    defaultConfig {
        minSdk = libs.versions.minSdk.get().toInt()
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    // Why: the colours are themegen's output, read where it writes them
    // (extensions/ui/generated/android), so there is no copy to drift.
    sourceSets {
        getByName("main") {
            res.srcDir(themeResources)
        }
    }

    testOptions {
        unitTests.all { test ->
            test.systemProperty("theme.generated", themeResources.parentFile.absolutePath)
            test.inputs.dir(themeResources)
        }
    }

    lint {
        warningsAsErrors = true
        abortOnError = true
        disable += setOf("GradleDependency", "NewerVersionAvailable", "AndroidGradlePluginVersion", "OldTargetApi")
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
    api(platform(libs.androidx.compose.bom))
    api(libs.androidx.compose.ui)
    api(libs.androidx.compose.material3)
    // Why: AppTheme sets the system bar icons through androidx.core's WindowCompat.
    implementation(libs.androidx.activity.compose)

    testImplementation(libs.junit)
}

// Why: the instrumented tests are the app's (app/src/androidTest); a library
// module builds no test APK of its own for the device.
androidComponents {
    beforeVariants { variant ->
        variant.deviceTests[com.android.build.api.variant.DeviceTestBuilder.ANDROID_TEST_TYPE]?.enable = false
    }
}
