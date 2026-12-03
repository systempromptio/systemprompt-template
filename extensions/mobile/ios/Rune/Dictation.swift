// Dictation into the composer: SFSpeechRecognizer over the microphone through
// AVAudioEngine, reporting the words heard so far as they firm up and the
// words it settled on when it stops. Speech recognition and the microphone
// are asked for on first use; a refusal, or a device that cannot listen, is
// reported as the stop's reason, and the phone says it.

import AVFoundation
import Speech

/// What the recognizer reports, as `sp_ui_phone_dictation` takes it.
enum DictationReport: UInt8 {
    case listening = 0
    case heard
    case nothingHeard
    case notAvailable
    case noPermission
}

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
    typealias Report = @MainActor (DictationReport, String) -> Void

    // Why: a start waits on two permission prompts before it listens; a stop
    // or a second start in that wait must find the attempt already under way.
    private enum Phase { case idle, starting, listening }

    private let report: Report
    private let engine = AVAudioEngine()
    private var phase = Phase.idle
    private var attempt = 0
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var task: SFSpeechRecognitionTask?
    private var last = ""

    init(report: @escaping Report) {
        self.report = report
    }

    func start() {
        guard phase == .idle else { return }
        phase = .starting
        attempt += 1
        let mine = attempt
        Task { await begin(mine) }
    }

    /// Stops listening: the recognizer then reports the words it settled on.
    /// A stop before it listens ends the attempt, which reports nothing heard.
    func stop() {
        switch phase {
        case .idle: return
        case .starting: phase = .idle
        case .listening: stopListening()
        }
    }

    private func begin(_ mine: Int) async {
        let allowed = await speechAllowed()
        var recording = false
        if allowed {
            recording = await AVAudioApplication.requestRecordPermission()
        }
        guard attempt == mine else { return }
        guard phase == .starting else {
            report(.nothingHeard, "")
            return
        }
        guard allowed, recording else {
            phase = .idle
            report(.noPermission, "")
            return
        }
        do {
            try listen()
            phase = .listening
        } catch {
            finish()
            report(.notAvailable, "")
        }
    }

    private func listen() throws {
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
        // Why: a tap left on the bus makes the next installTap raise an
        // Objective-C exception, so an engine that does not start takes it off.
        do {
            engine.prepare()
            try engine.start()
        } catch {
            input.removeTap(onBus: 0)
            throw error
        }
        last = ""
        self.request = request
        task = recognizer.recognitionTask(
            with: request,
            resultHandler: reporting { [weak self] text, done in
                Task { @MainActor in self?.heard(text, done: done) }
            }
        )
    }

    private func heard(_ text: String, done: Bool) {
        guard task != nil else { return }
        if !text.isEmpty {
            last = text
        }
        guard done else {
            report(.listening, last)
            return
        }
        report(last.isEmpty ? .nothingHeard : .heard, last)
        finish()
    }

    private func stopListening() {
        if engine.isRunning {
            engine.stop()
        }
        // Why: removing a tap from a bus without one does nothing.
        engine.inputNode.removeTap(onBus: 0)
        request?.endAudio()
    }

    private func finish() {
        stopListening()
        task?.cancel()
        task = nil
        request = nil
        phase = .idle
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}
