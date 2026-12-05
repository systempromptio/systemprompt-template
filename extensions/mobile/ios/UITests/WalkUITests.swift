// A walk over every page the signed-in phone offers, keeping a screenshot of
// each: home (and its composer focused), the drawer (and its search), each
// destination's root, a conversation and the first row of each destination's
// list opened, and each Settings section. Runs only when TEST_RUNNER_SP_WALK
// is set, against whatever instance the simulator's app is already signed in
// to (no `-reset-state`), so it shows a real instance's own data.

import XCTest

final class WalkUITests: XCTestCase {
    /// Home is the new chat: the drawer's first row, and where a launch lands.
    private static let home = "new-chat"

    private static let destinations = [
        "nav-inbox", "nav-approvals", "nav-runs", "nav-schedules",
        "nav-governance", "nav-brain", "nav-documents", "nav-remote",
        "nav-preferences",
    ]

    override func setUp() {
        continueAfterFailure = true
    }

    @MainActor
    private func identifiers(_ app: XCUIApplication, prefix: String) -> [String] {
        let matching = NSPredicate(format: "identifier BEGINSWITH %@", prefix)
        let found = app.descendants(matching: .any).matching(matching).allElementsBoundByIndex
        var seen: [String] = []
        for element in found where !seen.contains(element.identifier) {
            seen.append(element.identifier)
        }
        return seen
    }

    @MainActor
    private func back(_ app: XCUIApplication) {
        let named = NSPredicate(format: "identifier == 'back' OR identifier ENDSWITH '-back' OR label == 'Back'")
        let button = app.descendants(matching: .any).matching(named).firstMatch
        if button.waitForExistence(timeout: 3) {
            button.tap()
            sleep(1)
        }
    }

    @MainActor
    private func tree(_ app: XCUIApplication, _ name: String) {
        print("WALK-TREE-BEGIN \(name)\n\(app.debugDescription)\nWALK-TREE-END")
    }

    /// Back to a page with the drawer toggle: the page's own way back, or a
    /// relaunch when it offers none (the session is kept, so the phone opens
    /// on home).
    @MainActor
    private func surface(_ app: XCUIApplication) {
        back(app)
        if !keyed(app, "toggle-drawer").waitForExistence(timeout: 3) {
            app.terminate()
            app.launch()
            _ = keyed(app, "toggle-drawer").waitForExistence(timeout: 60)
            sleep(2)
        }
    }

    /// Opens `destination`, taps the `index`th element whose key starts with
    /// `prefix` and keeps what it opens.
    @MainActor
    private func detail(_ app: XCUIApplication, _ destination: String, _ prefix: String, _ index: Int, _ name: String) {
        if destination != Self.home {
            guard open(app, destination: destination) else { return }
            sleep(3)
        }
        let keys = identifiers(app, prefix: prefix)
        guard index < keys.count else {
            print("WALK-MISSING \(name): no \(prefix) #\(index) in \(keys)")
            return
        }
        let row = keyed(app, keys[index])
        guard row.exists else { return }
        row.tap()
        sleep(5)
        keep("walk-\(name)")
        tree(app, name)
        surface(app)
    }

    @MainActor
    private func launched() throws -> XCUIApplication {
        guard ProcessInfo.processInfo.environment["SP_WALK"] != nil else {
            throw XCTSkip("SP_WALK is not set")
        }
        let app = XCUIApplication()
        app.launch()
        let toggle = keyed(app, "toggle-drawer")
        XCTAssertTrue(toggle.waitForExistence(timeout: 120), "the phone is not signed in:\n\(app.debugDescription)")
        sleep(3)
        return app
    }

    @MainActor
    func testWalkEveryPage() throws {
        let app = try launched()
        keep("walk-00-home")
        let composer = keyed(app, "composer")
        if composer.exists, composer.isHittable {
            composer.tap()
            sleep(2)
            keep("walk-00-home-composer")
            relaunch(app)
        }
        keyed(app, "toggle-drawer").tap()
        sleep(2)
        keep("walk-01-drawer")
        let offered = identifiers(app, prefix: "nav-")
        print("WALK-DRAWER \(offered)")
        let search = keyed(app, "session-search")
        if search.exists, search.isHittable {
            search.tap()
            search.typeText("a")
            sleep(2)
            keep("walk-01-drawer-search")
        }
        relaunch(app)
        var step = 2
        for key in Self.destinations where offered.contains(key) {
            guard open(app, destination: key) else { continue }
            sleep(4)
            let name = key.replacingOccurrences(of: "nav-", with: "")
            keep(String(format: "walk-%02d-%@", step, name))
            step += 1
            if key == "nav-preferences" {
                for section in identifiers(app, prefix: "section-") {
                    let row = keyed(app, section)
                    guard row.exists, row.isHittable else { continue }
                    row.tap()
                    sleep(2)
                    let page = section.replacingOccurrences(of: "section-", with: "")
                    keep(String(format: "walk-%02d-settings-%@", step, page))
                    step += 1
                    back(app)
                }
            }
        }
    }

