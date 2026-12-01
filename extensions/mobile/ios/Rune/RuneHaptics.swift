// The haptic codes the Rust host hands out (extensions/ui/hosts/ios,
// src/haptics.rs), played with UIFeedbackGenerators made on the Rune surface:
// Rune's own haptics (Tx::haptic) and the phone shell's
// (DevicePlatform::haptic) arrive as the same codes.

import UIKit

@MainActor
enum RuneHaptics {
    static let selection: UInt8 = 1
    static let impacts: [UInt8: UIImpactFeedbackGenerator.FeedbackStyle] = [
        10: .light, 11: .medium, 12: .heavy, 13: .soft, 14: .rigid,
    ]
    static let notifications: [UInt8: UINotificationFeedbackGenerator.FeedbackType] = [
        20: .success, 21: .warning, 22: .error,
    ]

    static func play(_ code: UInt8, in view: UIView) {
        if code == selection {
            selectionGenerator(view).selectionChanged()
        } else if let style = impacts[code] {
            impactGenerator(style, view).impactOccurred()
        } else if let outcome = notifications[code] {
            notificationGenerator(view).notificationOccurred(outcome)
        }
    }

    // The generators made on the view, so iOS places the feedback with it,
    // where the system has that (iOS 17.5 and later).
    private static func selectionGenerator(_ view: UIView) -> UISelectionFeedbackGenerator {
        if #available(iOS 17.5, *) { return UISelectionFeedbackGenerator(view: view) }
        return UISelectionFeedbackGenerator()
    }

    private static func impactGenerator(
        _ style: UIImpactFeedbackGenerator.FeedbackStyle,
        _ view: UIView
    ) -> UIImpactFeedbackGenerator {
        if #available(iOS 17.5, *) { return UIImpactFeedbackGenerator(style: style, view: view) }
        return UIImpactFeedbackGenerator(style: style)
    }

    private static func notificationGenerator(_ view: UIView) -> UINotificationFeedbackGenerator {
        if #available(iOS 17.5, *) { return UINotificationFeedbackGenerator(view: view) }
        return UINotificationFeedbackGenerator()
    }
}
