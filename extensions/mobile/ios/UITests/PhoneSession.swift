// Driving the phone app through its accessibility elements, shared by the UI
// tests: a fresh launch (`-reset-state`, so a session the simulator kept from
// an earlier run does not open the app on home), sign-in to an instance with
// a pairing code, the drawer and a destination in it, and screenshots kept
// in the result bundle. Rune keys each element; the key is its identifier.

import XCTest

extension XCTestCase {
    /// The scripted instance the test run started (TEST_RUNNER_MOBILE_INSTANCE).
    var scriptedInstance: String? {
        ProcessInfo.processInfo.environment["MOBILE_INSTANCE"].flatMap { $0.isEmpty ? nil : $0 }
    }

    @MainActor
    func keep(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

    @MainActor
    func keyed(_ app: XCUIApplication, _ key: String) -> XCUIElement {
        app.descendants(matching: .any).matching(identifier: key).firstMatch
    }

    /// The editable element labelled `label`: a UITextInput view carrying
    /// UITextField's traits, which XCUITest types as a text field or view.
    @MainActor
    func editable(_ app: XCUIApplication, _ label: String) -> XCUIElement {
        let editable = NSPredicate(
            format: "label == %@ AND (elementType == %d OR elementType == %d)",
            label,
            XCUIElement.ElementType.textField.rawValue,
            XCUIElement.ElementType.textView.rawValue
        )
        return app.descendants(matching: .any).matching(editable).firstMatch
    }

    /// The app launched as a fresh install. The first launch after an install
    /// compiles Rune's shaders, which the simulator does on the CPU, so the
    /// caller's first wait is long.
    @MainActor
    func launchFresh(_ arguments: [String] = []) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-reset-state"] + arguments
        app.launch()
        return app
    }

    /// Taps a button; a first tap that only dropped the keyboard (the layout
    /// moves under the finger) is followed by a second once the keyboard has
    /// gone and the button is still there after the page had time to move on,
    /// so the second tap races neither the dismissal nor the next page.
    @MainActor
    func press(_ app: XCUIApplication, _ label: String) {
        let button = app.buttons[label].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 15), "no \(label) button:\n\(app.debugDescription)")
        let keyboard = app.keyboards.firstMatch
        let typing = keyboard.exists
        button.tap()
        guard typing, keyboard.waitForNonExistence(timeout: 2) else { return }
        if !button.waitForNonExistence(timeout: 2), button.isHittable {
            button.tap()
        }
    }

    /// A fresh launch signed in to `instance` with the pairing `code`, on
    /// home. A code redeems once per instance run.
    @MainActor
    func launchSignedIn(_ instance: String, code: String, shots prefix: String) -> XCUIApplication {
        let app = launchFresh()
        let address = editable(app, "Instance address")
        XCTAssertTrue(address.waitForExistence(timeout: 90), "no instance address field:\n\(app.debugDescription)")
        address.tap()
        address.typeText(instance)
        press(app, "Continue")
        press(app, "Use a pairing code")
        let field = editable(app, "Pairing code")
        XCTAssertTrue(field.waitForExistence(timeout: 15), "no pairing code field:\n\(app.debugDescription)")
        field.tap()
        field.typeText(code)
        press(app, "Sign in")
        if app.buttons["Trust"].firstMatch.waitForExistence(timeout: 10) {
            press(app, "Trust")
        }
        let toggle = keyed(app, "toggle-drawer")
        XCTAssertTrue(toggle.waitForExistence(timeout: 60), "not signed in with \(code):\n\(app.debugDescription)")
        keep("\(prefix)-home")
        return app
    }

    /// Opens the drawer and chooses the destination keyed `key`; false when
    /// the drawer has no such destination.
    @MainActor
    func open(_ app: XCUIApplication, destination key: String) -> Bool {
        let toggle = keyed(app, "toggle-drawer")
        XCTAssertTrue(toggle.waitForExistence(timeout: 15), "no drawer toggle:\n\(app.debugDescription)")
        toggle.tap()
        let row = keyed(app, key)
        guard row.waitForExistence(timeout: 10) else { return false }
        sleep(1)
        row.tap()
        return true
    }

    /// Waits for the page heading to read `title`.
    @MainActor
    func waitForPage(_ app: XCUIApplication, _ title: String) {
        let heading = app.descendants(matching: .any)
            .matching(NSPredicate(format: "identifier == 'page-title' AND label == %@", title))
            .firstMatch
        XCTAssertTrue(heading.waitForExistence(timeout: 20), "no \(title) page:\n\(app.debugDescription)")
    }
}
