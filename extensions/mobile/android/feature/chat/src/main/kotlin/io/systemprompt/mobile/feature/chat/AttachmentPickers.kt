package io.systemprompt.mobile.feature.chat

import android.content.ActivityNotFoundException
import android.content.ContentResolver
import android.graphics.Bitmap
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.security.MessageDigest
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.systemprompt_mobile.AttachmentSpec

/** The platform's pickers the composer offers: a file, a photo from the library, and a photo taken now. */
class AttachmentPickers(val pickFile: () -> Unit, val pickPhoto: () -> Unit, val takePhoto: () -> Unit)

/**
 * The three pickers, each handing what the person chose to [onPicked] as the facts the library checks against the
 * instance's limits before any upload: its name, type, size and SHA-256. The file is read on the device to find
 * them; the library opens the upload.
 */
@Composable
fun rememberAttachmentPickers(onPicked: (AttachmentSpec) -> Unit): AttachmentPickers {
    val resolver = LocalContext.current.contentResolver
    val scope = rememberCoroutineScope()
    val picked by rememberUpdatedState(onPicked)
    val photoName = stringResource(R.string.chat_camera_file_name)
    val chosen: (Uri?) -> Unit = { uri ->
        uri?.let { scope.launch { describe(resolver, it, photoName)?.let(picked) } }
    }
    val file = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument(), chosen)
    val photo = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia(), chosen)
    val camera = rememberLauncherForActivityResult(ActivityResultContracts.TakePicturePreview()) { bitmap ->
        bitmap?.let { scope.launch { picked(describe(it, photoName)) } }
    }
    return AttachmentPickers(
        pickFile = { launchSafely { file.launch(arrayOf(ANY_TYPE)) } },
        pickPhoto = {
            launchSafely {
                photo.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
            }
        },
        takePhoto = { launchSafely { camera.launch(null) } }
    )
}

private fun launchSafely(launch: () -> Unit) {
    try {
        launch()
    } catch (_: ActivityNotFoundException) {
        // Why: a device with no picker or camera app for the request offers nothing to choose; nothing is attached.
    }
}

/** The facts of a document the person picked, or null when it could not be read. */
private suspend fun describe(resolver: ContentResolver, uri: Uri, fallbackName: String): AttachmentSpec? =
    withContext(Dispatchers.IO) {
        try {
            val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            } ?: fallbackName
            val mime = resolver.getType(uri) ?: DEFAULT_TYPE
            resolver.openInputStream(uri)?.use { digest(it) }?.let { (size, sha256) ->
                AttachmentSpec(name = name, mime = mime, size = size.toULong(), sha256 = sha256)
            }
        } catch (_: IOException) {
            null
        } catch (_: SecurityException) {
            null
        }
    }

/** The facts of a photo just taken, as the JPEG it is attached as. */
private suspend fun describe(photo: Bitmap, name: String): AttachmentSpec = withContext(Dispatchers.Default) {
    val bytes = ByteArrayOutputStream().also { photo.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, it) }
    val (size, sha256) = digest(bytes.toByteArray().inputStream())
    AttachmentSpec(name = name, mime = JPEG_TYPE, size = size.toULong(), sha256 = sha256)
}

/** The size of [input] in bytes and its SHA-256 in lower-case hex. */
internal fun digest(input: InputStream): Pair<Long, String> {
    val digest = MessageDigest.getInstance("SHA-256")
    val buffer = ByteArray(BUFFER_BYTES)
    var size = 0L
    var read = input.read(buffer)
    while (read >= 0) {
        digest.update(buffer, 0, read)
        size += read
        read = input.read(buffer)
    }
    val hex = digest.digest().joinToString("") { byte ->
        val value = byte.toInt() and BYTE_MASK
        "${HEX[value ushr NIBBLE_BITS]}${HEX[value and NIBBLE_MASK]}"
    }
    return size to hex
}

private const val ANY_TYPE = "*/*"
private const val DEFAULT_TYPE = "application/octet-stream"
private const val JPEG_TYPE = "image/jpeg"
private const val JPEG_QUALITY = 90
private const val BUFFER_BYTES = 64 * 1024
private const val BYTE_MASK = 0xFF
private const val NIBBLE_MASK = 0x0F
private const val NIBBLE_BITS = 4
private const val HEX = "0123456789abcdef"
