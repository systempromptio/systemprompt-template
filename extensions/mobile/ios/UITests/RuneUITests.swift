// The gate spike's end-to-end check, through the accessibility elements only
// (the app launched with `-spike`): the field and the button are found as
// XCUITest finds any app's, by their accessibility label, at launch; the field
// is tapped, the keyboard comes up without covering it, text is typed, the
// button tapped, and the echo line's element reads what was typed. Then the
// phone app against a running instance, when one is named. Screenshots are
// kept in the result bundle.

import XCTest

final class RuneUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func keep(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

    @MainActor
    func testFieldAndButtonThroughAccessibility() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-spike"]
        app.launch()

        // The field's element is a UITextInput view carrying UITextField's
        // traits; XCUITest types it as a text field or a text view.
        let editable = NSPredicate(
            format: "label == 'Note' AND (elementType == %d OR elementType == %d)",
            XCUIElement.ElementType.textField.rawValue,
            XCUIElement.ElementType.textView.rawValue
        )
        let field = app.descendants(matching: .any).matching(editable).firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 30), "no Note field at launch:\n\(app.debugDescription)")
        let button = app.buttons["Send"]
        XCTAssertTrue(button.exists, "no Send button at launch:\n\(app.debugDescription)")
        XCTAssertTrue(app.staticTexts["Typed:  | Sent 0 times"].exists, app.debugDescription)
        XCTAssertTrue(app.otherElements["Enterprise Demo"].exists, "the heading:\n\(app.debugDescription)")
        keep("1-launch")

        field.tap()
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.waitForExistence(timeout: 15), "no keyboard after the tap:\n\(app.debugDescription)")
        field.typeText("12345")
        // The software keyboard on screen (its element exists while it is
        // still below the window, and stays there until the first key when
        // the Simulator has a hardware keyboard connected), and the field and
        // the button above it.
        let clear = NSPredicate { _, _ in
            let top = keyboard.frame.minY
            return top < app.frame.maxY && field.frame.maxY <= top && button.frame.maxY <= top
        }
        let moved = XCTWaiter.wait(for: [XCTNSPredicateExpectation(predicate: clear, object: nil)], timeout: 10)
        XCTAssertEqual(
            moved,
            .completed,
            "field \(field.frame), button \(button.frame), keyboard \(keyboard.frame):\n\(app.debugDescription)"
        )
        keep("2-keyboard")

        button.tap()
        let echo = app.staticTexts["Typed: 12345 | Sent 1 times"]
        XCTAssertTrue(echo.waitForExistence(timeout: 15), app.debugDescription)
        XCTAssertEqual(field.value as? String, "12345")
        keep("3-typed-and-sent")
    }
    /// The phone app against a running instance, from the address step to
    /// what the instance offers next. Runs only when TEST_RUNNER_SP_INSTANCE
    /// names the instance (xcodebuild hands TEST_RUNNER_* to the runner).
    @MainActor
    func testPhoneSignInStartsAgainstAnInstance() throws {
        guard let instance = ProcessInfo.processInfo.environment["SP_INSTANCE"] else {
            throw XCTSkip("SP_INSTANCE names no instance")
        }
        let app = XCUIApplication()
        app.launch()
        let editable = NSPredicate(
            format: "label == 'Instance address' AND (elementType == %d OR elementType == %d)",
            XCUIElement.ElementType.textField.rawValue,
            XCUIElement.ElementType.textView.rawValue
        )
        let field = app.descendants(matching: .any).matching(editable).firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 30), "no instance address field")
        keep("phone-1-address")
        field.tap()
        field.typeText(instance)
        keep("phone-2-typed")
        press(app, "Continue")
        sleep(4)
        keep("phone-3-options")
        guard let code = ProcessInfo.processInfo.environment["SP_PAIRING"] else {
            print("PHONE-TREE-BEGIN\n\(app.debugDescription)\nPHONE-TREE-END")
            return
        }
        press(app, "Use a pairing code")
        let codeEditable = NSPredicate(
            format: "label == 'Pairing code' AND (elementType == %d OR elementType == %d)",
            XCUIElement.ElementType.textField.rawValue,
            XCUIElement.ElementType.textView.rawValue
        )
        let codeField = app.descendants(matching: .any).matching(codeEditable).firstMatch
        XCTAssertTrue(codeField.waitForExistence(timeout: 15), "no pairing code field")
        codeField.tap()
        codeField.typeText(code)
        keep("phone-4-code")
        press(app, "Sign in")
        sleep(6)
        keep("phone-5-after-code")
        if app.buttons["Trust"].firstMatch.waitForExistence(timeout: 10) {
            press(app, "Trust")
            sleep(10)
        }
        keep("phone-6-signed-in")
        print("PHONE-TREE-BEGIN\n\(app.debugDescription)\nPHONE-TREE-END")
        if ProcessInfo.processInfo.environment["SP_CHAT"] != nil {
            chatFromHome(app)
        }
    }

    /// From home: a message in the composer, sent, and the agent's reply in
    /// the chat screen. The question's answer appears nowhere in it, so a
    /// line that reads it is the agent's. Runs when TEST_RUNNER_SP_CHAT is set.
    @MainActor
    private func chatFromHome(_ app: XCUIApplication) {
        let editable = NSPredicate(
            format: "label == 'Message' AND (elementType == %d OR elementType == %d)",
            XCUIElement.ElementType.textField.rawValue,
            XCUIElement.ElementType.textView.rawValue
        )
        let composer = app.descendants(matching: .any).matching(editable).firstMatch
        XCTAssertTrue(composer.waitForExistence(timeout: 30), "no composer on home:\n\(app.debugDescription)")
        keep("chat-1-home")
        composer.tap()
        composer.typeText("What is 17 plus 25? Reply with only the number.")
        keep("chat-2-typed")
        press(app, "Send")
        sleep(2)
        keep("chat-3-sent")
        let reply = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS '42' AND NOT (label BEGINSWITH 'You')"))
            .firstMatch
        let arrived = reply.waitForExistence(timeout: 180)
        keep("chat-4-reply")
        print("CHAT-TREE-BEGIN\n\(app.debugDescription)\nCHAT-TREE-END")
        XCTAssertTrue(arrived, "no reply from the agent:\n\(app.debugDescription)")
    }

    /// Taps a button; a first tap that only dropped the keyboard (the
    /// layout moves under the finger) is followed by a second.
    @MainActor
    private func press(_ app: XCUIApplication, _ label: String) {
        let button = app.buttons[label].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 15), "no \(label) button")
        let typing = app.keyboards.firstMatch.exists
        button.tap()
        sleep(1)
        if typing && !app.keyboards.firstMatch.exists && button.exists && button.isHittable {
            button.tap()
        }
    }
}
