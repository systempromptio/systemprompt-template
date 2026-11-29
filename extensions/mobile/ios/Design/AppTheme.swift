import SwiftUI
import UIKit

/// The app's theme: the colours themegen generates into Colours.xcassets
/// (extensions/ui/generated/ios, which the project lists by reference), for a
/// light or dark setting.
struct AppTheme {
    /// The colour sets the theme reads; every one is generated.
    static let colourNames = ["background", "onBackground", "primary", "onPrimary"]

    let background: Color
    let onBackground: Color
    let primary: Color
    let onPrimary: Color

    init(colorScheme: ColorScheme) {
        let traits = UITraitCollection(userInterfaceStyle: colorScheme == .dark ? .dark : .light)
        background = Self.colour("background", traits)
        onBackground = Self.colour("onBackground", traits)
        primary = Self.colour("primary", traits)
        onPrimary = Self.colour("onPrimary", traits)
    }

    /// The generated colour set [name] resolved for [traits]; a missing set is a
    /// build that left out the generated catalogue, so it stops the app.
    static func colour(_ name: String, _ traits: UITraitCollection) -> Color {
        guard let colour = UIColor(named: name, in: .main, compatibleWith: traits) else {
            preconditionFailure("Colours.xcassets has no colour set \(name)")
        }
        return Color(uiColor: colour.resolvedColor(with: traits))
    }
}
