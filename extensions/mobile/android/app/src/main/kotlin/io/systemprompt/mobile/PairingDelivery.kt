package io.systemprompt.mobile

import uniffi.systemprompt_mobile_app.pairingCameraRefused
import uniffi.systemprompt_mobile_app.pairingCodeScanned

/**
 * The pairing scan's one answer to the shell: the first code read, none, or a refused camera, whichever comes
 * first; every later answer is dropped.
 */
class PairingDelivery {
    private var delivered = false

    /** The camera was refused: the shell is told so once, and the scan delivers nothing else. */
    fun refused() {
        if (delivered) return
        delivered = true
        pairingCameraRefused()
    }

    fun scanned(code: String?) {
        if (delivered) return
        delivered = true
        pairingCodeScanned(code)
    }
}
