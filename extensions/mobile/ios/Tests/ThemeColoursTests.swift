import UIKit
import XCTest

@testable import Mobile

/// The launch screen, and the surface behind Rune's first frame, are the
/// theme's background colour set, which themegen generates into
/// extensions/ui/generated/ios/Colours.xcassets and the project compiles into
/// the app by reference.
final class ThemeColoursTests: XCTestCase {
    private static let colourNames = ["themeBackground", "themeOnBackground", "themePrimary", "themeOnPrimary"]

    func testTheLaunchScreenIsTheThemeBackground() throws {
        let launch = try XCTUnwrap(Bundle.main.object(forInfoDictionaryKey: "UILaunchScreen") as? [String: Any])
        XCTAssertEqual(launch["UIColorName"] as? String, "themeBackground")
    }

    func testEveryGeneratedColourSetIsInTheApp() {
        for name in Self.colourNames {
            XCTAssertNotNil(UIColor(named: name, in: .main, compatibleWith: nil), name)
        }
    }

    func testTheBackgroundHasALightAndADarkAppearance() throws {
        let colour = try XCTUnwrap(UIColor(named: "themeBackground", in: .main, compatibleWith: nil))
        let light = colour.resolvedColor(with: UITraitCollection(userInterfaceStyle: .light))
        let dark = colour.resolvedColor(with: UITraitCollection(userInterfaceStyle: .dark))
        XCTAssertNotEqual(light, dark)
    }

    func testTheDigestIsASha256() {
        XCTAssertEqual(ThemeDigest.digest.count, 64)
        XCTAssertTrue(ThemeDigest.digest.allSatisfy(\.isHexDigit))
    }
}
