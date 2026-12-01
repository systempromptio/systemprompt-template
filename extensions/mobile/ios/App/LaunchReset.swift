// `-reset-state`, passed by the UI tests and never by a normal launch: before
// the phone mounts, the app forgets everything it kept, so it opens on
// sign-in as a fresh install does. The Keychain outlives a reinstall on the
// simulator, so every generic password item of the app goes (the mobile
// core's credential per instance and its install id), with the phone shell's
// device.json and the core's container directory, install marker included.

import Foundation
import Security

enum LaunchReset {
    static let argument = "-reset-state"

    static func applyIfAsked() {
        guard ProcessInfo.processInfo.arguments.contains(argument) else { return }
        let items: [String: Any] = [kSecClass as String: kSecClassGenericPassword]
        let status = SecItemDelete(items as CFDictionary)
        if status != errSecSuccess && status != errSecItemNotFound {
            NSLog("Mobile: -reset-state could not clear the Keychain (status %d)", status)
        }
        let files = FileManager.default
        let support = files.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        let kept = ["systemprompt", Bundle.main.bundleIdentifier ?? "io.systemprompt.mobile"]
        for name in kept {
            let directory = support.appendingPathComponent(name, isDirectory: true)
            if files.fileExists(atPath: directory.path) {
                do {
                    try files.removeItem(at: directory)
                } catch {
                    NSLog("Mobile: -reset-state could not remove %@: %@", directory.path, "\(error)")
                }
            }
        }
    }
}
