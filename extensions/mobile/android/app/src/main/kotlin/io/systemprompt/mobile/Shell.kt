package io.systemprompt.mobile

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.runtime.toMutableStateList
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.design.AppBottomBar
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.BottomBarItem
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.FeatureHost
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.api.rootRoute
import io.systemprompt.mobile.feature.home.FeatureDisabledScreen
import io.systemprompt.mobile.feature.home.HomeActions
import io.systemprompt.mobile.feature.home.HomeHeader
import io.systemprompt.mobile.feature.home.HomeScreen
import io.systemprompt.mobile.feature.home.HomeViewModel
import io.systemprompt.mobile.feature.home.featureOfRoute
import kotlinx.coroutines.flow.MutableStateFlow
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.FeatureAdmission
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.Session
import uniffi.systemprompt_mobile.SessionSnapshot

/** The signed-in session the shell draws: the library's session, its last snapshot and admission, and sign-out. */
internal class SignedIn(
    val session: Session,
    val snapshot: SessionSnapshot,
    val admission: FeatureAdmission,
    val onSignOut: () -> Unit
)

/** The ids the tests and the screenshot tour look for. */
object ShellTags {
    const val SHELL = "shell"
    const val BOTTOM_BAR = "shell.bottom_bar"

    fun tab(route: String): String = "shell.tab.$route"
}

/**
 * Where the shell is: a stack of routes, the bottom of which is a tab's root. A feature navigates through it as
 * its [FeatureHost].
 */
internal class ShellNavigator(
    override val app: App,
    private val stack: SnapshotStateList<String>,
    private val admitted: List<FeatureEntry>
) : FeatureHost {
    val current: String get() = stack.last()
    val root: String get() = stack.first()

    override val canGoBack: Boolean get() = stack.size > 1

    override fun navigate(route: String) {
        if (route != current) stack.add(route)
    }

    override fun canOpen(route: String): Boolean =
        admitted.any { entry -> entry.destinations.any { Routes.match(it.pattern, route) != null } }

    override fun back() {
        if (canGoBack) stack.removeAt(stack.lastIndex)
    }

    /** Opens [route] on its own, as a tab's root. */
    fun select(route: String) {
        stack.clear()
        stack.add(route)
    }

    /** Opens [route] (a notification's) over [root], the tab it belongs to. */
    fun open(route: String, root: String) {
        select(root)
        navigate(route)
    }
}

