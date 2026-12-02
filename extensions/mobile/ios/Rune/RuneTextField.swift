// The keyboard's side of a Rune text field: a transparent UITextInput view
// laid over the field Rune draws. It becomes first responder when Rune
// focuses an editable element, so UIKit shows the keyboard and sends it typed
// text, deletions and marked text (input-method composition), which go to the
// Rust host. It keeps a mirror of the field's text and selection for UIKit's
// questions, resynced from Rune after each frame that applied input. It takes
// no touches (Rune's surface gets them) and is the field's VoiceOver element.

import UIKit
import os

private let textLog = Logger(subsystem: "io.systemprompt.mobile", category: "text")

final class RuneTextPosition: UITextPosition {
    let offset: Int
    init(_ offset: Int) { self.offset = offset }
}

final class RuneTextRange: UITextRange {
    let range: NSRange
    init(_ range: NSRange) { self.range = range }
    override var start: UITextPosition { RuneTextPosition(range.location) }
    override var end: UITextPosition { RuneTextPosition(range.location + range.length) }
    override var isEmpty: Bool { range.length == 0 }
}

final class RuneTextField: UIView, UITextInput {
    /// UITextField's own traits, which carry the text-entry trait VoiceOver
    /// and XCUITest read as a text field; there is no public constant for it.
    private static let textTraits = UITextField().accessibilityTraits

    let key: String
    var index = 0
    private unowned let controller: RuneViewController
    private let storage = NSMutableString()
    private(set) var selected = NSRange(location: 0, length: 0)
    private(set) var marked: NSRange?

    weak var inputDelegate: UITextInputDelegate?
    var markedTextStyle: [NSAttributedString.Key: Any]?
    lazy var tokenizer: UITextInputTokenizer = UITextInputStringTokenizer(textInput: self)
    var autocapitalizationType: UITextAutocapitalizationType = .sentences
    var autocorrectionType: UITextAutocorrectionType = .default
    var spellCheckingType: UITextSpellCheckingType = .default
    var keyboardType: UIKeyboardType = .default
    var returnKeyType: UIReturnKeyType = .default
    var isSecureTextEntry = false

    var text: String { storage as String }

    init(key: String, controller: RuneViewController) {
        self.key = key
        self.controller = controller
        super.init(frame: .zero)
        isUserInteractionEnabled = false
        backgroundColor = .clear
        isAccessibilityElement = true
        accessibilityIdentifier = key
        accessibilityTraits = Self.textTraits
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("not from a coder") }

    override var canBecomeFirstResponder: Bool { true }

    func configure(secure: Bool, multiline: Bool, search: Bool) {
        isSecureTextEntry = secure
        keyboardType = search ? .webSearch : .default
        returnKeyType = search ? .search : (multiline ? .default : .done)
        autocorrectionType = secure ? .no : .default
        autocapitalizationType = secure ? .none : .sentences
    }

    func apply(_ item: RuneA11yItem) {
        frame = item.rect
        accessibilityLabel = item.label
        accessibilityHint = item.hint
        if !isFirstResponder {
            accessibilityValue = item.value
        }
    }

    override func accessibilityActivate() -> Bool {
        controller.accessibility.perform(index, .activate)
    }

    private var host: RuneHost? { controller.host }

    private func clamp(_ range: NSRange) -> NSRange {
        let start = min(max(range.location, 0), storage.length)
        let end = min(max(range.location + range.length, start), storage.length)
        return NSRange(location: start, length: end - start)
    }

    private func replaceLocal(_ range: NSRange, with text: String) {
        let target = clamp(range)
        storage.replaceCharacters(in: target, with: text)
        selected = NSRange(location: target.location + (text as NSString).length, length: 0)
        accessibilityValue = isSecureTextEntry ? nil : self.text
    }

    /// Takes Rune's text and selection when they differ from the mirror.
    func syncFromHost() {
        guard marked == nil, !isSecureTextEntry, let (text, selection) = host?.focusedText() else { return }
        guard text != self.text || selection != selected else { return }
        textLog.debug("sync from host \(text, privacy: .public) \(selection, privacy: .public)")
        inputDelegate?.selectionWillChange(self)
        inputDelegate?.textWillChange(self)
        storage.setString(text)
        selected = clamp(selection)
        inputDelegate?.textDidChange(self)
        inputDelegate?.selectionDidChange(self)
        accessibilityValue = text
    }

    // MARK: UIKeyInput

    var hasText: Bool { storage.length > 0 }

    func insertText(_ text: String) {
        textLog.debug(
            "insertText \(text, privacy: .public) marked \(String(describing: self.marked), privacy: .public)"
        )
        replaceLocal(marked ?? selected, with: text)
        marked = nil
        host?.insertText(text)
        controller.noteInput()
    }

    func deleteBackward() {
        textLog.debug("deleteBackward selected \(self.selected, privacy: .public)")
        if selected.length > 0 {
            replaceLocal(selected, with: "")
        } else if selected.location > 0 {
            replaceLocal(storage.rangeOfComposedCharacterSequence(at: selected.location - 1), with: "")
        }
        host?.deleteBackward()
        controller.noteInput()
    }

    // MARK: Marked text

