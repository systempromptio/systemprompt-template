package io.systemprompt.mobile

import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import uniffi.systemprompt_mobile_app.DictationReport
import uniffi.systemprompt_mobile_app.DictationStop
import uniffi.systemprompt_mobile_app.dictationChanged

/**
 * The platform's speech recogniser, on the device where it offers that: the words heard so far and the words
 * it settles on go to the shell through the library; no audio is kept and none reaches the instance.
 */
internal class Dictation(private val context: Context) {
    private var recognizer: SpeechRecognizer? = null
    private var listening = false

    fun start() {
        val ready = recognizer ?: create()?.also {
            it.setRecognitionListener(Listener(this))
            recognizer = it
        }
        if (ready == null) {
            dictationChanged(DictationReport.Stopped(DictationStop.NOT_AVAILABLE))
            return
        }
        listening = true
        dictationChanged(DictationReport.Listening(""))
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

    fun release() {
        recognizer?.destroy()
        recognizer = null
    }

    fun partial(words: String) {
        if (listening) dictationChanged(DictationReport.Listening(words))
    }

    fun settled(words: String) {
        listening = false
        dictationChanged(
            if (words.isBlank()) {
                DictationReport.Stopped(DictationStop.NOTHING_HEARD)
            } else {
                DictationReport.Heard(words)
            }
        )
    }

    fun failed(error: Int) {
        listening = false
        val reason = when (error) {
            SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> DictationStop.NOTHING_HEARD
            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> DictationStop.NO_PERMISSION
            else -> DictationStop.NOT_AVAILABLE
        }
        dictationChanged(DictationReport.Stopped(reason))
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
private class Listener(private val dictation: Dictation) : RecognitionListener {
    override fun onPartialResults(partialResults: Bundle?) = dictation.partial(words(partialResults))

    override fun onResults(results: Bundle?) = dictation.settled(words(results))

    override fun onError(error: Int) = dictation.failed(error)

    override fun onReadyForSpeech(params: Bundle?) {
        // Why: the listening state is reported from the moment dictation starts.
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
