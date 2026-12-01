import XCTest

/// The app at launch, through its accessibility elements only: a fresh
/// install (`-reset-state`, PhoneSession.swift) opens on the phone's sign-in,
/// whose heading Rune keys `signin-heading` (extensions/ui/crates/ui-phone,
/// view/signin). The first launch after an install compiles Rune's shaders,
/// which the simulator does on the CPU, so the wait is long.
final class LaunchUITests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testLaunchShowsThePhoneSignIn() {
        let app = launchFresh()
        let heading = keyed(app, "signin-heading")
        XCTAssertTrue(heading.waitForExistence(timeout: 90), "no sign-in heading at launch:\n\(app.debugDescription)")
        XCTAssertFalse(heading.label.isEmpty, "the heading has no label")
        keep("launch-sign-in")
    }
}
