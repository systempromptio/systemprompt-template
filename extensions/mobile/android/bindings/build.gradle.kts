// The shared Rust library as one Android library module: the native library
// per ABI and the Kotlin generated from it, both made by
// ../../shared/build-android.sh before Gradle runs and both under this
// module's build/ (never tracked). The app depends on this module;
// `gradlew :bindings:assembleRelease` packages the same thing as an AAR
// (build/outputs/aar/bindings-release.aar) for an app built elsewhere.

// The version of the certificate verifier's Kotlin half is the version of its
// Rust half: read from the binding crate's lockfile, so the two cannot differ.
abstract class RustlsVersion : ValueSource<String, RustlsVersion.Params> {
    interface Params : ValueSourceParameters {
        val lockFile: RegularFileProperty
    }

    override fun obtain(): String {
        val lines = parameters.lockFile.get().asFile.readLines()
        val name = lines.indexOfFirst { it.trim() == "name = \"$CRATE_NAME\"" }
        val version = lines.drop(name + 1)
            .takeIf { name >= 0 }
            ?.firstOrNull { it.trimStart().startsWith("version = ") }
            ?.substringAfter('"', "")
            ?.substringBefore('"', "")
            ?.takeIf { it.isNotEmpty() }
        return version ?: error("$CRATE_NAME not found in the binding crate's Cargo.lock")
    }

    companion object {
        const val CRATE_NAME = "rustls-platform-verifier-android"
    }
}

val rustlsPlatformVerifierVersion = providers.of(RustlsVersion::class.java) {
    parameters.lockFile.set(layout.projectDirectory.file("../../core/Cargo.lock"))
}

val generatedBindings = layout.buildDirectory.dir("generated/uniffi/kotlin")
val nativeLibraries = layout.buildDirectory.dir("rust/jniLibs")

plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "io.systemprompt.mobile.bindings"
    compileSdk = libs.versions.compileSdk.get().toInt()
    buildToolsVersion = libs.versions.buildTools.get()
    // Why: the Android plugin strips debug information from the shared Rust
    // library with this NDK's tools when it packages it.
    ndkVersion = libs.versions.ndk.get()

    defaultConfig {
        minSdk = libs.versions.minSdk.get().toInt()
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            kotlin.directories.add(generatedBindings.get().asFile.path)
            jniLibs.directories.add(nativeLibraries.get().asFile.path)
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
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
        // Why: this module compiles only generated code, whose style is the
        // generator's; a warning in it is the generator's to fix, and the
        // drift gate (scripts/mobile/bindings-drift.sh) is what fails when
        // the app stops compiling against it.
        allWarningsAsErrors = false
    }
}

// The module cannot compile without the generated bindings; say where they
// come from instead of failing on the first unresolved name.
val bindingsPresent = tasks.register("bindingsPresent") {
    val bindings = generatedBindings.map { it.asFile }
    val libraries = nativeLibraries.map { it.asFile }
    doLast {
        check(bindings.get().isDirectory && libraries.get().isDirectory) {
            "the shared Rust library and its Kotlin bindings are not built: " +
                "run extensions/mobile/shared/build-android.sh library (just mobile-android-library)"
        }
    }
}
tasks.named("preBuild") { dependsOn(bindingsPresent) }

dependencies {
    // What the generated bindings call the shared Rust library with, and the
    // Kotlin half of the certificate verifier that library uses. `api`: the
    // generated classes expose coroutines in their signatures.
    api(variantOf(libs.jna) { artifactType("aar") })
    api(libs.kotlinx.coroutines.android)
    // Why: the version is declared on the dependency itself, not by a
    // resolution rule, so it travels with this module to every consumer.
    implementation(libs.rustls.platform.verifier) {
        version { strictly(rustlsPlatformVerifierVersion.get()) }
        because("the Kotlin component must be the version of the ${RustlsVersion.CRATE_NAME} crate")
    }
}
