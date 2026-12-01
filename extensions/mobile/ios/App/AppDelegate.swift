// The app entry: UIKit only. The scene's one window holds the Rune surface,
// which draws every screen of the phone app (extensions/ui/crates/ui-phone,
// mounted through the Rust host extensions/ui/hosts/ios).
//
// Launch arguments: `-spike` mounts the gate spike's view in place of the
// phone (the hosted unit tests and one UI test use it); `-RuneGpuBackend wgpu`
// draws with wgpu's Metal backend instead of Rune's native Metal backend;
// `-reset-state` forgets the saved session first (LaunchReset.swift, the UI
// tests only).

import UIKit
import UserNotifications

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        LaunchReset.applyIfAsked()
        UNUserNotificationCenter.current().delegate = self
        Task { await PushRegistration.reportPermission() }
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
