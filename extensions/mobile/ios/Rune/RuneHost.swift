// The Rust host (crate systemprompt-ui-ios) behind a Swift face: one per Rune
// surface, called on the main thread only. Strings cross as UTF-8; strings the
// host returns are freed here with sp_ui_string_free.

import QuartzCore
import UIKit

struct RuneHostError: Error, CustomStringConvertible {
    let description: String
}

enum RuneAction: UInt8 {
    case activate = 0, focus, increment, decrement, setValue, scrollIntoView
}

// Why: Swift 6 gives a closure written inside a main-actor type that actor's
// isolation and checks it when called; Rune calls the waker from its own
// threads, so it is a free function, which carries no isolation.
private func runeWake(_ context: UnsafeMutableRawPointer?) {
    guard let context else { return }
    let waker = Unmanaged<RuneHost.Waker>.fromOpaque(context).takeUnretainedValue()
    DispatchQueue.main.async { MainActor.assumeIsolated { waker.fire() } }
}

@MainActor
final class RuneHost {
    /// Mounts an app on a layer: `sp_ui_spike_create` for the spike, or
    /// another app's create entry with the same signature.
    typealias Create = (UnsafePointer<SpHostConfig>) -> OpaquePointer?

    // Why: Rune calls the waker from any thread; it only hops to the main
    // queue, where the closure it holds runs.
    fileprivate final class Waker: @unchecked Sendable {
        let fire: @MainActor () -> Void
        init(_ fire: @escaping @MainActor () -> Void) { self.fire = fire }
    }

    // Why: the host is freed in deinit, which Swift runs nonisolated; the
    // pointer is only ever used on the main thread.
    nonisolated(unsafe) private let raw: OpaquePointer

    static func prewarm(metal: Bool) {
        sp_ui_prewarm(metal)
    }

    init(
        layer: CAMetalLayer,
        size: CGSize,
        scale: CGFloat,
        dark: Bool,
        create: Create = { sp_ui_spike_create($0) },
        wake: @escaping @MainActor () -> Void
    ) throws {
        // The waker is retained for the life of the process: Rune may hold
        // its copy of the callback on another thread past the host's end.
        let context = Unmanaged.passRetained(Waker(wake)).toOpaque()
        var config = SpHostConfig(
            layer: Unmanaged.passUnretained(layer).toOpaque(),
            width: Float(size.width),
            height: Float(size.height),
            scale: Float(scale),
            dark: dark,
            wake: runeWake,
            wake_ctx: context
        )
        guard let raw = withUnsafePointer(to: &config, { create($0) }) else {
            throw RuneHostError(description: Self.take(sp_ui_last_error()) ?? "the host could not start")
        }
        self.raw = raw
    }

    deinit {
        sp_ui_host_free(raw)
    }

    private static func take(_ text: UnsafeMutablePointer<CChar>?) -> String? {
        guard let text else { return nil }
        defer { sp_ui_string_free(text) }
        return String(cString: text)
    }

    func frame() -> SpFrame {
        var out = SpFrame()
        sp_ui_frame(raw, &out)
        return out
    }

    func resize(_ size: CGSize, scale: CGFloat) {
        sp_ui_resize(raw, Float(size.width), Float(size.height), Float(scale))
    }

    func touch(id: UInt64, phase: UInt8, at point: CGPoint, time: TimeInterval) {
        var touch = SpTouch(id: id, phase: phase, x: Float(point.x), y: Float(point.y), time: time)
        sp_ui_touch(raw, &touch)
    }

    func insertText(_ text: String) { sp_ui_insert_text(raw, text) }

    func deleteBackward() { sp_ui_delete_backward(raw) }

    func setMarkedText(_ text: String, selected: NSRange) {
        sp_ui_set_marked_text(raw, text, UInt32(max(selected.location, 0)), UInt32(max(selected.length, 0)))
    }

    func unmarkText() { sp_ui_unmark_text(raw) }

    func paste(_ text: String) { sp_ui_paste(raw, text) }

    func focusKey() -> String? { Self.take(sp_ui_focus_key(raw)) }

    /// The focused field's text and its selection in UTF-16 units.
    func focusedText() -> (String, NSRange)? {
        var selection: [UInt32] = [0, 0]
        guard let text = Self.take(sp_ui_focused_text(raw, &selection)) else { return nil }
        let start = Int(selection[0])
        return (text, NSRange(location: start, length: Int(selection[1]) - start))
    }

    /// The focused element's rectangle and caret, in the surface's points.
    func focusRects() -> (field: CGRect, caret: CGRect)? {
        var field = SpRect()
        var caret = SpRect()
        guard sp_ui_focus_rects(raw, &field, &caret) else { return nil }
        return (Self.rect(field), Self.rect(caret))
    }

    func accessibilitySnapshot() -> (json: Data, changed: Bool) {
        var changed = false
        let json = Self.take(sp_ui_a11y_snapshot(raw, &changed)) ?? "{}"
        return (Data(json.utf8), changed)
    }

    func accessibilityAction(_ index: Int, _ action: RuneAction, value: String? = nil) -> Bool {
        sp_ui_a11y_action(raw, UInt32(index), action.rawValue, value)
    }

    func setDark(_ dark: Bool) { sp_ui_set_dark(raw, dark) }

    func setPresence(foreground: Bool) { sp_ui_phone_presence(raw, foreground) }

    func setReducedMotion(_ reduced: Bool) { sp_ui_set_reduced_motion(raw, reduced) }

    func setSafeArea(_ insets: UIEdgeInsets) {
        sp_ui_set_safe_area(raw, Float(insets.top), Float(insets.right), Float(insets.bottom), Float(insets.left))
    }

    func setKeyboardInset(_ points: CGFloat) { sp_ui_set_keyboard_inset(raw, Float(points)) }

    /// The keyboard animation the next inset belongs to: its duration in
    /// seconds and its `UIView.AnimationCurve` raw value, as the keyboard
    /// notification reports them.
    func setKeyboardMotion(duration: TimeInterval, curve: Int) {
        sp_ui_set_keyboard_motion(raw, duration, Int64(curve))
    }

    /// Every haptic code waiting: the host hands out at most a buffer's worth
    /// per call and keeps the rest, so a full buffer asks again.
    func takeHaptics() -> [UInt8] {
        var all: [UInt8] = []
        var codes = [UInt8](repeating: 0, count: 32)
        while true {
            let count = Int(sp_ui_take_haptics(raw, &codes, UInt32(codes.count)))
            all.append(contentsOf: codes.prefix(count))
            if count < codes.count { return all }
        }
    }

    func takeURLs() -> [String] {
        guard let lines = Self.take(sp_ui_take_urls(raw)) else { return [] }
        return lines.split(separator: "\n").map(String.init)
    }

    /// The text the phone copied in the last frame, for the pasteboard.
    func takeCopy() -> String? { Self.take(sp_ui_phone_take_copy(raw)) }

    /// The web pane over the Drive's page slot as of the last frame.
    func pane() -> SpPane {
        var out = SpPane()
        sp_ui_pane(raw, &out)
        return out
    }

    func paneDocument() -> String? { Self.take(sp_ui_pane_document(raw)) }

    static func rect(_ rect: SpRect) -> CGRect {
        CGRect(x: CGFloat(rect.x), y: CGFloat(rect.y), width: CGFloat(rect.width), height: CGFloat(rect.height))
    }
}
