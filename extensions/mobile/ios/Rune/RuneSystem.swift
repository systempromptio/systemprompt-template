// What the system tells the Rune surface between frames: the keyboard's
// height and motion, appearance (with the status bar following it), reduced
// motion, text size, and going to and from the background.

import QuartzCore
import UIKit

extension RuneViewController {
    func observeSystem() {
        let center = NotificationCenter.default
        let observed: [(Selector, Notification.Name)] = [
            (#selector(keyboardWillChange(_:)), UIResponder.keyboardWillChangeFrameNotification),
            (#selector(keyboardWillHide(_:)), UIResponder.keyboardWillHideNotification),
            (#selector(reduceMotionChanged), UIAccessibility.reduceMotionStatusDidChangeNotification),
            (#selector(wake), UIContentSizeCategory.didChangeNotification),
            (#selector(didEnterBackground), UIApplication.didEnterBackgroundNotification),
            (#selector(willEnterForeground), UIApplication.willEnterForegroundNotification),
        ]
        for (selector, name) in observed {
            center.addObserver(self, selector: selector, name: name, object: nil)
        }
        registerForTraitChanges([UITraitUserInterfaceStyle.self]) { (controller: RuneViewController, _) in
            controller.host?.setDark(controller.traitCollection.userInterfaceStyle == .dark)
            controller.setNeedsStatusBarAppearanceUpdate()
            controller.wake()
        }
    }

    @objc private func keyboardWillChange(_ note: Notification) {
        guard let info = note.userInfo,
            let end = (info[UIResponder.keyboardFrameEndUserInfoKey] as? NSValue)?.cgRectValue,
            let screen = surface.window?.windowScene?.screen
        else { return }
        let local = surface.convert(end, from: screen.coordinateSpace)
        followKeyboard(inset: max(0, surface.bounds.maxY - local.minY), info)
    }

    @objc private func keyboardWillHide(_ note: Notification) {
        followKeyboard(inset: 0, note.userInfo ?? [:])
    }

    /// The keyboard's new inset with the duration and curve of the keyboard's
    /// own animation: the motion goes to the host first, then the inset is set
    /// inside a UIView animation of that duration and curve, and the display
    /// link stays awake until it ends, so Rune draws every frame of it.
    private func followKeyboard(inset: CGFloat, _ info: [AnyHashable: Any]) {
        let duration = (info[UIResponder.keyboardAnimationDurationUserInfoKey] as? NSNumber)?.doubleValue ?? 0
        // Why: UIKit's easeInOut, raw value 0, is the curve when the
        // notification names none.
        let curve = (info[UIResponder.keyboardAnimationCurveUserInfoKey] as? NSNumber)?.intValue ?? 0
        host?.setKeyboardMotion(duration: duration, curve: curve)
        awakeUntil = max(awakeUntil, CACurrentMediaTime() + duration)
        // Why: UIKit takes a curve as AnimationOptions with the curve's raw
        // value shifted into bits 16 and up, the keyboard's private curve (7)
        // included.
        let options = UIView.AnimationOptions(rawValue: UInt(max(curve, 0)) << 16).union(.beginFromCurrentState)
        UIView.animate(withDuration: duration, delay: 0, options: options) {
            self.host?.setKeyboardInset(inset)
            self.noteInput()
            self.surface.layoutIfNeeded()
        }
    }

    @objc private func reduceMotionChanged() {
        host?.setReducedMotion(UIAccessibility.isReduceMotionEnabled)
        noteInput()
    }

    @objc private func didEnterBackground() {
        inBackground = true
        host?.setPresence(foreground: false)
        pauseFrames()
    }

    @objc private func willEnterForeground() {
        inBackground = false
        host?.setPresence(foreground: true)
        Task { await PushRegistration.reportPermission() }
        noteInput()
    }
}
