// One view controller whose view's layer is a CAMetalLayer that Rune draws
// into. A CADisplayLink drives frames and pauses when Rune is idle; touches,
// the keyboard's height, the safe area, appearance and reduced motion go in;
// focus comes out and raises or drops the keyboard through RuneTextField.

import QuartzCore
import UIKit

final class RuneSurface: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    var metalLayer: CAMetalLayer { layer as! CAMetalLayer }
}

final class RuneViewController: UIViewController {
    let surface = RuneSurface()
    private(set) var host: RuneHost?
    private(set) lazy var accessibility = RuneAccessibility(controller: self)
    private var link: CADisplayLink?
    private var wakeTimer: Timer?
    private var inBackground = false
    private var focusGeneration: UInt32?
    private var checkResponder = false
    private var inputSinceRefresh = false
    private var wasAnimating = false
    private(set) var lastFrame = SpFrame()

    override func loadView() {
        surface.isMultipleTouchEnabled = true
        surface.backgroundColor = .systemBackground
        view = surface
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(keyboardWillChange(_:)), name: UIResponder.keyboardWillChangeFrameNotification, object: nil)
        center.addObserver(self, selector: #selector(keyboardWillHide(_:)), name: UIResponder.keyboardWillHideNotification, object: nil)
        center.addObserver(self, selector: #selector(reduceMotionChanged), name: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil)
        center.addObserver(self, selector: #selector(wake), name: UIContentSizeCategory.didChangeNotification, object: nil)
        center.addObserver(self, selector: #selector(didEnterBackground), name: UIApplication.didEnterBackgroundNotification, object: nil)
        center.addObserver(self, selector: #selector(willEnterForeground), name: UIApplication.willEnterForegroundNotification, object: nil)
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (controller: RuneViewController, _) in
            controller.host?.setDark(controller.traitCollection.userInterfaceStyle == .dark)
            controller.wake()
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let size = surface.bounds.size
        guard size.width > 0, size.height > 0 else { return }
        let scale = traitCollection.displayScale > 0 ? traitCollection.displayScale : UIScreen.main.scale
        surface.metalLayer.contentsScale = scale
        if let host {
            host.resize(size, scale: scale)
            noteInput()
        } else {
            start(size: size, scale: scale)
        }
    }

    override func viewSafeAreaInsetsDidChange() {
        super.viewSafeAreaInsetsDidChange()
        host?.setSafeArea(surface.safeAreaInsets)
        noteInput()
    }

    /// The phone app, or the gate spike's view when launched with `-spike`
    /// (the UI tests do).
    private static let create: RuneHost.Create = { config in
        if ProcessInfo.processInfo.arguments.contains("-spike") {
            return sp_ui_spike_create(config)
        }
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let data = support.appendingPathComponent("systemprompt", isDirectory: true)
        try? FileManager.default.createDirectory(at: data, withIntermediateDirectories: true)
        return data.path.withCString { sp_ui_phone_create(config, $0) }
    }

    private func start(size: CGSize, scale: CGFloat) {
        do {
            host = try RuneHost(
                layer: surface.metalLayer,
                size: size,
                scale: scale,
                dark: traitCollection.userInterfaceStyle == .dark,
                create: Self.create,
                wake: { [weak self] in self?.wake() }
            )
        } catch {
            NSLog("RuneSpike: the Rune host did not start: %@", "\(error)")
            return
        }
        host?.setReducedMotion(UIAccessibility.isReduceMotionEnabled)
        host?.setSafeArea(surface.safeAreaInsets)
        let link = CADisplayLink(target: self, selector: #selector(tick))
        link.add(to: .main, forMode: .common)
        self.link = link
        step()
        accessibility.refresh()
        UIAccessibility.post(notification: .screenChanged, argument: nil)
    }

    @objc func wake() {
        wakeTimer?.invalidate()
        wakeTimer = nil
        if !inBackground {
            link?.isPaused = false
        }
    }

    /// Something reached the runtime: draw, and rebuild the accessibility
    /// elements and the text mirror after the frame that applies it.
    func noteInput() {
        inputSinceRefresh = true
        wake()
    }

    @objc private func tick() {
        step()
    }

    /// One frame, then what it says: focus, haptics, URLs, accessibility, and
    /// whether the link can sleep.
    func step() {
        guard let host else { return }
        let frame = host.frame()
        lastFrame = frame
        if frame.drew {
            LaunchClock.firstFrame()
        }
        followFocus(frame)
        for code in host.takeHaptics() {
            RuneHaptics.play(code, in: surface)
        }
        for url in host.takeURLs() {
            if let url = URL(string: url) {
                UIApplication.shared.open(url)
            }
        }
        let settled = wasAnimating && !frame.animating
        wasAnimating = frame.animating
        if settled || (inputSinceRefresh && accessibility.due()) {
            inputSinceRefresh = false
            accessibility.refresh()
            accessibility.syncFocusedField()
        }
        guard !frame.animating else { return }
        link?.isPaused = !inputSinceRefresh
        if frame.wake_after >= 0 {
            wakeTimer?.invalidate()
            wakeTimer = Timer.scheduledTimer(withTimeInterval: max(frame.wake_after, 0.001), repeats: false) { [weak self] _ in
                self?.wake()
            }
        }
    }

    private func followFocus(_ frame: SpFrame) {
        guard frame.focus_generation != focusGeneration || checkResponder else { return }
        focusGeneration = frame.focus_generation
        checkResponder = false
        guard frame.editable, let key = host?.focusKey() else {
            accessibility.resignFields()
            return
        }
        let field = accessibility.field(for: key)
        field.configure(secure: frame.secure, multiline: frame.multiline, search: frame.search)
        if let rects = host?.focusRects(), rects.field.width > 0 {
            field.frame = rects.field
        }
        if !field.isFirstResponder {
            field.syncFromHost()
            _ = field.becomeFirstResponder()
        }
    }

    private func forward(_ touches: Set<UITouch>, phase: UInt8) {
        guard let host else { return }
        for touch in touches {
            let id = UInt64(UInt(bitPattern: ObjectIdentifier(touch).hashValue))
            host.touch(id: id, phase: phase, at: touch.location(in: surface), time: touch.timestamp)
        }
        noteInput()
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) { forward(touches, phase: 0) }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) { forward(touches, phase: 1) }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        checkResponder = true
        forward(touches, phase: 2)
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) { forward(touches, phase: 3) }

    @objc private func keyboardWillChange(_ note: Notification) {
        guard let end = (note.userInfo?[UIResponder.keyboardFrameEndUserInfoKey] as? NSValue)?.cgRectValue,
              let screen = surface.window?.windowScene?.screen else { return }
        let local = surface.convert(end, from: screen.coordinateSpace)
        host?.setKeyboardInset(max(0, surface.bounds.maxY - local.minY))
        noteInput()
    }

    @objc private func keyboardWillHide(_ note: Notification) {
        host?.setKeyboardInset(0)
        noteInput()
    }

    @objc private func reduceMotionChanged() {
        host?.setReducedMotion(UIAccessibility.isReduceMotionEnabled)
        noteInput()
    }

    @objc private func didEnterBackground() {
        inBackground = true
        link?.isPaused = true
    }

    @objc private func willEnterForeground() {
        inBackground = false
        noteInput()
    }
}
