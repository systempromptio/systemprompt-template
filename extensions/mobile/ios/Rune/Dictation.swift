// Dictation into the composer: SFSpeechRecognizer over the microphone through
// AVAudioEngine, reporting the words heard so far as they firm up, and once
// more, final, when it stops. Speech recognition and the microphone are asked
// for on first use; a refusal, or a device that cannot listen, is said once.

import AVFoundation
import Speech

private func speechAllowed() async -> Bool {
    await withCheckedContinuation { done in
        SFSpeechRecognizer.requestAuthorization { done.resume(returning: $0 == .authorized) }
    }
}

// Why: AVAudioEngine calls a tap on its render thread and the recognizer
// calls its handler on its own queue, so both closures are made outside any
// actor; the request takes buffers from any thread.
private func feeding(_ request: SFSpeechAudioBufferRecognitionRequest) -> AVAudioNodeTapBlock {
    nonisolated(unsafe) let request = request
    return { buffer, _ in request.append(buffer) }
}

private func reporting(
    _ deliver: @escaping @Sendable (String, Bool) -> Void
) -> (SFSpeechRecognitionResult?, (any Error)?) -> Void {
    { result, error in
        deliver(result?.bestTranscription.formattedString ?? "", error != nil || result?.isFinal == true)
    }
}

struct DictationUnavailable: Error {}

@MainActor
final class Dictation {
    typealias Heard = @MainActor (String, Bool) -> Void

    private let heard: Heard
    private let refused: @MainActor (String) -> Void
    private let engine = AVAudioEngine()
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var task: SFSpeechRecognitionTask?
    private var last = ""

    init(heard: @escaping Heard, refused: @escaping @MainActor (String) -> Void) {
        self.heard = heard
        self.refused = refused
    }

    /// Starts listening, or stops: the recognizer then reports its final
    /// words and the composer keeps them.
    func toggle() {
        if task != nil {
            stopListening()
            return
        }
        Task { await start() }
    }

    private func start() async {
        guard await speechAllowed() else {
            refused("Allow speech recognition in Settings to dictate a message.")
            return
        }
        guard await AVAudioApplication.requestRecordPermission() else {
            refused("Allow the microphone in Settings to dictate a message.")
            return
        }
        do {
            try begin()
        } catch {
            finish()
            refused("Dictation is not available on this device right now.")
        }
    }

    private func begin() throws {
        guard let recognizer = SFSpeechRecognizer(), recognizer.isAvailable else { throw DictationUnavailable() }
        let session = AVAudioSession.sharedInstance()
        try session.setCategory(.record, mode: .measurement, options: .duckOthers)
        try session.setActive(true, options: .notifyOthersOnDeactivation)
        let request = SFSpeechAudioBufferRecognitionRequest()
        request.shouldReportPartialResults = true
        let input = engine.inputNode
        let format = input.outputFormat(forBus: 0)
        guard format.sampleRate > 0 else { throw DictationUnavailable() }
        input.installTap(onBus: 0, bufferSize: 1024, format: format, block: feeding(request))
        engine.prepare()
        try engine.start()
        last = ""
        self.request = request
        task = recognizer.recognitionTask(
            with: request,
            resultHandler: reporting { [weak self] text, done in
                Task { @MainActor in self?.report(text, done: done) }
            }
        )
    }

    private func report(_ text: String, done: Bool) {
        guard task != nil else { return }
        if !text.isEmpty {
            last = text
        }
        heard(last, done)
        if done {
            finish()
        }
    }

    private func stopListening() {
        if engine.isRunning {
            engine.stop()
            engine.inputNode.removeTap(onBus: 0)
        }
        request?.endAudio()
    }

    private func finish() {
        stopListening()
        task?.cancel()
        task = nil
        request = nil
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}
