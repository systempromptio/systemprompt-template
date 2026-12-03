// The device's file picker for an upload to the Drive: a choice between the
// Files browser and the photo library, then the chosen file's name, type and
// bytes. The bytes are read off the main thread, a document under its
// security scope and through a file coordinator; a file over the limit the
// host names is refused by its size, before any of it is read.

import PhotosUI
import UIKit
import UniformTypeIdentifiers

/// How a pick ended.
enum FilePick: Sendable {
    case file(name: String, mime: String, bytes: Data)
    case closed
    case tooLarge
    case unreadable
}

@MainActor
final class FilePicker: NSObject, UIDocumentPickerDelegate, PHPickerViewControllerDelegate,
    UIAdaptivePresentationControllerDelegate
{
    typealias Picked = @MainActor @Sendable (FilePick) -> Void

    private let limit: Int
    private var picked: Picked?

    init(limit: Int) {
        self.limit = limit
    }

    /// Asks where the file is, then opens that picker. A pick already open
    /// is closed for the one asked now.
    func present(from controller: UIViewController, picked: @escaping Picked) {
        finish(.closed)
        self.picked = picked
        let ask = UIAlertController(title: nil, message: nil, preferredStyle: .actionSheet)
        ask.addAction(
            UIAlertAction(title: "Files", style: .default) { [weak self, weak controller] _ in
                self?.browse(from: controller)
            }
        )
        ask.addAction(
            UIAlertAction(title: "Photo Library", style: .default) { [weak self, weak controller] _ in
                self?.photos(from: controller)
            }
        )
        ask.addAction(UIAlertAction(title: "Cancel", style: .cancel) { [weak self] _ in self?.finish(.closed) })
        // Why: on a regular width an action sheet is a popover, which needs
        // an anchor; with no source control to point at it is centred.
        if let popover = ask.popoverPresentationController {
            popover.sourceView = controller.view
            popover.sourceRect = CGRect(origin: controller.view.bounds.center, size: .zero)
            popover.permittedArrowDirections = []
        }
        controller.present(ask, animated: true)
    }

    private func browse(from controller: UIViewController?) {
        guard let controller else { return finish(.closed) }
        let browser = UIDocumentPickerViewController(forOpeningContentTypes: [.item])
        browser.allowsMultipleSelection = false
        browser.delegate = self
        browser.presentationController?.delegate = self
        controller.present(browser, animated: true)
    }

    private func photos(from controller: UIViewController?) {
        guard let controller else { return finish(.closed) }
        var configuration = PHPickerConfiguration()
        configuration.selectionLimit = 1
        configuration.preferredAssetRepresentationMode = .compatible
        let library = PHPickerViewController(configuration: configuration)
        library.delegate = self
        library.presentationController?.delegate = self
        controller.present(library, animated: true)
    }

    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        guard let url = urls.first else { return finish(.closed) }
        let limit = limit
        Task.detached { [weak self] in
            let pick = FilePick.read(url, limit: limit, scoped: true)
            await self?.finish(pick)
        }
    }

    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
        finish(.closed)
    }

    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        guard let provider = results.first?.itemProvider,
            let type = provider.registeredTypeIdentifiers.first
        else { return finish(.closed) }
        let limit = limit
        // Why: the photo library lends the file only for the length of this
        // callback, which it makes on a queue of its own, so it is read there.
        _ = provider.loadFileRepresentation(forTypeIdentifier: type) { [weak self] url, _ in
            let pick = url.map { FilePick.read($0, limit: limit, scoped: false) } ?? .unreadable
            Task { @MainActor in self?.finish(pick) }
        }
    }

    /// A picker swiped away tells its delegate nothing else.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        finish(.closed)
    }

    // Why: every end is reported once, so the upload that asked never waits
    // on a picker that is gone.
    private func finish(_ pick: FilePick) {
        guard let picked else { return }
        self.picked = nil
        picked(pick)
    }
}

extension FilePick {
    /// The file at `url`, read whole unless it is over `limit` bytes.
    fileprivate static func read(_ url: URL, limit: Int, scoped: Bool) -> FilePick {
        let held = scoped && url.startAccessingSecurityScopedResource()
        defer {
            if held { url.stopAccessingSecurityScopedResource() }
        }
        var pick = FilePick.unreadable
        var failure: NSError?
        NSFileCoordinator().coordinate(readingItemAt: url, options: [], error: &failure) { readable in
            pick = contents(of: readable, limit: limit)
        }
        return pick
    }

    private static func contents(of url: URL, limit: Int) -> FilePick {
        guard let size = try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize else { return .unreadable }
        guard size <= limit else { return .tooLarge }
        guard let bytes = try? Data(contentsOf: url) else { return .unreadable }
        guard bytes.count <= limit else { return .tooLarge }
        let mime = UTType(filenameExtension: url.pathExtension)?.preferredMIMEType ?? ""
        return .file(name: url.lastPathComponent, mime: mime, bytes: bytes)
    }
}

extension CGRect {
    fileprivate var center: CGPoint { CGPoint(x: midX, y: midY) }
}
