// One view controller whose view's layer is a CAMetalLayer that Rune draws
// into. A CADisplayLink drives frames and pauses when Rune is idle; touches,
// the keyboard's height and motion, the safe area, appearance and reduced
// motion go in (RuneSystem.swift); focus comes out and raises or drops the
// keyboard through RuneTextField.

import QuartzCore
import UIKit

final class RuneSurface: UIView {
    override static var layerClass: AnyClass { CAMetalLayer.self }
    var metalLayer: CAMetalLayer {
        guard let metal = layer as? CAMetalLayer else { preconditionFailure("layerClass is CAMetalLayer") }
        return metal
    }
}

final class RuneViewController: UIViewController {
    let surface = RuneSurface()
    private(set) var host: RuneHost?
    private(set) lazy var accessibility = RuneAccessibility(controller: self)
    private(set) lazy var platform = RunePlatform(controller: self)
    private lazy var pagePane = PagePane(controller: self)
    private var link: CADisplayLink?
    // Why: a host that did not start is not tried again on every layout pass.
    private var startFailed = false
    private var wakeTimer: Timer?
    var inBackground = false
    private var focusGeneration: UInt32?
    private var checkResponder = false
    private var inputSinceRefresh = false
    private var wasAnimating = false
    /// The display link stays awake until then: the end of the keyboard
    /// animation in flight, so Rune draws every frame of it.
    var awakeUntil: CFTimeInterval = 0
    private(set) var lastFrame = SpFrame()

    override var prefersStatusBarHidden: Bool { false }

    /// Follows the window's appearance, which RunePlatform sets to the theme
    /// the phone draws in.
    override var preferredStatusBarStyle: UIStatusBarStyle {
        traitCollection.userInterfaceStyle == .dark ? .lightContent : .darkContent
    }

    override func loadView() {
        surface.isMultipleTouchEnabled = true
        surface.backgroundColor = UIColor(named: "themeBackground") ?? .systemBackground
        view = surface
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        observeSystem()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        let size = surface.bounds.size
        guard size.width > 0, size.height > 0 else { return }
        let screenScale = view.window?.windowScene?.screen.scale ?? 2
        let scale = traitCollection.displayScale > 0 ? traitCollection.displayScale : screenScale
        surface.metalLayer.contentsScale = scale
        if let host {
            host.resize(size, scale: scale)
            noteInput()
        } else if !startFailed {
            start(size: size, scale: scale)
        }
    }

    override func viewSafeAreaInsetsDidChange() {
        super.viewSafeAreaInsetsDidChange()
        host?.setSafeArea(surface.safeAreaInsets)
        noteInput()
    }

    /// The phone app, or the gate spike's view when launched with `-spike`
    /// (the hosted unit tests and the spike's UI test do). The phone is told
    /// the device's system version, name and the app's version, which the
    /// instance lists the device by.
    private static func create() -> RuneHost.Create {
        if ProcessInfo.processInfo.arguments.contains("-spike") {
            return { sp_ui_spike_create($0) }
        }
        let device = UIDevice.current
        let system = device.systemVersion
        let name = device.name
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        return { config in
            let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            let data = support.appendingPathComponent("systemprompt", isDirectory: true)
            try? FileManager.default.createDirectory(at: data, withIntermediateDirectories: true)
            return data.path.withCString { dir in
                system.withCString { osVersion in
                    name.withCString { named in
                        version.withCString { app in
                            var facts = SpPhoneFacts(os_version: osVersion, device_name: named, app_version: app)
                            return sp_ui_phone_create(config, dir, &facts)
                        }
                    }
                }
            }
        }
    }

    private func start(size: CGSize, scale: CGFloat) {
        do {
            host = try RuneHost(
                layer: surface.metalLayer,
                size: size,
                scale: scale,
                dark: traitCollection.userInterfaceStyle == .dark,
                create: Self.create(),
                wake: { [weak self] in self?.wake() }
            )
        } catch {
            startFailed = true
            NSLog("Mobile: the Rune host did not start: %@", "\(error)")
            return
        }
        host?.setReducedMotion(UIAccessibility.isReduceMotionEnabled)
        host?.setSafeArea(surface.safeAreaInsets)
        let link = CADisplayLink(target: self, selector: #selector(tick))
        // Why: a ProMotion screen holds a display link to 60 Hz unless it asks
        // for more (Info.plist's CADisableMinimumFrameDurationOnPhone lets it);
        // Rune's springs and the keyboard follow then draw at the screen's rate.
        link.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 120, preferred: 120)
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

    func pauseFrames() {
        link?.isPaused = true
    }

    @objc private func tick() {
        step()
    }

    /// One frame, then what it says: focus, haptics, URLs, copied text and
    /// the device requests (RunePlatform), the web pane over a document's
    /// page (PagePane), accessibility, and whether the link can sleep.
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
        platform.serve(urls: host.takeURLs(), copied: host.takeCopy())
        pagePane.follow(host)
        let settled = wasAnimating && !frame.animating
        wasAnimating = frame.animating
        // A frame drawn because the runtime woke (data from the instance, not
        // a touch) changes what is on screen too; the link stays awake until
        // the elements are rebuilt from it.
        if frame.drew {
            inputSinceRefresh = true
        }
        if settled || (inputSinceRefresh && accessibility.due()) {
            inputSinceRefresh = false
            accessibility.refresh()
            accessibility.syncFocusedField()
        }
        guard !frame.animating, CACurrentMediaTime() >= awakeUntil else { return }
        link?.isPaused = !inputSinceRefresh
        if frame.wake_after >= 0 {
            wakeTimer?.invalidate()
            let fire: @Sendable (Timer) -> Void = { [weak self] _ in MainActor.assumeIsolated { self?.wake() } }
            wakeTimer = Timer.scheduledTimer(
                withTimeInterval: max(frame.wake_after, 0.001),
                repeats: false,
                block: fire
            )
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
            let touchId = UInt64(UInt(bitPattern: ObjectIdentifier(touch).hashValue))
            host.touch(id: touchId, phase: phase, at: touch.location(in: surface), time: touch.timestamp)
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
}
