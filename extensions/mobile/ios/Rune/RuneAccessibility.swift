// VoiceOver elements built from the host's accessibility list (Rune's
// AccessKit tree, flattened in Rust). Built here in Swift rather than in Rust
// with objc2: UIAccessibilityElement is subclassed to route activate,
// increment and decrement back to Rune, and a text field is a real
// UITextInput view (RuneTextField) so the field VoiceOver and XCUITest reach
// is the one holding keyboard focus. Rust keeps the tree logic (what is an
// item, its kind, states and actions) where it is unit-tested; Swift only maps
// kinds to traits and frames to the container's space.

import UIKit

struct RuneA11ySnapshot: Decodable {
    let generation: UInt64
    let items: [RuneA11yItem]
}

struct RuneA11yItem: Decodable {
    let key: String?
    let kind: String
    let label: String
    let value: String?
    let hint: String?
    let frame: [Double]
    let focused: Bool
    let selected: Bool
    let disabled: Bool
    let checked: Bool?
    let actions: [String]

    var rect: CGRect {
        guard frame.count == 4 else { return .zero }
        return CGRect(x: frame[0], y: frame[1], width: frame[2], height: frame[3])
    }

    var isTextField: Bool { ["textField", "searchField", "secureField"].contains(kind) }

    var traits: UIAccessibilityTraits {
        var traits: UIAccessibilityTraits
        switch kind {
        case "button", "toggle": traits = .button
        case "link": traits = .link
        case "header": traits = .header
        case "text": traits = .staticText
        case "image": traits = .image
        case "adjustable": traits = .adjustable
        default: traits = []
        }
        if selected || checked == true { traits.insert(.selected) }
        if disabled { traits.insert(.notEnabled) }
        return traits
    }

    var spokenValue: String? {
        if let checked { return checked ? "checked" : "not checked" }
        return value
    }
}

final class RuneElement: UIAccessibilityElement {
    var index = 0
    weak var owner: RuneAccessibility?

    override func accessibilityActivate() -> Bool {
        owner?.perform(index, .activate) ?? false
    }

    override func accessibilityIncrement() {
        _ = owner?.perform(index, .increment)
    }

    override func accessibilityDecrement() {
        _ = owner?.perform(index, .decrement)
    }
}

@MainActor
final class RuneAccessibility {
    private unowned let controller: RuneViewController
    private var elements: [String: RuneElement] = [:]
    private var fields: [String: RuneTextField] = [:]
    private var lastRefresh: CFTimeInterval = 0
    private(set) var items: [RuneA11yItem] = []

    init(controller: RuneViewController) {
        self.controller = controller
    }

    /// Rebuilds at most ten times a second while input keeps coming.
    func due() -> Bool {
        CACurrentMediaTime() - lastRefresh > 0.1
    }

    func refresh() {
        guard let host = controller.host else { return }
        lastRefresh = CACurrentMediaTime()
        let (json, changed) = host.accessibilitySnapshot()
        guard changed || items.isEmpty,
            let snapshot = try? JSONDecoder().decode(RuneA11ySnapshot.self, from: json)
        else { return }
        let first = items.isEmpty
        items = snapshot.items
        rebuild()
        if !first {
            UIAccessibility.post(notification: .layoutChanged, argument: nil)
        }
    }

    private func rebuild() {
        let surface = controller.surface
        var ordered: [Any] = []
        var liveFields = Set<String>()
        var liveElements = Set<String>()
        for (index, item) in items.enumerated() {
            if item.isTextField {
                let key = item.key ?? "field-\(index)"
                let field = field(for: key)
                field.index = index
                field.apply(item)
                liveFields.insert(key)
                ordered.append(field)
                continue
            }
            let id = item.key ?? "\(item.kind)-\(index)"
            let element = elements[id] ?? RuneElement(accessibilityContainer: surface)
            elements[id] = element
            liveElements.insert(id)
            element.owner = self
            element.index = index
            element.accessibilityIdentifier = item.key
            element.accessibilityLabel = item.label
            element.accessibilityValue = item.spokenValue
            element.accessibilityHint = item.hint
            element.accessibilityTraits = item.traits
            element.accessibilityFrameInContainerSpace = item.rect
            ordered.append(element)
        }
        for (key, field) in fields where !liveFields.contains(key) && !field.isFirstResponder {
            field.removeFromSuperview()
            fields[key] = nil
        }
        elements = elements.filter { liveElements.contains($0.key) }
        surface.accessibilityElements = ordered
    }

    func field(for key: String) -> RuneTextField {
        if let field = fields[key] { return field }
        let field = RuneTextField(key: key, controller: controller)
        if let item = items.first(where: { $0.key == key }) {
            field.apply(item)
        }
        controller.surface.addSubview(field)
        fields[key] = field
        return field
    }

    func resignFields() {
        for field in fields.values where field.isFirstResponder {
            _ = field.resignFirstResponder()
        }
    }

    func syncFocusedField() {
        for field in fields.values where field.isFirstResponder {
            field.syncFromHost()
        }
    }

    func perform(_ index: Int, _ action: RuneAction, value: String? = nil) -> Bool {
        guard let host = controller.host else { return false }
        let done = host.accessibilityAction(index, action, value: value)
        controller.noteInput()
        return done
    }
}
