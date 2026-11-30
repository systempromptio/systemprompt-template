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
}
