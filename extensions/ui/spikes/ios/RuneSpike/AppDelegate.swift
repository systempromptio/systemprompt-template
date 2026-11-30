// The app entry: UIKit only. The scene's one window holds the Rune surface.
//
// Launch argument `-RuneGpuBackend wgpu` draws with wgpu's Metal backend
// instead of Rune's native Metal backend (the default).

import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        let backend = UserDefaults.standard.string(forKey: "RuneGpuBackend") ?? "metal"
        RuneHost.prewarm(metal: backend != "wgpu")
        return true
    }

    func application(
        _ application: UIApplication,
        configurationForConnecting connectingSceneSession: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(name: "Default", sessionRole: connectingSceneSession.role)
        configuration.delegateClass = SceneDelegate.self
        return configuration
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.rootViewController = RuneViewController()
        window.makeKeyAndVisible()
        self.window = window
        if let url = options.urlContexts.first?.url {
            deliver(url)
        }
    }

    // The browser sign-in comes back on the app's scheme
    // (io.systemprompt.mobile:/sign-in?...); the phone shell takes it on
    // its next poll.
    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) {
        contexts.forEach { deliver($0.url) }
    }

    private func deliver(_ url: URL) {
        url.absoluteString.withCString { sp_ui_phone_open_url($0) }
        (window?.rootViewController as? RuneViewController)?.wake()
    }
}

/// Time from process start to the first frame Rune presents, logged once.
enum LaunchClock {
    private(set) static var firstFrameMilliseconds: Double?

    private static func processStart() -> Date? {
        var info = kinfo_proc()
        var size = MemoryLayout<kinfo_proc>.stride
        var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
        guard sysctl(&mib, u_int(mib.count), &info, &size, nil, 0) == 0 else { return nil }
        let start = info.kp_proc.p_un.__p_starttime
        return Date(timeIntervalSince1970: Double(start.tv_sec) + Double(start.tv_usec) / 1_000_000)
    }

    static func firstFrame() {
        guard firstFrameMilliseconds == nil, let start = processStart() else { return }
        let ms = Date().timeIntervalSince(start) * 1000
        firstFrameMilliseconds = ms
        let line = String(format: "RuneSpike: first frame presented %.0f ms after process start", ms)
        NSLog("%@", line)
        FileHandle.standardError.write(Data((line + "\n").utf8))
    }
}

enum RuneHaptics {
    static func play(_ code: UInt8, in view: UIView) {
        switch code {
        case 1:
            UISelectionFeedbackGenerator(view: view).selectionChanged()
        case 10...14:
            let styles: [UIImpactFeedbackGenerator.FeedbackStyle] = [.light, .medium, .heavy, .soft, .rigid]
            UIImpactFeedbackGenerator(style: styles[Int(code - 10)], view: view).impactOccurred()
        case 20...22:
            let outcomes: [UINotificationFeedbackGenerator.FeedbackType] = [.success, .warning, .error]
            UINotificationFeedbackGenerator(view: view).notificationOccurred(outcomes[Int(code - 20)])
        default:
            break
        }
    }
}
