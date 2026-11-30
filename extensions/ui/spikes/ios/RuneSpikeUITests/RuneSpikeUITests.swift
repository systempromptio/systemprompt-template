// The gate's end-to-end check, through the accessibility elements only: the
// field and the button are found as XCUITest finds any app's, by their
// accessibility label, at launch; the field is tapped, the keyboard comes up
// without covering it, text is typed, the button tapped, and the echo line's
// element reads what was typed. Screenshots are kept in the result bundle.

import XCTest

final class RuneSpikeUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private func keep(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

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
        let clear = NSPredicate { _, _ in
            field.frame.maxY <= keyboard.frame.minY && button.frame.maxY <= keyboard.frame.minY
        }
        wait(for: [XCTNSPredicateExpectation(predicate: clear, object: nil)], timeout: 10)
        keep("2-keyboard")

        field.typeText("hello")
        button.tap()
        let echo = app.staticTexts["Typed: hello | Sent 1 times"]
        XCTAssertTrue(echo.waitForExistence(timeout: 15), app.debugDescription)
        XCTAssertEqual(field.value as? String, "hello")
        keep("3-typed-and-sent")
    }
    /// The phone app against a running instance, from the address step to
    /// what the instance offers next. Runs only when TEST_RUNNER_SP_INSTANCE
    /// names the instance (xcodebuild hands TEST_RUNNER_* to the runner).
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
    }

    /// Taps a button; a first tap that only dropped the keyboard (the
    /// layout moves under the finger) is followed by a second.
    private func press(_ app: XCUIApplication, _ label: String) {
        let button = app.buttons[label].firstMatch
        XCTAssertTrue(button.waitForExistence(timeout: 15), "no \(label) button")
        let typing = app.keyboards.count > 0
        button.tap()
        sleep(1)
        if typing && app.keyboards.count == 0 && button.exists && button.isHittable {
            button.tap()
        }
    }
}
