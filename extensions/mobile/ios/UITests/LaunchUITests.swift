import XCTest

/// The app at launch, through its accessibility elements only: a fresh
/// install opens on the phone's sign-in, whose heading Rune keys
/// `signin-heading` (extensions/ui/crates/ui-phone, view/signin.rs). The
/// first launch after an install compiles Rune's shaders, which the simulator
/// does on the CPU, so the wait is long.
final class LaunchUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testLaunchShowsThePhoneSignIn() {
        let app = XCUIApplication()
        app.launch()
        let heading = app.descendants(matching: .any).matching(identifier: "signin-heading").firstMatch
        XCTAssertTrue(heading.waitForExistence(timeout: 90), "no sign-in heading at launch:\n\(app.debugDescription)")
        XCTAssertFalse(heading.label.isEmpty, "the heading has no label")
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = "launch-sign-in"
        shot.lifetime = .keepAlways
        add(shot)
    }
}
