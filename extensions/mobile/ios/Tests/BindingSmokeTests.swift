import Foundation
import SystempromptMobile
import XCTest

/// Calls the Swift generated from the Rune host library (core's
/// systemprompt-mobile, every feature slice), linked into the app this bundle
/// runs in: the free functions, the app's construction on iOS, the
/// Keychain, and discovery and sign-in against core's scripted instance, whose
/// address the test run passes as MOBILE_INSTANCE (shared/build-ios.sh test).
final class BindingSmokeTests: XCTestCase {
    private static let appId = "io.systemprompt.mobile.tests"
    private static let redirect = "io.systemprompt.mobile:/sign-in"

    private var instance: String? {
        ProcessInfo.processInfo.environment["MOBILE_INSTANCE"]
    }

    private func makeApp() throws -> App {
        let facts = AppFacts(
            appId: Self.appId,
            appVersion: "0.70.0",
            platform: .ios,
            osVersion: "26.3",
            cleartext: CleartextPolicy(build: .release, debugHosts: []),
            productFeatures: [],
            host: "harness"
        )
        return try App(facts: facts)
    }

    private func signIn(_ app: App) throws -> SignIn {
        let options = SignInOptions(redirect: Self.redirect, deviceName: "simulator", managed: nil, person: nil)
        return try app.signIn(options: options, browser: NoBrowser())
    }

    private func scriptedInstance() throws -> String {
        guard let instance else {
            throw XCTSkip("MOBILE_INSTANCE names no scripted instance (shared/build-ios.sh test starts one)")
        }
        return instance
    }

    private func session(of app: App) async throws -> Session {
        for _ in 0..<100 {
            if let session = try? app.session() {
                return session
            }
            try await Task.sleep(nanoseconds: 100_000_000)
        }
        return try app.session()
    }

    func testTheLibraryReportsItsCoreVersionAndEveryFeature() {
        XCTAssertFalse(diagnostics().coreVersion.isEmpty)
        XCTAssertEqual(compiledFeatures().count, 6)
    }

    func testAnApnsTokenIsHexadecimalForThePushRoutes() {
        XCTAssertEqual(apnsDeviceToken(token: Data([0x00, 0x0A, 0xFF, 0x10])), "000aff10")
    }

    func testAScannedCodeIsReadAndAnythingElseIsNot() {
        let code = "0a1b2c3d4e5f60718293a4b5c6d7e8f9"
        XCTAssertEqual(readPairingScan(scanned: " \(code) "), PairingScan(code: code, instance: nil))
        XCTAssertEqual(
            readPairingScan(scanned: "https://demo.systemprompt.io/pair?code=\(code)"),
            PairingScan(code: code, instance: "https://demo.systemprompt.io")
        )
        XCTAssertNil(readPairingScan(scanned: "https://example.com/menu"))
    }

    func testTheKeychainKeepsAndReturnsAnItem() throws {
        try secureStorageCheck(appId: Self.appId)
    }

    func testAnAddressThatNamesNoInstanceIsRefusedBeforeAnyConnection() async throws {
        let app = try makeApp()
        defer { app.shutdown() }
        do {
            _ = try await app.instances().discover(address: "not an address")
            XCTFail("discovery accepted an address that names no instance")
        } catch MobileError.InvalidAddress {
        }
    }

    func testSignInIsOfferedOnIos() throws {
        let app = try makeApp()
        defer { app.shutdown() }
        XCTAssertEqual(try signIn(app).state().step, .enterAddress)
    }

    func testDiscoveryReadsTheScriptedInstance() async throws {
        let address = try scriptedInstance()
        let app = try makeApp()
        defer { app.shutdown() }
        let discovery = try await app.instances().discover(address: address)
        XCTAssertEqual(discovery.displayName, "Scripted Instance")
    }

    func testAPairingCodeSignsInAndTheKeychainCredentialRestoresTheSession() async throws {
        let address = try scriptedInstance()
        let first = try makeApp()
        let pairing = try signIn(first)
        try await pairing.enterAddress(address: address)
        try await pairing.choosePath(path: .pairingCode)
        try await pairing.pairingCode(code: "PAIR-SEAL")
        _ = try await session(of: first)
        first.shutdown()

        let second = try makeApp()
        defer { second.shutdown() }
        try await signIn(second).restore(address: address)
        let restored = try await session(of: second)
        try await restored.signOut()
    }
}

/// The browser sheet is never opened: these tests sign in by pairing code.
private final class NoBrowser: BrowserLauncher {
    func openUrl(url: String) {
        XCTFail("the pairing-code path opened a browser sheet at \(url)")
    }
}
