package io.systemprompt.mobile.feature.signin

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue

/** How the pairing code is being read: the camera (after its rationale, or refused), or typed. */
enum class PairingInput { Rationale, Scanning, Denied, Typing }

/**
 * What the pairing step keeps while a code is exchanged, when the pairing screen is not drawn: how the code was
 * being read ([input], null until the person or a refusal picks one) and the code typed so far. Held above the
 * screen, so a refused code returns to the way it was entered instead of starting over.
 */
class PairingEntry(input: PairingInput?, code: String) {
    var input by mutableStateOf(input)
    var code by mutableStateOf(code)

    fun clear() {
        input = null
        code = ""
    }
}

@Composable
fun rememberPairingEntry(): PairingEntry = rememberSaveable(saver = pairingEntrySaver) { PairingEntry(null, "") }

private val pairingEntrySaver = listSaver<PairingEntry, String>(
    save = { listOf(it.input?.name.orEmpty(), it.code) },
    restore = { saved ->
        PairingEntry(PairingInput.entries.firstOrNull { it.name == saved[0] }, saved[1])
    }
)
