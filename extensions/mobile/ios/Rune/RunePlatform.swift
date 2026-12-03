// What the phone asks of the device between frames, served by UIKit: an
// address to open (the browser sign-in in an ASWebAuthenticationSession that
// shares Safari's cookies and passkeys, anything else through the system),
// the push token, a pairing scan, dictation and a file to upload, each
// answered through the host's sp_ui_phone_* calls; text the phone copied,
// which goes to the pasteboard; and the theme the phone draws in, which the
// window's appearance follows, so the status bar, the keyboard and the
// system's own sheets match the page drawn under them.

import AuthenticationServices
import UIKit

enum PhoneRequest {
    static let pushToken: UInt32 = 1
    static let pairingScan: UInt32 = 1 << 1
    static let startDictation: UInt32 = 1 << 2
    static let stopDictation: UInt32 = 1 << 3
    static let pushPermission: UInt32 = 1 << 4
    static let notificationSettings: UInt32 = 1 << 5
    static let filePick: UInt32 = 1 << 6
}

/// How a pick ended with no file, as sp_ui_phone_file_pick_ended names it.
enum PickEnd {
    static let closed: UInt8 = 0
    static let tooLarge: UInt8 = 1
    static let unreadable: UInt8 = 2
}

// Why: ASWebAuthenticationSession may call its completion handler off the
// main thread, so the handler is made outside any actor and hops to it.
private func browserReturned(to platform: RunePlatform) -> ASWebAuthenticationSession.CompletionHandler {
    { url, _ in
        guard let url else { return }
        Task { @MainActor in platform.deliver(url) }
    }
}

@MainActor
final class RunePlatform: NSObject, ASWebAuthenticationPresentationContextProviding {
    /// The app's scheme and the redirect the browser sign-in returns to
    /// (`REDIRECT` in extensions/ui/hosts/ios/src/phone.rs).
    static let scheme = "io.systemprompt.mobile"
    static let redirect = "io.systemprompt.mobile:/sign-in"

    private weak var controller: RuneViewController?
    private var browser: ASWebAuthenticationSession?
    private lazy var dictation = Dictation { [weak self] report, text in self?.dictated(report, text) }
    private lazy var files = FilePicker(limit: Int(clamping: sp_ui_phone_file_limit()))

    init(controller: RuneViewController) {
        self.controller = controller
    }

    /// After each frame: the addresses and requests the phone made in it,
    /// the text it copied, and the theme it drew in.
    func serve(urls: [String], copied: String?) {
        for address in urls {
            open(address)
        }
        if let copied {
            UIPasteboard.general.string = copied
        }
        let asked = sp_ui_phone_take_requests()
        if asked & PhoneRequest.pushToken != 0 {
            PushRegistration.registerForToken()
        }
        if asked & PhoneRequest.pushPermission != 0 {
            PushRegistration.askPermission()
        }
        if asked & PhoneRequest.notificationSettings != 0 {
            PushRegistration.openSettings()
        }
        if asked & PhoneRequest.pairingScan != 0, let controller {
            PairingScanner.present(from: controller) { [weak self] scan in self?.scanned(scan) }
        }
        if asked & PhoneRequest.startDictation != 0 {
            dictation.start()
        }
        if asked & PhoneRequest.stopDictation != 0 {
            dictation.stop()
        }
        if asked & PhoneRequest.filePick != 0, let controller {
            files.present(from: controller) { [weak self] pick in self?.picked(pick) }
        }
        followTheme()
    }

    /// A sign-in address names the app's redirect among its parameters.
    static func isSignIn(_ address: String) -> Bool {
        (address.removingPercentEncoding ?? address).contains(redirect)
    }

    private func open(_ address: String) {
        guard let url = URL(string: address) else { return }
        guard Self.isSignIn(address) else {
            UIApplication.shared.open(url)
            return
        }
        browser?.cancel()
        let session = ASWebAuthenticationSession(
            url: url,
            callbackURLScheme: Self.scheme,
            completionHandler: browserReturned(to: self)
        )
        session.presentationContextProvider = self
        session.prefersEphemeralWebBrowserSession = false
        browser = session
        if !session.start() {
            browser = nil
            UIApplication.shared.open(url)
        }
    }

    func deliver(_ url: URL) {
        browser = nil
        url.absoluteString.withCString { sp_ui_phone_open_url($0) }
        controller?.wake()
    }

    func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor {
        controller?.view.window ?? ASPresentationAnchor()
    }

    /// How the scan ended: a code, the scanner closed, or the camera refused.
    private func scanned(_ scan: PairingScan) {
        switch scan {
        case .code(let code): code.withCString { sp_ui_phone_pairing_scanned($0) }
        case .closed: sp_ui_phone_pairing_closed(false)
        case .refused: sp_ui_phone_pairing_closed(true)
        }
        controller?.wake()
    }

    private func picked(_ pick: FilePick) {
        switch pick {
        case .file(let name, let mime, let bytes):
            bytes.withUnsafeBytes { raw in
                sp_ui_phone_file_picked(name, mime, raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
            }
        case .closed: sp_ui_phone_file_pick_ended(PickEnd.closed)
        case .tooLarge: sp_ui_phone_file_pick_ended(PickEnd.tooLarge)
        case .unreadable: sp_ui_phone_file_pick_ended(PickEnd.unreadable)
        }
        controller?.wake()
    }

    private func dictated(_ report: DictationReport, _ text: String) {
        text.withCString { sp_ui_phone_dictation(report.rawValue, $0) }
        controller?.wake()
    }

    private func followTheme() {
        guard let controller, let window = controller.view.window else { return }
        let style: UIUserInterfaceStyle =
            switch sp_ui_phone_theme() {
            case 0: .light
            case 1: .dark
            default: .unspecified
            }
        guard window.overrideUserInterfaceStyle != style else { return }
        window.overrideUserInterfaceStyle = style
        controller.setNeedsStatusBarAppearanceUpdate()
    }

}
