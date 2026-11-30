package io.systemprompt.mobile.feature.preferences

import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.PreferencesInterface
import uniffi.systemprompt_mobile.PreferencesListener
import uniffi.systemprompt_mobile.PreferencesSnapshot
import uniffi.systemprompt_mobile.Settings
import uniffi.systemprompt_mobile.SupportFacts
import uniffi.systemprompt_mobile.ThemeChoice

private class FakeWatch : FeatureWatch(NoHandle) {
    var cancelled = false

    override fun cancel() {
        cancelled = true
    }
}

/** The library's preferences: a store that can be made to refuse a save, and the actions forwarded. */
private class FakePreferences(var refuse: Boolean = false) : PreferencesInterface {
    var snapshot = PreferencesSnapshot(
        phase = FeaturePhase.Content,
        settings = Settings(ThemeChoice.SYSTEM, notifications = true),
        support = SupportFacts("0.70.0", "http://127.0.0.1:8772", emptyList()),
        saveFailed = false,
        signingOut = false
    )
    val actions = mutableListOf<String>()
    var watch: FakeWatch? = null

    override fun state(): PreferencesSnapshot = snapshot

    override suspend fun watch(listener: PreferencesListener): FeatureWatch {
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun setTheme(theme: ThemeChoice) {
        actions += "theme:$theme"
        snapshot = if (refuse) {
            snapshot.copy(saveFailed = true)
        } else {
            snapshot.copy(settings = snapshot.settings.copy(theme = theme), saveFailed = false)
        }
    }

    override suspend fun setNotifications(on: Boolean) {
        actions += "notifications:$on"
        snapshot = snapshot.copy(settings = snapshot.settings.copy(notifications = on))
    }

    override suspend fun signOut() {
        actions += "sign_out"
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class PreferencesViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun model(
        preferences: FakePreferences,
        applied: MutableList<ThemeChoice>,
        scope: CoroutineScope
    ): PreferencesViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { PreferencesViewModel(preferences, { applied += it }, scope) } }
    )[PreferencesViewModel::class]

    @Test
    fun aThemeTheLibraryKeptIsHandedToThePlatform() = runTest(dispatcher) {
        val applied = mutableListOf<ThemeChoice>()
        val preferences = FakePreferences()
        val model = model(preferences, applied, this)
        runCurrent()
        model.setTheme(ThemeChoice.DARK)
        model.setNotifications(false)
        runCurrent()
        assertEquals(listOf(ThemeChoice.DARK), applied)
        assertEquals(false, model.state.value.settings.notifications)
        store.clear()
        assertTrue(checkNotNull(preferences.watch).cancelled)
    }

    @Test
    fun aThemeTheDeviceCouldNotKeepIsNotApplied() = runTest(dispatcher) {
        val applied = mutableListOf<ThemeChoice>()
        val model = model(FakePreferences(refuse = true), applied, this)
        runCurrent()
        model.setTheme(ThemeChoice.LIGHT)
        runCurrent()
        assertTrue(applied.isEmpty())
        assertTrue(model.state.value.saveFailed)
    }

    @Test
    fun aSignOutRunsOutsideTheSessionItEnds() = runTest(dispatcher) {
        val preferences = FakePreferences()
        val model = model(preferences, mutableListOf(), this)
        runCurrent()
        model.signOut()
        // Why: signing out clears the session's ViewModels; the sign-out must still be sent.
        store.clear()
        runCurrent()
        assertEquals(listOf("sign_out"), preferences.actions)
    }
}