    @MainActor
    func testWalkEveryDetail() throws {
        let app = try launched()
        detail(app, Self.home, "recent-", 0, "20-conversation")
        detail(app, "nav-inbox", "notice-", 0, "21-inbox-note")
        detail(app, "nav-runs", "filter-active", 0, "22-runs-active")
        detail(app, "nav-runs", "filter-finished", 0, "23-runs-finished")
        detail(app, "nav-runs", "run-", 0, "24-run")
        detail(app, "nav-schedules", "scheduled-new", 0, "25-schedule-new")
        detail(app, "nav-schedules", "routine-", 0, "25-schedule-detail")
        detail(app, "nav-documents", "drive-entry-", 0, "28-folder")
        detail(app, "nav-documents", "drive-entry-", 2, "29-document-docx")
        detail(app, "nav-documents", "drive-entry-", 3, "30-document-markdown")
        detail(app, "nav-remote", "remote-pair-desktop", 0, "31-remote-pair")
        keyed(app, "toggle-drawer").tap()
        sleep(1)
        let account = keyed(app, "account")
        if account.exists {
            account.tap()
            sleep(3)
            keep("walk-32-account")
            tree(app, "32-account")
        }
    }

    @MainActor
    private func relaunch(_ app: XCUIApplication) {
        app.terminate()
        app.launch()
        _ = keyed(app, "toggle-drawer").waitForExistence(timeout: 60)
        sleep(2)
    }

    @MainActor
    func testWalkOpenedItems() throws {
        let app = try launched()
        if open(app, destination: "nav-runs") {
            sleep(2)
            keyed(app, "filter-all").tap()
            sleep(2)
        }
        detail(app, "nav-runs", "run-", 0, "24-run")
        for (index, name) in [(2, "29-document-docx"), (3, "30-document-markdown")] {
            relaunch(app)
            detail(app, "nav-documents", "drive-entry-", index, name)
        }
    }

    /// Taps the first element whose key starts with `prefix` on the page
    /// already showing and keeps what it opens, without leaving the page. A
    /// page that has no such element (a feature the instance does not admit,
    /// an empty list) is logged and skipped.
    @MainActor
    private func over(_ app: XCUIApplication, _ prefix: String, _ name: String, held: Bool = false) -> Bool {
        guard let key = identifiers(app, prefix: prefix).first else {
            print("WALK-MISSING \(name): no \(prefix)")
            return false
        }
        let element = keyed(app, key)
        guard element.exists else { return false }
        if held {
            element.press(forDuration: 1.0)
        } else {
            element.tap()
        }
        sleep(2)
        keep("walk-\(name)")
        tree(app, name)
        return true
    }

    /// Closes a sheet by its scrim, where the sheet has one.
    @MainActor
    private func dismiss(_ app: XCUIApplication) {
        let named = NSPredicate(format: "identifier ENDSWITH '-scrim'")
        let scrim = app.descendants(matching: .any).matching(named).firstMatch
        if scrim.exists {
            scrim.tap()
            sleep(1)
        }
    }

    /// What the pages open over themselves: the sheets of a chat, a Drive
    /// row's menu and its scopes, a governance decision, a schedule opened
    /// and edited, a Brain fact and each Settings page.
    @MainActor
    func testWalkSheetsAndPages() throws {
        let app = try launched()
        walkChatSheets(app)
        relaunch(app)
        detail(app, "nav-governance", "decision-", 0, "44-governance-decision")
        relaunch(app)
        walkDocumentSheets(app)
        relaunch(app)
        walkScheduleSheets(app)
        relaunch(app)
        detail(app, "nav-brain", "fact-", 0, "49-brain-fact")
        relaunch(app)
        walkSettingsPages(app)
    }

    @MainActor
    private func walkChatSheets(_ app: XCUIApplication) {
        if over(app, "composer-agent", "40-agent-picker") { dismiss(app) }
        relaunch(app)
        guard over(app, "recent-", "41-conversation") else { return }
        if over(app, "conversation-menu", "42-title-menu") { dismiss(app) }
        if over(app, "line-", "43-message-sheet", held: true) { dismiss(app) }
    }

    @MainActor
    private func walkDocumentSheets(_ app: XCUIApplication) {
        guard open(app, destination: "nav-documents") else { return }
        sleep(3)
        keep("walk-45-drive-scopes")
        tree(app, "45-drive-scopes")
        if over(app, "drive-menu-", "46-drive-row-menu") { dismiss(app) }
    }

    @MainActor
    private func walkScheduleSheets(_ app: XCUIApplication) {
        guard open(app, destination: "nav-schedules") else { return }
        sleep(3)
        if over(app, "routine-", "47-schedule-detail") {
            _ = over(app, "scheduled-edit", "48-schedule-edit")
        }
    }

    @MainActor
    private func walkSettingsPages(_ app: XCUIApplication) {
        guard open(app, destination: "nav-preferences") else { return }
        sleep(2)
        let sections = identifiers(app, prefix: "section-")
        for (index, key) in sections.enumerated() {
            let row = keyed(app, key)
            guard row.exists else { continue }
            row.tap()
            sleep(2)
            keep("walk-5\(index)-settings-\(key)")
            tree(app, "5\(index)-settings-\(key)")
            back(app)
        }
    }
}
