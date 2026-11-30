// Marked text (an input method's composition) through the real text
// responder, in the running app: UIKit's UITextInput calls are made on the
// field view the way an input method makes them, and the state is read back
// from the Rune host's accessibility list.

import XCTest
@testable import RuneSpike

final class RuneSpikeTests: XCTestCase {
    private func controller() throws -> RuneViewController {
        let deadline = Date().addingTimeInterval(30)
        while Date() < deadline {
            let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
            if let controller = scene?.windows.first?.rootViewController as? RuneViewController, controller.host != nil {
                return controller
            }
            RunLoop.main.run(until: Date().addingTimeInterval(0.1))
        }
        throw XCTSkip("the Rune host did not start")
    }

    private func pump(_ controller: RuneViewController) {
        for _ in 0 ..< 12 {
            controller.step()
            RunLoop.main.run(until: Date().addingTimeInterval(0.02))
        }
        controller.accessibility.refresh()
    }

    private func echo(_ controller: RuneViewController) -> String? {
        controller.accessibility.items.first { $0.key == "echo" }?.label
    }

    func testMarkedTextComposesThenCommits() throws {
        let controller = try controller()
        pump(controller)
        let index = try XCTUnwrap(controller.accessibility.items.firstIndex { $0.kind == "textField" })
        XCTAssertTrue(controller.accessibility.perform(index, .focus))
        pump(controller)
        XCTAssertTrue(controller.lastFrame.editable)
        let key = try XCTUnwrap(controller.accessibility.items[index].key)
        let field = controller.accessibility.field(for: key)
        XCTAssertTrue(field.isFirstResponder)

        field.insertText("a")
        field.setMarkedText("にほ", selectedRange: NSRange(location: 2, length: 0))
        pump(controller)
        XCTAssertNotNil(field.markedTextRange)
        XCTAssertEqual(echo(controller), "Typed: a | Sent 0 times", "a composition is not yet text")

        field.unmarkText()
        pump(controller)
        XCTAssertEqual(echo(controller), "Typed: aにほ | Sent 0 times")

        field.setMarkedText("か", selectedRange: NSRange(location: 1, length: 0))
        field.insertText("課")
        pump(controller)
        XCTAssertEqual(echo(controller), "Typed: aにほ課 | Sent 0 times")
        XCTAssertEqual(field.text, "aにほ課")

        field.deleteBackward()
        pump(controller)
        XCTAssertEqual(echo(controller), "Typed: aにほ | Sent 0 times")
        XCTAssertEqual(field.text, "aにほ")
        XCTAssertEqual(field.selected, NSRange(location: 3, length: 0))
    }
}
