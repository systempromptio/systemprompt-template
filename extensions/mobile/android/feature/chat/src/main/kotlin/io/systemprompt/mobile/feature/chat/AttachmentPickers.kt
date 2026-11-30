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
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** The platform's pickers the composer offers: a file, a photo from the library, and a photo taken now. */
class AttachmentPickers(val pickFile: () -> Unit, val pickPhoto: () -> Unit, val takePhoto: () -> Unit)

/** What the person picked: its name and type, and its bytes for the library to measure, check and upload. */
class PickedFile(val name: String, val mime: String, val content: ByteArray)

/**
 * The three pickers, each handing what the person chose to [onPicked] as its name, type and bytes. The library
 * finds the size and digest, checks them against the instance's limits and uploads the parts.
 */
@Composable
fun rememberAttachmentPickers(onPicked: (PickedFile) -> Unit): AttachmentPickers {
    val resolver = LocalContext.current.contentResolver
    val scope = rememberCoroutineScope()
    val picked by rememberUpdatedState(onPicked)
    val photoName = stringResource(R.string.chat_camera_file_name)
    val chosen: (Uri?) -> Unit = { uri ->
        uri?.let { scope.launch { read(resolver, it, photoName)?.let(picked) } }
    }
    val file = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument(), chosen)
    val photo = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia(), chosen)
    val camera = rememberLauncherForActivityResult(ActivityResultContracts.TakePicturePreview()) { bitmap ->
        bitmap?.let { scope.launch { picked(read(it, photoName)) } }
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

/** A document the person picked, or null when it could not be read. */
private suspend fun read(resolver: ContentResolver, uri: Uri, fallbackName: String): PickedFile? =
    withContext(Dispatchers.IO) {
        try {
            val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            } ?: fallbackName
            val mime = resolver.getType(uri) ?: DEFAULT_TYPE
            resolver.openInputStream(uri)?.use { PickedFile(name, mime, it.readBytes()) }
        } catch (_: IOException) {
            null
        } catch (_: SecurityException) {
            null
        }
    }

/** A photo just taken, as the JPEG it is attached as. */
private suspend fun read(photo: Bitmap, name: String): PickedFile = withContext(Dispatchers.Default) {
    val bytes = ByteArrayOutputStream().also { photo.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, it) }
    PickedFile(name, JPEG_TYPE, bytes.toByteArray())
}

private const val ANY_TYPE = "*/*"
private const val DEFAULT_TYPE = "application/octet-stream"
private const val JPEG_TYPE = "image/jpeg"
private const val JPEG_QUALITY = 90
