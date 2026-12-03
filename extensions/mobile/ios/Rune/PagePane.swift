// The web pane over the Drive's page slot: a WKWebView laid on the Rune
// surface where the page of an office document is drawn, showing the page
// the instance rendered. The host says after each frame whether there is a
// page, whether a sheet or the drawer covers its slot, and where the slot
// is; the pane follows that and is removed when the page is left.
//
// The document arrives with its content security policy as the first meta
// of its head. The pane runs no script, keeps no data, has no bridge to the
// app, and navigates nowhere: a link to the web opens in an
// SFSafariViewController over the app.

import SafariServices
import UIKit
import WebKit

enum PaneState {
    static let absent: UInt8 = 0
    static let shown: UInt8 = 2
}

@MainActor
final class PagePane: NSObject, WKNavigationDelegate {
    private weak var controller: RuneViewController?
    private var web: WKWebView?
    private var document: UInt64?

    init(controller: RuneViewController) {
        self.controller = controller
    }

    /// After each frame: the pane made, loaded, placed, hidden or removed
    /// as the host's state says.
    func follow(_ host: RuneHost) {
        let pane = host.pane()
        guard pane.state != PaneState.absent, let controller else { return remove() }
        let web = self.web ?? make(on: controller.surface)
        if document != pane.document {
            document = pane.document
            web.loadHTMLString(host.paneDocument() ?? "", baseURL: nil)
        }
        let shown = pane.state == PaneState.shown
        if web.isHidden == shown {
            web.isHidden = !shown
        }
        guard shown else { return }
        let frame = RuneHost.rect(pane.frame)
        if web.frame != frame {
            web.frame = frame
        }
        let alpha = CGFloat(pane.opacity)
        if web.alpha != alpha {
            web.alpha = alpha
        }
    }

    private func make(on surface: UIView) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        configuration.defaultWebpagePreferences.allowsContentJavaScript = false
        configuration.dataDetectorTypes = []
        configuration.allowsInlineMediaPlayback = true
        let web = WKWebView(frame: .zero, configuration: configuration)
        web.navigationDelegate = self
        web.allowsLinkPreview = false
        web.allowsBackForwardNavigationGestures = false
        web.isOpaque = false
        web.backgroundColor = UIColor(named: "themeBackground") ?? .systemBackground
        web.scrollView.contentInsetAdjustmentBehavior = .never
        web.accessibilityIdentifier = "drive-page"
        web.isHidden = true
        surface.addSubview(web)
        self.web = web
        return web
    }

    private func remove() {
        web?.removeFromSuperview()
        web = nil
        document = nil
    }

    /// The page itself and its own anchors load; a link to the web opens
    /// over the app; nothing else goes anywhere.
    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationAction: WKNavigationAction
    ) async -> WKNavigationActionPolicy {
        guard let url = navigationAction.request.url else { return .cancel }
        if url.scheme == "about" {
            return .allow
        }
        let web = url.scheme == "https" || url.scheme == "http"
        if web, navigationAction.navigationType == .linkActivated {
            controller?.present(SFSafariViewController(url: url), animated: true)
        }
        return .cancel
    }
}
