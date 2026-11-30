// The native code of the app and the Kotlin it is called through, as one
// Android library module: the one native library per ABI (the Rune host,
// extensions/ui/hosts/android, which links the binding crate), the Kotlin
// generated from it, and Rune's Kotlin activity and view at the rev the UI
// workspace pins. ../../shared/build-android.sh makes all three before Gradle
// runs, under this module's build/ (never tracked). The app depends on this
// module.

import javax.inject.Inject

// The version of the certificate verifier's Kotlin half is the version of its
// Rust half: read from the lockfile of the UI workspace that builds the one
// library, so the two cannot differ.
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
        return version ?: error("$CRATE_NAME not found in extensions/ui/Cargo.lock")
    }

    companion object {
        const val CRATE_NAME = "rustls-platform-verifier-android"
    }
}

val rustlsPlatformVerifierVersion = providers.of(RustlsVersion::class.java) {
    parameters.lockFile.set(layout.projectDirectory.file("../../../ui/Cargo.lock"))
}

/**
 * Kotlin made outside Gradle (Rune's host, copied from the checkout cargo resolved, and the UniFFI
 * bindings), synced into a task output so it is registered as generated source.
 */
abstract class GeneratedKotlinTask : DefaultTask() {
    @get:InputDirectory
    abstract val source: DirectoryProperty

    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    @get:Inject
    abstract val files: FileSystemOperations

    @TaskAction
    fun copy() {
        files.sync {
            from(source)
            into(outputDirectory)
        }
    }
}

val generatedBindings = layout.buildDirectory.dir("generated/uniffi/kotlin")
val nativeLibraries = layout.buildDirectory.dir("rust/jniLibs")
val runeSource = layout.buildDirectory.dir("rune/kotlin")

plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "io.systemprompt.mobile.bindings"
    compileSdk = libs.versions.compileSdk.get().toInt()
    buildToolsVersion = libs.versions.buildTools.get()
    // Why: the Android plugin strips debug information from the native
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

// The module cannot compile without what build-android.sh makes; say where
// each comes from instead of failing on the first unresolved name.
val bindingsPresent = tasks.register("bindingsPresent") {
    val bindings = generatedBindings.map { it.asFile }
    val libraries = nativeLibraries.map { it.asFile }
    val rune = runeSource.map { it.asFile }
    doLast {
        check(bindings.get().isDirectory && libraries.get().isDirectory && rune.get().isDirectory) {
            "the native library, its Kotlin bindings and Rune's Kotlin are not built: " +
                "run extensions/mobile/shared/build-android.sh library (just mobile-android-library)"
        }
    }
}
tasks.named("preBuild") { dependsOn(bindingsPresent) }

// Why: Rune's Kotlin is registered as generated source, so the Kotlin compiler
// builds it while lint, which reads no generated source by default, judges
// only this repository's code; it is Rune's at the pinned rev.
val runeKotlin = tasks.register<GeneratedKotlinTask>("runeKotlin") {
    dependsOn(bindingsPresent)
    source.set(runeSource)
    outputDirectory.set(layout.buildDirectory.dir("generated/rune/kotlin"))
}

// Why: the UniFFI bindings are registered the same way, so lint (with
// checkDependencies and warningsAsErrors in the app) does not judge the
// generator's code either.
val uniffiKotlin = tasks.register<GeneratedKotlinTask>("uniffiKotlin") {
    dependsOn(bindingsPresent)
    source.set(generatedBindings)
    outputDirectory.set(layout.buildDirectory.dir("generated/uniffi-sources/kotlin"))
}

androidComponents {
    onVariants { variant ->
        variant.sources.kotlin?.addGeneratedSourceDirectory(runeKotlin, GeneratedKotlinTask::outputDirectory)
        variant.sources.kotlin?.addGeneratedSourceDirectory(uniffiKotlin, GeneratedKotlinTask::outputDirectory)
    }
}

dependencies {
    // What the generated bindings call the native library with, and the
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
