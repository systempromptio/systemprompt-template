package io.systemprompt.mobile.feature.signin

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.core.content.ContextCompat
import androidx.core.net.toUri
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone

/**
 * sign_in.pairing: scan the pairing code the web app shows with the camera, or type it. The camera is asked
 * for only after a rationale; a refusal falls back to typing, with a way to the app's settings.
 */
@Composable
fun PairingScreen(
    screen: SignInScreen.Pairing,
    entry: PairingEntry,
    onSubmit: (String) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier
) {
    val context = LocalContext.current
    val granted = ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) ==
        PackageManager.PERMISSION_GRANTED
    val input = entry.input ?: if (granted) PairingInput.Scanning else PairingInput.Rationale
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        entry.input = if (allowed) PairingInput.Scanning else PairingInput.Denied
    }
    // Why: a refused code is corrected by typing it; the camera would read the same code again.
    LaunchedEffect(screen.fault) { if (screen.fault != null) entry.input = PairingInput.Typing }
    SignInFrame(tag = SignInTags.PAIRING_SCREEN, modifier = modifier, footer = { BackButton(onBack) }) {
        SignInHeader(
            title = stringResource(R.string.sign_in_pairing_title),
            body = stringResource(R.string.sign_in_pairing_body)
        )
        screen.fault?.let {
            Notice(
                tone = NoticeTone.Critical,
                title = stringResource(R.string.sign_in_pairing_failed_title),
                body = it.message(pairing = true).text(),
                modifier = Modifier.testTag(SignInTags.PAIRING_ERROR)
            )
        }
        when (input) {
            PairingInput.Rationale -> CameraRationale(
                onAllow = { ask.launch(Manifest.permission.CAMERA) },
                onType = { entry.input = PairingInput.Typing }
            )

            // Why: while a code is being exchanged the camera is not opened; there is nothing to read.
            PairingInput.Scanning -> if (screen.busy) {
                LoadingSkeleton(rows = 2)
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
                    PairingScanner(
                        description = stringResource(R.string.sign_in_pairing_scanner),
                        onCode = onSubmit,
                        modifier = Modifier.testTag(SignInTags.PAIRING_SCANNER)
                    )
                    TypeInsteadButton { entry.input = PairingInput.Typing }
                }
            }

            PairingInput.Denied -> CameraDenied(
                onSettings = {
                    context.startActivity(
                        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, ("package:" + context.packageName).toUri())
                    )
                },
                onType = { entry.input = PairingInput.Typing }
            )

            PairingInput.Typing -> TypedCode(
                entry,
                TypedState(busy = screen.busy, refused = screen.fault != null),
                onSubmit
            ) {
                entry.input = if (granted) PairingInput.Scanning else PairingInput.Rationale
            }
        }
    }
}

@Composable
private fun CameraRationale(onAllow: () -> Unit, onType: () -> Unit) {
    Column(
        modifier = Modifier.testTag(SignInTags.PAIRING_RATIONALE),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
    ) {
        Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.sign_in_pairing_rationale_title),
            body = stringResource(R.string.sign_in_pairing_rationale_body)
        )
        AppButton(
            text = stringResource(R.string.sign_in_pairing_allow),
            onClick = onAllow,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.PAIRING_ALLOW)
        )
        TypeInsteadButton(onType)
    }
}

@Composable
private fun CameraDenied(onSettings: () -> Unit, onType: () -> Unit) {
    Column(
        modifier = Modifier.testTag(SignInTags.PAIRING_DENIED),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
    ) {
        Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.sign_in_pairing_denied_title),
            body = stringResource(R.string.sign_in_pairing_denied_body)
        )
        AppButton(
            text = stringResource(R.string.sign_in_pairing_type),
            onClick = onType,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.PAIRING_TYPE)
        )
        AppButton(
            text = stringResource(R.string.sign_in_pairing_settings),
            onClick = onSettings,
            variant = ButtonVariant.Text,
            modifier = Modifier.fillMaxWidth()
        )
    }
}

@Composable
private fun TypeInsteadButton(onType: () -> Unit) {
    AppButton(
        text = stringResource(R.string.sign_in_pairing_type),
        onClick = onType,
        variant = ButtonVariant.Secondary,
        options = ButtonOptions(leadingIcon = AppIcons.Code),
        modifier = Modifier
            .fillMaxWidth()
            .testTag(SignInTags.PAIRING_TYPE)
    )
}

/** The typed entry's state: a code in flight, or the last one refused (the field then takes the focus). */
private data class TypedState(val busy: Boolean, val refused: Boolean)

@Composable
private fun TypedCode(entry: PairingEntry, state: TypedState, onSubmit: (String) -> Unit, onScan: () -> Unit) {
    val code = entry.code
    val busy = state.busy
    val focus = remember { FocusRequester() }
    LaunchedEffect(state.refused) { if (state.refused) focus.requestFocus() }
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        AppTextField(
            value = code,
            onValueChange = { entry.code = it },
            label = stringResource(R.string.sign_in_pairing_label),
            options = FieldOptions(
                placeholder = stringResource(R.string.sign_in_pairing_placeholder),
                enabled = !busy,
                leadingIcon = AppIcons.Code,
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.Characters,
                    autoCorrectEnabled = false,
                    imeAction = ImeAction.Done
                ),
                keyboardActions = KeyboardActions(onDone = { onSubmit(code) }),
                inputModifier = Modifier
                    .focusRequester(focus)
                    .testTag(SignInTags.PAIRING_CODE)
            )
        )
        AppButton(
            text = stringResource(R.string.sign_in_pairing_submit),
            onClick = { onSubmit(code) },
            options = ButtonOptions(enabled = code.isNotBlank(), loading = busy),
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.PAIRING_SUBMIT)
        )
        AppButton(
            text = stringResource(R.string.sign_in_pairing_scan),
            onClick = onScan,
            variant = ButtonVariant.Text,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.PAIRING_SCAN)
        )
    }
}
