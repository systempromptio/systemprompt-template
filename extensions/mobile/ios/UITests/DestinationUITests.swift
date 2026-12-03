// One test per destination of the phone's drawer against the scripted
// instance the test run starts (TEST_RUNNER_MOBILE_INSTANCE, serving
// extensions/mobile/shared/phone-script.json): a fresh install signs in with
// a pairing code of its own (each redeems once per instance run), opens the
// destination from the drawer and keeps a screenshot. Approvals also allows
// the scripted request. A destination the instance does not admit is not in
// the drawer, and its test is skipped: phone-script.json's member policy
// turns documents off, and an older phone has no Schedules.

import XCTest

final class DestinationUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    private func signedIn(_ code: String, _ name: String) throws -> XCUIApplication {
        guard let instance = scriptedInstance else {
            throw XCTSkip("MOBILE_INSTANCE names no scripted instance")
        }
        return launchSignedIn(instance, code: code, shots: name)
    }

    @MainActor
    private func visit(_ code: String, key: String, title: String, admitted: Bool = true) throws {
        let app = try signedIn(code, title.lowercased())
        guard open(app, destination: key) else {
            keep("\(title.lowercased())-drawer")
            if !admitted {
                throw XCTSkip("the instance does not admit \(title), so the drawer has no \(key)")
            }
            XCTFail("no \(key) in the drawer:\n\(app.debugDescription)")
            return
        }
        waitForPage(app, title)
        sleep(2)
        keep("\(title.lowercased())-page")
    }

    @MainActor
    func testApprovalsAllowsTheScriptedRequest() throws {
        let app = try signedIn("PAIR-SHELL-10", "approvals")
        XCTAssertTrue(open(app, destination: "nav-approvals"), "no approvals in the drawer:\n\(app.debugDescription)")
        waitForPage(app, "Approvals")
        let request = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS 'Edit README.md'"))
            .firstMatch
        XCTAssertTrue(request.waitForExistence(timeout: 20), "no scripted request:\n\(app.debugDescription)")
        keep("approvals-page")
        let allow = app.buttons["Allow"].firstMatch
        if !allow.waitForExistence(timeout: 3) {
            request.tap()
            waitForPage(app, "Request")
        }
        keep("approvals-request")
        press(app, "Allow")
        let gone = NSPredicate(format: "exists == false")
        let decided = XCTWaiter.wait(for: [XCTNSPredicateExpectation(predicate: gone, object: allow)], timeout: 20)
        keep("approvals-allowed")
        XCTAssertEqual(decided, .completed, "the request was not allowed:\n\(app.debugDescription)")
    }

    @MainActor
    func testRuns() throws {
        try visit("PAIR-SHELL-11", key: "nav-runs", title: "Runs")
    }

    @MainActor
    func testInbox() throws {
        try visit("PAIR-SHELL-12", key: "nav-inbox", title: "Inbox")
    }

    @MainActor
    func testDocuments() throws {
        try visit("PAIR-SHELL-13", key: "nav-documents", title: "Documents", admitted: false)
    }

    /// Settings, its Appearance page, then each appearance: the status bar
    /// follows the theme the phone draws in, whatever the system's appearance
    /// is. The choices sit on the Appearance page, not on the list of pages.
    @MainActor
    func testPreferences() throws {
        try visit("PAIR-SHELL-14", key: "nav-preferences", title: "Settings")
        let app = XCUIApplication()
        let appearance = keyed(app, "section-appearance")
        XCTAssertTrue(appearance.waitForExistence(timeout: 15), "no Appearance row:\n\(app.debugDescription)")
        appearance.tap()
        waitForPage(app, "Appearance")
        for theme in ["Light", "Dark", "System"] {
            press(app, theme)
            sleep(2)
            keep("settings-\(theme.lowercased())")
        }
    }

    @MainActor
    func testSchedules() throws {
        try visit("PAIR-SHELL-15", key: "nav-schedules", title: "Schedules", admitted: false)
    }
}
