// The camera reading a pairing code for the sign-in's pairing step: a
// full-screen preview that takes the first QR code it sees and closes. A
// device without a camera (the simulator) or a refused camera is told so in
// an alert, and the code can still be typed.

import AVFoundation
import UIKit

// Why: AVCaptureSession blocks while it starts and stops, so those calls run
// on a queue of their own; the session takes them from any thread.
private final class Capture: @unchecked Sendable {
    let session = AVCaptureSession()
    private let queue = DispatchQueue(label: "io.systemprompt.mobile.capture")

    func start() { queue.async { self.session.startRunning() } }
    func stop() { queue.async { self.session.stopRunning() } }
}

final class PairingScanner: UIViewController, AVCaptureMetadataOutputObjectsDelegate {
    typealias Found = @MainActor @Sendable (String) -> Void

    private let capture = Capture()
    private let found: Found
    private var preview: AVCaptureVideoPreviewLayer?
    private var finished = false

    static func present(from controller: UIViewController, found: @escaping Found) {
        guard AVCaptureDevice.default(for: .video) != nil else {
            RunePlatform.tell(
                controller,
                title: "No camera",
                message: "This device has no camera to scan with. Type the pairing code instead.",
                settings: false
            )
            return
        }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            show(from: controller, found: found)
        case .notDetermined:
            Task { @MainActor in
                if await AVCaptureDevice.requestAccess(for: .video) {
                    show(from: controller, found: found)
                } else {
                    refused(controller)
                }
            }
        default:
            refused(controller)
        }
    }

    private static func show(from controller: UIViewController, found: @escaping Found) {
        let scanner = PairingScanner(found: found)
        scanner.modalPresentationStyle = .fullScreen
        controller.present(scanner, animated: true)
    }

    private static func refused(_ controller: UIViewController) {
        RunePlatform.tell(
            controller,
            title: "Camera access is off",
            message: "Allow the camera in Settings to scan a pairing code, or type the code instead.",
            settings: true
        )
    }

    private init(found: @escaping Found) {
        self.found = found
        super.init(nibName: nil, bundle: nil)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        let session = capture.session
        let output = AVCaptureMetadataOutput()
        guard let camera = AVCaptureDevice.default(for: .video),
            let input = try? AVCaptureDeviceInput(device: camera),
            session.canAddInput(input), session.canAddOutput(output)
        else {
            close(nil)
            return
        }
        session.addInput(input)
        session.addOutput(output)
        output.setMetadataObjectsDelegate(self, queue: .main)
        output.metadataObjectTypes = [.qr]
        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        view.layer.addSublayer(preview)
        self.preview = preview
        addControls()
    }

    private func addControls() {
        let hint = UILabel()
        hint.text = "Point the camera at the pairing code"
        hint.textColor = .white
        hint.font = .preferredFont(forTextStyle: .headline)
        hint.adjustsFontForContentSizeCategory = true
        hint.textAlignment = .center
        hint.numberOfLines = 0
        var style = UIButton.Configuration.filled()
        style.title = "Cancel"
        style.cornerStyle = .capsule
        let cancel = UIButton(configuration: style, primaryAction: UIAction { [weak self] _ in self?.close(nil) })
        cancel.accessibilityIdentifier = "pairing-scan-cancel"
        for control in [hint, cancel] as [UIView] {
            control.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(control)
        }
        let guide = view.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            hint.topAnchor.constraint(equalTo: guide.topAnchor, constant: 24),
            hint.leadingAnchor.constraint(equalTo: guide.leadingAnchor, constant: 24),
            hint.trailingAnchor.constraint(equalTo: guide.trailingAnchor, constant: -24),
            cancel.bottomAnchor.constraint(equalTo: guide.bottomAnchor, constant: -24),
            cancel.centerXAnchor.constraint(equalTo: guide.centerXAnchor),
            cancel.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        preview?.frame = view.bounds
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        capture.start()
    }

    override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        capture.stop()
    }

    nonisolated func metadataOutput(
        _ output: AVCaptureMetadataOutput,
        didOutput metadataObjects: [AVMetadataObject],
        from connection: AVCaptureConnection
    ) {
        let codes = metadataObjects.compactMap { ($0 as? AVMetadataMachineReadableCodeObject)?.stringValue }
        guard let code = codes.first(where: { !$0.isEmpty }) else { return }
        MainActor.assumeIsolated { self.close(code) }
    }

    private func close(_ code: String?) {
        guard !finished else { return }
        finished = true
        let found = found
        dismiss(animated: true) {
            if let code { found(code) }
        }
    }
}
