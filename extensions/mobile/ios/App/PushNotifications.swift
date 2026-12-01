// Push on iOS: the device token APNs issues reaches the phone (and through it
// the instance's push registration) as lowercase hexadecimal. The instance
// sends a background push carrying only `notification_id` and `category`;
// the app shows its own line for the category, and a tap on it opens the
// matching destination in the phone.

import UIKit
import UserNotifications

@MainActor
enum PushRegistration {
    /// Registers for remote notifications, which a background push needs
    /// without any permission, and asks once to show the app's own lines.
    static func request() {
        UIApplication.shared.registerForRemoteNotifications()
        Task {
            do {
                _ = try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .badge, .sound])
            } catch {
                NSLog("Mobile: notification permission was not asked: %@", "\(error)")
            }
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

    static func notificationOpened(id: String, category: String) {
        id.withCString { id in
            category.withCString { sp_ui_phone_notification_opened(id, $0) }
        }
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
        let id = info["notification_id"] as? String ?? ""
        let category = info["category"] as? String ?? "notification"
        await PhoneShell.notificationOpened(id: id, category: category)
    }
}
