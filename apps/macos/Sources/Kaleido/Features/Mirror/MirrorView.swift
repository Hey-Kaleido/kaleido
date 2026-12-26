@preconcurrency import AVFoundation
import SwiftUI

/// Live camera preview. The camera runs only while this view is visible.
struct MirrorView: View {
    @State private var access = AVCaptureDevice.authorizationStatus(for: .video)

    var body: some View {
        Group {
            if access == .authorized {
                CameraPreview().accessibilityLabel("Camera preview")
            } else {
                Card {
                    AccessRow(
                        symbol: "camera", title: "Camera", reason: "To show you a mirror. Nothing is recorded.", denied: access != .notDetermined
                    ) {
                        Task { await allow() }
                    }
                }
            }
        }
        .frame(height: access == .authorized ? 230 : nil)
        .frame(maxWidth: .infinity)
        .clipShape(.rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }

    private func allow() async {
        guard access == .notDetermined else { return SystemSettings.open(.camera) }
        _ = await SystemPrompt.during { await AVCaptureDevice.requestAccess(for: .video) }
        access = AVCaptureDevice.authorizationStatus(for: .video)
    }
}

private struct CameraPreview: NSViewRepresentable {
    func makeNSView(context: Context) -> CameraNSView { CameraNSView() }
    func updateNSView(_ view: CameraNSView, context: Context) {}
    static func dismantleNSView(_ view: CameraNSView, coordinator: ()) { view.stop() }
}

private final class CameraNSView: NSView {
    private let session = AVCaptureSession()
    private let queue = DispatchQueue(label: "com.heykaleido.mac.camera")

    init() {
        super.init(frame: .zero)
        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        layer = preview
        wantsLayer = true
        guard let camera = AVCaptureDevice.default(for: .video), let input = try? AVCaptureDeviceInput(device: camera), session.canAddInput(input)
        else { return }
        session.addInput(input)
        if let connection = preview.connection, connection.isVideoMirroringSupported {
            connection.automaticallyAdjustsVideoMirroring = false
            connection.isVideoMirrored = true
        }
        queue.async { [session] in session.startRunning() }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    func stop() { queue.async { [session] in session.stopRunning() } }
}