/**
 * The signed-in app: home and the admitted features as tabs (the bottom bar the design module prescribes),
 * the top-bar features as home's actions, and a compiled feature the instance disabled drawn as
 * shell.feature_disabled. Every ViewModel a destination creates lives in the session's scope.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal fun Shell(holder: AppHolder, signedIn: SignedIn, pendingRoute: MutableStateFlow<String?>) {
    val admission = signedIn.admission
    val offered = includedFeatures.filter { it.feature in admission.admitted || it.feature in admission.disabled }
    val stack = rememberSaveable(saver = stackSaver) { listOf(Routes.HOME).toMutableStateList() }
    val navigator = remember(stack, admission) {
        ShellNavigator(holder.app, stack, offered.filter { it.feature in admission.admitted })
    }
    val tabs = listOf(Routes.HOME) + offered.filter { it.placement == Placement.Tab }.map { it.rootRoute }
    val route by pendingRoute.collectAsStateWithLifecycle()
    LaunchedEffect(route) {
        route?.let { wanted ->
            val owner = offered.firstOrNull { entry ->
                entry.destinations.any { Routes.match(it.pattern, wanted) != null }
            }
            val root = owner?.rootRoute?.takeIf { it in tabs } ?: Routes.HOME
            navigator.open(wanted, root)
            pendingRoute.value = null
        }
    }
    BackHandler(enabled = navigator.canGoBack) { navigator.back() }
    CompositionLocalProvider(LocalViewModelStoreOwner provides holder.sessionScope) {
        Surface(
            modifier = Modifier
                .fillMaxSize()
                .semantics { testTagsAsResourceId = true }
                .testTag(ShellTags.SHELL)
                // Why: a display cutout on a long edge (landscape) sits beside the content, not above it; the
                // bars handle the top and bottom insets themselves.
                .windowInsetsPadding(WindowInsets.displayCutout.only(WindowInsetsSides.Horizontal)),
            color = MaterialTheme.colorScheme.surface
        ) {
            Column {
                Box(modifier = Modifier.weight(1f)) {
                    Destination(navigator, offered, signedIn)
                }
                if (tabs.size > 1) {
                    AppBottomBar(
                        items = tabs.map { tab -> tabItem(tab, offered) },
                        selected = tabs.indexOf(navigator.root).coerceAtLeast(0),
                        onSelect = { navigator.select(tabs[it]) },
                        modifier = Modifier.testTag(ShellTags.BOTTOM_BAR)
                    )
                }
            }
        }
    }
}

@Composable
private fun tabItem(route: String, offered: List<FeatureEntry>): BottomBarItem {
    val entry = offered.firstOrNull { it.rootRoute == route }
    return if (entry == null) {
        BottomBarItem(stringResource(R.string.shell_home), AppIcons.Home, ShellTags.tab(route))
    } else {
        BottomBarItem(stringResource(entry.title), entry.icon, ShellTags.tab(route))
    }
}

@Composable
private fun Destination(navigator: ShellNavigator, offered: List<FeatureEntry>, signedIn: SignedIn) {
    val route = navigator.current
    val back = if (navigator.canGoBack) navigator::back else null
    val disabled = Routes.match(Routes.DISABLED, route)
    val found = offered.firstNotNullOfOrNull { entry ->
        entry.destinations.firstNotNullOfOrNull { destination ->
            Routes.match(destination.pattern, route)?.let { Triple(entry, destination, it) }
        }
    }
    when {
        route == Routes.HOME -> HomeDestination(navigator, offered, signedIn)

        disabled != null -> featureOfRoute(disabled["feature"])?.let { FeatureDisabledScreen(it, back) }

        found == null -> {
            // Why: a route no feature of this build draws (a notification for a feature left out of the
            // build) opens home instead.
            LaunchedEffect(route) { navigator.select(Routes.HOME) }
        }

        found.first.feature in signedIn.admission.admitted -> Box(
            modifier = Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top))
        ) {
            found.second.content(FeatureContext(navigator, found.third))
        }

        else -> FeatureDisabledScreen(found.first.feature, back)
    }
}

@Composable
private fun HomeDestination(navigator: ShellNavigator, offered: List<FeatureEntry>, signedIn: SignedIn) {
    val session = signedIn.session
    val snapshot = signedIn.snapshot
    val home = remember(session) {
        try {
            session.home()
        } catch (_: MobileException) {
            null
        }
    }
    if (home == null) {
        LoadingSkeleton(rows = 4)
        return
    }
    val model: HomeViewModel = viewModel(key = HOME_KEY, factory = HomeViewModel.factory(home))
    val state by model.state.collectAsStateWithLifecycle()
    val actions = offered.filter { it.placement == Placement.TopBar }.map { entry ->
        IconAction(entry.icon, stringResource(entry.title)) { navigator.navigate(entry.rootRoute) }
    }
    HomeScreen(
        state = state,
        header = HomeHeader(
            title = snapshot.instance.displayName ?: stringResource(R.string.app_name),
            subtitle = snapshot.user?.let { it.displayName ?: it.email },
            actions = actions
        ),
        actions = HomeActions(onOpen = navigator::navigate, onRefresh = model::refresh, onSignOut = signedIn.onSignOut)
    )
}

private const val HOME_KEY = "home"

private val stackSaver = listSaver<SnapshotStateList<String>, String>(
    save = { it.toList() },
    restore = { it.toMutableStateList() }
)
