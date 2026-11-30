package io.systemprompt.mobile

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Bundle
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import com.google.zxing.BinaryBitmap
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import uniffi.systemprompt_mobile_app.pairingCameraRefused
import uniffi.systemprompt_mobile_app.pairingCodeScanned

/**
 * The camera reading a pairing code: the system's camera preview, full screen, with frames decoded on the
 * device by ZXing's QR reader, which needs no Google Play services. The first code read, or none when the
 * person goes back or refuses the camera, is handed to the shell once.
 */
class PairingScanActivity :
    Activity(),
    LifecycleOwner {
    private val registry = LifecycleRegistry(this)
    private lateinit var preview: PreviewView
    private lateinit var executor: ExecutorService
    private var delivered = false

    override val lifecycle: Lifecycle get() = registry

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        registry.currentState = Lifecycle.State.CREATED
        executor = Executors.newSingleThreadExecutor()
        preview = PreviewView(this).apply {
            scaleType = PreviewView.ScaleType.FILL_CENTER
            contentDescription = getString(R.string.pairing_scan_description)
        }
        setContentView(preview)
        if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            bind()
        } else {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), CAMERA_PERMISSION)
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != CAMERA_PERMISSION) return
        if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) bind() else refused()
    }

    override fun onStart() {
        super.onStart()
        registry.currentState = Lifecycle.State.STARTED
    }

    override fun onResume() {
        super.onResume()
        registry.currentState = Lifecycle.State.RESUMED
    }

    override fun onPause() {
        registry.currentState = Lifecycle.State.STARTED
        super.onPause()
    }

    override fun onStop() {
        registry.currentState = Lifecycle.State.CREATED
        super.onStop()
    }

    override fun onDestroy() {
        registry.currentState = Lifecycle.State.DESTROYED
        executor.shutdown()
        deliver(null)
        super.onDestroy()
    }

    private fun bind() {
        val future = ProcessCameraProvider.getInstance(this)
        future.addListener({
            val provider = future.get()
            val shown = Preview.Builder().build().also { it.surfaceProvider = preview.surfaceProvider }
            val analysis = ImageAnalysis.Builder()
                .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                .build()
            analysis.setAnalyzer(executor) { image ->
                image.use { decode(it) }?.let { code -> runOnUiThread { finishWith(code) } }
            }
            provider.unbindAll()
            provider.bindToLifecycle(this, CameraSelector.DEFAULT_BACK_CAMERA, shown, analysis)
        }, mainExecutor)
    }

    /** The camera was refused: the shell is told so once, and the scan delivers nothing else. */
    private fun refused() {
        if (!delivered) {
            delivered = true
            pairingCameraRefused()
        }
        finish()
    }

    private fun finishWith(code: String?) {
        deliver(code)
        finish()
    }

    private fun deliver(code: String?) {
        if (delivered) return
        delivered = true
        pairingCodeScanned(code)
    }

    private companion object {
        const val CAMERA_PERMISSION = 0x5343
    }
}

/** The text of a QR code in the frame's luminance plane, or null when the frame holds none. */
private fun decode(image: ImageProxy): String? {
    val plane = image.planes.first()
    val buffer = plane.buffer
    val bytes = ByteArray(buffer.remaining()).also { buffer.get(it) }
    val source = PlanarYUVLuminanceSource(bytes, plane.rowStride, image.height, 0, 0, image.width, image.height, false)
    return try {
        QRCodeReader().decode(BinaryBitmap(HybridBinarizer(source))).text?.trim()?.takeIf { it.isNotEmpty() }
    } catch (_: ReaderException) {
        null
    }
}
