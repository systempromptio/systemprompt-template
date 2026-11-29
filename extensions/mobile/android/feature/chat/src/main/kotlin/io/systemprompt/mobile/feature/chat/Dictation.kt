package io.systemprompt.mobile.feature.chat

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext

/** Where dictation is: not running, listening (with the words heard so far), or stopped and why. */
sealed interface DictationState {
    data object Idle : DictationState

    data class Listening(val heard: String) : DictationState

    data class Stopped(val reason: DictationStop) : DictationState
}

/** Why dictation stopped without words for the composer. */
enum class DictationStop { NothingHeard, NotAvailable, NoPermission }

/** Dictation as the composer draws it: its state, and starting and stopping it. */
class DictationUi(val state: DictationState, val onStart: () -> Unit, val onStop: () -> Unit)

/**
 * The platform's speech recogniser, on the device where it offers that: the words it settles on go to [onHeard]
 * (the composer, through the library); nothing else leaves the phone, and no audio reaches the instance. The
 * microphone permission is asked for the first time dictation starts.
 */
@Composable
fun rememberDictation(onHeard: (String) -> Unit): DictationUi {
    val context = LocalContext.current
    val heard by rememberUpdatedState(onHeard)
    val dictation = remember(context) { Dictation(context.applicationContext) { heard(it) } }
    DisposableEffect(dictation) { onDispose { dictation.release() } }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) dictation.start() else dictation.refused()
    }
    return DictationUi(
        state = dictation.state,
        onStart = {
            val granted =
                context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
            if (granted) dictation.start() else permission.launch(Manifest.permission.RECORD_AUDIO)
        },
        onStop = dictation::stop
    )
}

internal class Dictation(private val context: Context, private val onHeard: (String) -> Unit) {
    var state: DictationState by mutableStateOf(DictationState.Idle)
        private set

    private var recognizer: SpeechRecognizer? = null

    fun start() {
        val ready = recognizer ?: create()?.also {
            it.setRecognitionListener(DictationListener(this))
            recognizer = it
        }
        if (ready == null) {
            state = DictationState.Stopped(DictationStop.NotAvailable)
            return
        }
        state = DictationState.Listening("")
        ready.startListening(
            Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
                .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                .putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
                .putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
        )
    }

    /** Stops listening; the words heard so far are still delivered as the result. */
    fun stop() {
        recognizer?.stopListening()
    }

    fun refused() {
        state = DictationState.Stopped(DictationStop.NoPermission)
    }

    fun release() {
        recognizer?.destroy()
        recognizer = null
    }

    internal fun partial(words: String) {
        if (state is DictationState.Listening) state = DictationState.Listening(words)
    }

    internal fun settled(words: String) {
        state = DictationState.Idle
        if (words.isNotBlank()) onHeard(words)
    }

    internal fun failed(error: Int) {
        state = DictationState.Stopped(
            when (error) {
                SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> DictationStop.NothingHeard
                SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> DictationStop.NoPermission
                else -> DictationStop.NotAvailable
            }
        )
    }

    // Why: on Android 12 and later the recogniser that runs on the device is preferred, so dictated words are not
    // sent to a recognition service; an older device asks its recogniser to prefer offline recognition.
    private fun create(): SpeechRecognizer? = when {
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            SpeechRecognizer.isOnDeviceRecognitionAvailable(context) ->
            SpeechRecognizer.createOnDeviceSpeechRecognizer(context)

        SpeechRecognizer.isRecognitionAvailable(context) -> SpeechRecognizer.createSpeechRecognizer(context)

        else -> null
    }
}

/** The recogniser's callbacks, on the main thread, handed to [dictation]. */
private class DictationListener(private val dictation: Dictation) : RecognitionListener {
    override fun onPartialResults(partialResults: Bundle?) = dictation.partial(words(partialResults))

    override fun onResults(results: Bundle?) = dictation.settled(words(results))

    override fun onError(error: Int) = dictation.failed(error)

    override fun onReadyForSpeech(params: Bundle?) {
        // Why: the listening state is drawn from the moment dictation starts.
    }

    override fun onBeginningOfSpeech() {
        // Why: the words heard arrive as partial results.
    }

    override fun onRmsChanged(rmsdB: Float) {
        // Why: no level meter is drawn.
    }

    override fun onBufferReceived(buffer: ByteArray?) {
        // Why: no audio is kept.
    }

    override fun onEndOfSpeech() {
        // Why: the result follows.
    }

    override fun onEvent(eventType: Int, params: Bundle?) {
        // Why: no recogniser-specific event is used.
    }

    private fun words(bundle: Bundle?): String =
        bundle?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty()
}
