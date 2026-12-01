// Push on iOS: whether the app may post notifications reaches the phone at
// launch, on return to the foreground and after the phone asks; the device
// token APNs issues reaches it (and through it the instance's push
// registration) as lowercase hexadecimal. The instance sends a background
// push carrying only `notification_id` and `category`; the app shows its own
// line for the category, and a tap on it opens the route it names in the
// phone (`approvals`, or `inbox/notification/<id>`).

import UIKit
import UserNotifications

private func authorization() async -> UNAuthorizationStatus {
    await UNUserNotificationCenter.current().notificationSettings().authorizationStatus
}

@MainActor
enum PushRegistration {
    /// Registers for remote notifications; the phone asks once the app may
    /// post them, and a background push needs no permission at all.
    static func registerForToken() {
        UIApplication.shared.registerForRemoteNotifications()
    }

    /// Asks once whether the app may post notifications, then reports it.
    static func askPermission() {
        Task {
            do {
                _ = try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .badge, .sound])
            } catch {
                NSLog("Mobile: notification permission was not asked: %@", "\(error)")
            }
            await reportPermission()
        }
    }

    /// Tells the phone whether the app may post notifications now.
    static func reportPermission() async {
        let code: UInt8 =
            switch await authorization() {
            case .authorized, .provisional, .ephemeral: 0
            case .notDetermined: 1
            default: 2
            }
        sp_ui_phone_push_permission(code)
        PhoneShell.wake()
    }

    static func openSettings() {
        if let url = URL(string: UIApplication.openNotificationSettingsURLString) {
            UIApplication.shared.open(url)
        }
    }
}

@MainActor
enum PhoneShell {
    static var controller: RuneViewController? {
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            for window in scene.windows {
                if let controller = window.rootViewController as? RuneViewController {
                    return controller
                }
            }
        }
        return nil
    }

    static func wake() {
        controller?.wake()
    }

    /// The route a tapped notification names: its own `route` when it
    /// carries one, else Approvals for an approval and the notification in
    /// the inbox for anything else.
    static func notificationOpened(route: String?, id: String, category: String) {
        let named =
            route
            ?? (category == "approval" ? "approvals" : (id.isEmpty ? "inbox" : "inbox/notification/\(id)"))
        named.withCString { sp_ui_phone_open_route($0) }
        wake()
    }
}

extension AppDelegate: UNUserNotificationCenterDelegate {
    func application(_ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken deviceToken: Data) {
        let hex = deviceToken.map { String(format: "%02x", $0) }.joined()
        hex.withCString { sp_ui_phone_push_token($0) }
        PhoneShell.wake()
    }

    func application(_ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: any Error) {
        NSLog("Mobile: no push token: %@", "\(error)")
    }

    func application(
        _ application: UIApplication,
        didReceiveRemoteNotification userInfo: [AnyHashable: Any],
        fetchCompletionHandler completionHandler: @escaping (UIBackgroundFetchResult) -> Void
    ) {
        let id = userInfo["notification_id"] as? String ?? ""
        let category = userInfo["category"] as? String ?? "notification"
        let content = UNMutableNotificationContent()
        content.title = category == "approval" ? "An approval is waiting" : "Something new in your inbox"
        content.userInfo = ["notification_id": id, "category": category]
        content.sound = .default
        let identifier = id.isEmpty ? UUID().uuidString : id
        let line = UNNotificationRequest(identifier: identifier, content: content, trigger: nil)
        UNUserNotificationCenter.current().add(line) { error in
            if let error { NSLog("Mobile: the notification line was not shown: %@", "\(error)") }
        }
        PhoneShell.wake()
        completionHandler(.newData)
    }

    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }

    nonisolated func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        didReceive response: UNNotificationResponse
    ) async {
        let info = response.notification.request.content.userInfo
        let route = info["route"] as? String
        let id = info["notification_id"] as? String ?? ""
        let category = info["category"] as? String ?? "notification"
        await PhoneShell.notificationOpened(route: route, id: id, category: category)
    }
}
