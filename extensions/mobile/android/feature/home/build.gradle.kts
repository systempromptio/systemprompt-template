// The shell's own screens: home (shell.home) and the feature an instance has
// disabled (shell.feature_disabled). Home's snapshot carries one part per
// compiled feature (runs, approvals, chat, inbox), so each part is a source
// directory of its own, src/part/<feature> when the feature is in this build
// and src/absent/<feature> otherwise: the build compiles against exactly the
// HomeSnapshot the shared library was generated with.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.detekt)
    alias(libs.plugins.ktlint)
}

@Suppress("UNCHECKED_CAST")
val mobileFeatures = gradle.extra["mobile.features"] as List<String>
val homeParts = listOf("runs", "approvals", "chat", "inbox").associateWith { it in mobileFeatures }

android {
    namespace = "io.systemprompt.mobile.feature.home"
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

    sourceSets {
        getByName("main") {
            homeParts.forEach { (feature, present) ->
                kotlin.directories.add(if (present) "src/part/$feature" else "src/absent/$feature")
                if (present && file("src/part/$feature/res").isDirectory) res.directories.add("src/part/$feature/res")
            }
        }
        // Why: these tests build a HomeSnapshot with every part, which exists only when all four parts
        // are compiled in.
        if (homeParts.values.all { it }) {
            getByName("test") { kotlin.directories.add("src/testAll/kotlin") }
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
    source.setFrom(
        "src/main",
        "src/test",
        "src/testAll",
        homeParts.map { (feature, present) ->
            if (present) "src/part/$feature" else "src/absent/$feature"
        }
    )
}

ktlint {
    version.set(libs.versions.ktlint.get())
    android.set(true)
    ignoreFailures.set(false)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.lifecycle.viewmodel)
    implementation(project(":design"))
    implementation(project(":feature:api"))

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
    // Why: the JVM tests stand in for the shared library with fakes of its generated interfaces, whose
    // records reference JNA types; the library itself never loads on the JVM.
    testImplementation(project(":bindings"))
}

// Why: the instrumented tests are the app's (app/src/androidTest); a library
// module builds no test APK of its own for the device.
androidComponents {
    beforeVariants { variant ->
        variant.deviceTests[com.android.build.api.variant.DeviceTestBuilder.ANDROID_TEST_TYPE]?.enable = false
    }
}