    var markedTextRange: UITextRange? { marked.map(RuneTextRange.init) }

    func setMarkedText(_ markedText: String?, selectedRange: NSRange) {
        textLog.debug("setMarkedText \(markedText ?? "", privacy: .public) \(selectedRange, privacy: .public)")
        let text = markedText ?? ""
        let target = clamp(marked ?? selected)
        replaceLocal(target, with: text)
        let length = (text as NSString).length
        marked = length == 0 ? nil : NSRange(location: target.location, length: length)
        selected = clamp(NSRange(location: target.location + selectedRange.location, length: selectedRange.length))
        host?.setMarkedText(text, selected: selectedRange)
        controller.noteInput()
    }

    func unmarkText() {
        textLog.debug("unmarkText \(String(describing: self.marked), privacy: .public)")
        guard marked != nil else { return }
        marked = nil
        host?.unmarkText()
        controller.noteInput()
    }

    // MARK: Text and selection

    var selectedTextRange: UITextRange? {
        get { RuneTextRange(selected) }
        set {
            guard let range = newValue as? RuneTextRange else { return }
            textLog.debug("set selectedTextRange \(range.range, privacy: .public)")
            selected = clamp(range.range)
        }
    }

    func text(in range: UITextRange) -> String? {
        guard let range = range as? RuneTextRange else { return nil }
        return storage.substring(with: clamp(range.range))
    }

    /// A replacement UIKit asks for (an autocorrection) is made at Rune's
    /// caret: the replaced characters are deleted backwards, then the text is
    /// inserted. Rune takes no selection from the host at the pin.
    func replace(_ range: UITextRange, withText text: String) {
        guard let range = range as? RuneTextRange else { return }
        textLog.debug("replace \(range.range, privacy: .public) with \(text, privacy: .public)")
        let target = clamp(range.range)
        let caret = selected.location + selected.length
        var count = 0
        storage.enumerateSubstrings(in: target, options: .byComposedCharacterSequences) { _, _, _, _ in count += 1 }
        if target.location + target.length == caret {
            for _ in 0..<count { host?.deleteBackward() }
        }
        replaceLocal(target, with: text)
        host?.insertText(text)
        controller.noteInput()
    }

    var beginningOfDocument: UITextPosition { RuneTextPosition(0) }
    var endOfDocument: UITextPosition { RuneTextPosition(storage.length) }

    private func offset(_ position: UITextPosition) -> Int {
        (position as? RuneTextPosition)?.offset ?? 0
    }

    func textRange(from fromPosition: UITextPosition, to toPosition: UITextPosition) -> UITextRange? {
        let (start, end) = (offset(fromPosition), offset(toPosition))
        return RuneTextRange(NSRange(location: min(start, end), length: abs(end - start)))
    }

    func position(from position: UITextPosition, offset: Int) -> UITextPosition? {
        let target = self.offset(position) + offset
        guard target >= 0, target <= storage.length else { return nil }
        return RuneTextPosition(target)
    }

    func position(from position: UITextPosition, in direction: UITextLayoutDirection, offset: Int) -> UITextPosition? {
        switch direction {
        case .left, .up: return self.position(from: position, offset: -offset)
        default: return self.position(from: position, offset: offset)
        }
    }

    func compare(_ position: UITextPosition, to other: UITextPosition) -> ComparisonResult {
        let (left, right) = (offset(position), offset(other))
        if left == right { return .orderedSame }
        return left < right ? .orderedAscending : .orderedDescending
    }

    func offset(from: UITextPosition, to toPosition: UITextPosition) -> Int {
        offset(toPosition) - offset(from)
    }

    func position(within range: UITextRange, farthestIn direction: UITextLayoutDirection) -> UITextPosition? {
        switch direction {
        case .left, .up: return range.start
        default: return range.end
        }
    }

    func characterRange(byExtending position: UITextPosition, in direction: UITextLayoutDirection) -> UITextRange? {
        let start = offset(position)
        switch direction {
        case .left, .up: return RuneTextRange(NSRange(location: 0, length: start))
        default: return RuneTextRange(NSRange(location: start, length: storage.length - start))
        }
    }

    func baseWritingDirection(for position: UITextPosition, in direction: UITextStorageDirection) -> NSWritingDirection
    {
        .natural
    }

    func setBaseWritingDirection(_ writingDirection: NSWritingDirection, for range: UITextRange) {}

    // MARK: Geometry, from the caret Rune draws

    private func caretRect() -> CGRect {
        guard let rects = host?.focusRects(), rects.caret.height > 0 else {
            return CGRect(origin: .zero, size: CGSize(width: .zero, height: bounds.height))
        }
        return controller.surface.convert(rects.caret, to: self)
    }

    func firstRect(for range: UITextRange) -> CGRect { caretRect() }
    func caretRect(for position: UITextPosition) -> CGRect { caretRect() }
    func selectionRects(for range: UITextRange) -> [UITextSelectionRect] { [] }
    func closestPosition(to point: CGPoint) -> UITextPosition? { RuneTextPosition(selected.location) }
    func closestPosition(to point: CGPoint, within range: UITextRange) -> UITextPosition? { range.start }
    func characterRange(at point: CGPoint) -> UITextRange? { nil }
}
