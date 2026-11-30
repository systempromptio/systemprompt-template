package io.systemprompt.mobile.feature.api

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.vector.ImageVector
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.Feature

/**
 * One opt-in feature as the shell sees it. A feature module exports exactly one object implementing this; the
 * app lists the objects of the modules its build includes (app/build.gradle.kts generates that list) and
 * builds its navigation from the ones the instance admits.
 */
interface FeatureEntry {
    /** The feature of the shared library this module draws; the shell admits it by this value. */
    val feature: Feature

    @get:StringRes
    val title: Int

    val icon: ImageVector

    val placement: Placement

    /** Every destination this feature draws. The first is its root, the one a tab or an action opens. */
    val destinations: List<FeatureDestination>
}

/** The route a tab or a top-bar action opens. */
val FeatureEntry.rootRoute: String get() = destinations.first().pattern

/** Where the shell offers the feature: a bottom-bar tab, or an action in home's top bar. */
enum class Placement { Tab, TopBar }

/**
 * A screen of a feature at a route pattern of [Routes]: literal segments and {name} arguments. [content]
 * draws the whole screen below the status bar and above the bottom bar.
 */
class FeatureDestination(val pattern: String, val content: @Composable (FeatureContext) -> Unit)

/** What a destination is drawn with: the host, and the arguments its route carried. */
class FeatureContext(val host: FeatureHost, val arguments: RouteArguments)

/**
 * The shell, as a feature sees it. [app] is the process's one App, from the app-level holder: a feature builds
 * its Rust object from it (app.runs(), app.approvals(), ...) inside a ViewModel, and the shell scopes every
 * ViewModel a destination creates to the signed-in session, so signing out tears them all down.
 */
interface FeatureHost {
    val app: App

    /** Whether [back] leads somewhere inside the shell. */
    val canGoBack: Boolean

    /** Opens [route] (built with [Routes]) on top of the current destination. */
    fun navigate(route: String)

    /**
     * Whether [route] is drawn by a feature this build includes and the instance admits, so a link to another
     * feature's destination (a held call's approval from chat) is offered only where it leads there.
     */
    fun canOpen(route: String): Boolean

    fun back()
}
