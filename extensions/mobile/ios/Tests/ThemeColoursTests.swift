import UIKit
import XCTest

@testable import Mobile

final class ThemeColoursTests: XCTestCase {
    func testEveryColourSetIsGenerated() {
        for name in AppTheme.colourNames {
            XCTAssertNotNil(UIColor(named: name, in: .main, compatibleWith: nil), name)
        }
    }

    func testLightAndDarkDiffer() {
        let light = UITraitCollection(userInterfaceStyle: .light)
        let dark = UITraitCollection(userInterfaceStyle: .dark)
        XCTAssertNotEqual(AppTheme.colour("themeBackground", light), AppTheme.colour("themeBackground", dark))
    }

    func testTheDigestIsASha256() {
        XCTAssertEqual(ThemeDigest.digest.count, 64)
        XCTAssertTrue(ThemeDigest.digest.allSatisfy(\.isHexDigit))
    }
}
