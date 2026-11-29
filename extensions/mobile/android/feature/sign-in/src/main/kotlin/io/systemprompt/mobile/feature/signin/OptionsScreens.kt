package io.systemprompt.mobile.feature.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import io.systemprompt.mobile.design.AgentAvatar
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import uniffi.systemprompt_mobile.InstanceFacts
import uniffi.systemprompt_mobile.SignInPath
import uniffi.systemprompt_mobile.SignOutReason

/**
 * sign_in.options: the instance, why the last session ended (sign_in.options.refused_credential when the
 * instance refused the credential), and one button per path the library offers.
 */
@Composable
fun OptionsScreen(
    screen: SignInScreen.Options,
    onChoose: (SignInPath) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier
) {
    SignInFrame(
        tag = SignInTags.OPTIONS,
        modifier = modifier,
        footer = {
            if (!screen.locked) {
                AppButton(
                    text = stringResource(R.string.sign_in_use_another_instance),
                    onClick = onBack,
                    variant = ButtonVariant.Text,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag(SignInTags.BACK)
                )
            }
        }
    ) {
        SignInHeader(title = stringResource(R.string.sign_in_options_title), body = null)
        SignedOutNotice(screen.signedOut)
        screen.instance?.let { InstanceCard(it) }
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            screen.paths.forEach { path -> PathButton(path, busy = screen.busy, onChoose = onChoose) }
        }
        screen.fault?.let {
            Notice(
                tone = NoticeTone.Critical,
                title = stringResource(R.string.sign_in_instance_failed_title),
                body = it.message().text(),
                modifier = Modifier.testTag(SignInTags.OPTIONS_ERROR)
            )
        }
    }
}

@Composable
private fun SignedOutNotice(reason: SignOutReason?) {
    when (reason) {
        SignOutReason.USER_SIGNED_OUT -> Notice(
            tone = NoticeTone.Info,
            icon = AppIcons.SignOut,
            title = stringResource(R.string.sign_in_signed_out_title),
            body = stringResource(R.string.sign_in_signed_out_body),
            modifier = Modifier.testTag(SignInTags.SIGNED_OUT)
        )

        SignOutReason.CREDENTIAL_REFUSED -> Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.sign_in_refused_title),
            body = stringResource(R.string.sign_in_refused_body),
            modifier = Modifier.testTag(SignInTags.REFUSED_CREDENTIAL)
        )

        null -> Unit
    }
}

@Composable
private fun InstanceCard(instance: InstanceFacts) {
    val name = instance.displayName ?: stringResource(R.string.sign_in_options_unnamed)
    AppCard {
        Row(
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            AgentAvatar(name = name, size = AppTheme.sizes.avatarLarge)
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
                Text(
                    text = name,
                    style = MaterialTheme.typography.titleLarge,
                    modifier = Modifier.testTag(SignInTags.INSTANCE_NAME)
                )
                Text(
                    text = instance.address,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        instance.signInHint?.let {
            Text(
                text = it,
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier.padding(top = AppTheme.spacing.x4)
            )
        }
    }
}

@Composable
private fun PathButton(path: SignInPath, busy: Boolean, onChoose: (SignInPath) -> Unit) {
    val (label, body, tag) = when (path) {
        SignInPath.BROWSER -> Triple(
            R.string.sign_in_options_browser,
            R.string.sign_in_options_browser_body,
            SignInTags.BROWSER
        )

        SignInPath.PAIRING_CODE ->
            Triple(R.string.sign_in_options_pairing, R.string.sign_in_options_pairing_body, SignInTags.PAIRING)

        SignInPath.PASSKEY -> Triple(R.string.sign_in_options_passkey, null, SignInTags.PASSKEY)
    }
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
        AppButton(
            text = stringResource(label),
            onClick = { onChoose(path) },
            variant = if (path == SignInPath.BROWSER) ButtonVariant.Primary else ButtonVariant.Secondary,
            options = ButtonOptions(
                enabled = !busy,
                leadingIcon = if (path == SignInPath.BROWSER) AppIcons.Browser else AppIcons.Code
            ),
            modifier = Modifier
                .fillMaxWidth()
                .testTag(tag)
        )
        body?.let {
            Text(
                text = stringResource(it),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

/** sign_in.pairing.scanning: the one-time code from the web app, typed in. */
@Composable
fun PairingScreen(
    screen: SignInScreen.Pairing,
    onSubmit: (String) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier
) {
    var code by rememberSaveable { mutableStateOf("") }
    SignInFrame(
        tag = SignInTags.PAIRING_SCREEN,
        modifier = modifier,
        footer = { BackButton(onBack) }
    ) {
        SignInHeader(
            title = stringResource(R.string.sign_in_pairing_title),
            body = stringResource(R.string.sign_in_pairing_body)
        )
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
            AppTextField(
                value = code,
                onValueChange = { code = it },
                label = stringResource(R.string.sign_in_pairing_label),
                options = FieldOptions(
                    placeholder = stringResource(R.string.sign_in_pairing_placeholder),
                    error = screen.fault?.message(pairing = true)?.text(),
                    enabled = !screen.busy,
                    leadingIcon = AppIcons.Code,
                    keyboardOptions = KeyboardOptions(
                        capitalization = KeyboardCapitalization.Characters,
                        autoCorrectEnabled = false,
                        imeAction = ImeAction.Done
                    ),
                    keyboardActions = KeyboardActions(onDone = { onSubmit(code) }),
                    inputModifier = Modifier.testTag(SignInTags.PAIRING_CODE),
                    errorModifier = Modifier.testTag(SignInTags.PAIRING_ERROR)
                )
            )
            AppButton(
                text = stringResource(R.string.sign_in_pairing_submit),
                onClick = { onSubmit(code) },
                options = ButtonOptions(enabled = code.isNotBlank(), loading = screen.busy),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(SignInTags.PAIRING_SUBMIT)
            )
        }
    }
}

/** sign_in.instance.below_minimum_version: the floor, the running version and the update the instance offers. */
@Composable
fun BelowMinimumScreen(
    screen: SignInScreen.BelowMinimum,
    onUpdate: (String) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier
) {
    SignInFrame(
        tag = SignInTags.BELOW_MINIMUM,
        modifier = modifier,
        footer = { BackButton(onBack, R.string.sign_in_use_another_instance) }
    ) {
        SignInHeader(
            title = stringResource(R.string.sign_in_update_title),
            body = stringResource(R.string.sign_in_update_body, screen.floor, screen.running)
        )
        val update = screen.update
        if (update != null) {
            AppButton(
                text = stringResource(R.string.sign_in_update_get),
                onClick = { onUpdate(update.location) },
                options = ButtonOptions(leadingIcon = AppIcons.Phone),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(SignInTags.UPDATE)
            )
        } else {
            Notice(
                tone = NoticeTone.Info,
                title = stringResource(R.string.sign_in_update_title),
                body = stringResource(R.string.sign_in_update_none)
            )
        }
    }
}

/** The exchange was refused: why, and back to the choice of path to try again. */
@Composable
fun ExchangeFailedScreen(screen: SignInScreen.ExchangeFailed, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val pairing = screen.path == SignInPath.PAIRING_CODE
    SignInFrame(tag = SignInTags.EXCHANGE_FAILED, modifier = modifier) {
        SignInHeader(title = stringResource(R.string.sign_in_exchange_failed_title), body = null)
        Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.sign_in_instance_failed_title),
            body = screen.fault.message(pairing = pairing).text(),
            modifier = Modifier.testTag(SignInTags.EXCHANGE_ERROR)
        )
        AppButton(
            text = stringResource(R.string.sign_in_instance_try_again),
            onClick = onBack,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.BACK)
        )
    }
}

/** A screen with nothing to do but wait: the browser sheet, the exchange, a restore. */
@Composable
fun ProgressScreen(
    tag: String,
    title: String,
    body: String?,
    modifier: Modifier = Modifier,
    onCancel: (() -> Unit)? = null
) {
    SignInFrame(
        tag = tag,
        modifier = modifier,
        footer = { onCancel?.let { BackButton(it, R.string.sign_in_browser_cancel) } }
    ) {
        SignInHeader(title = title, body = body)
        LoadingSkeleton(rows = 2)
    }
}

@Composable
internal fun BackButton(onBack: () -> Unit, label: Int = R.string.sign_in_back) {
    AppButton(
        text = stringResource(label),
        onClick = onBack,
        variant = ButtonVariant.Text,
        modifier = Modifier
            .fillMaxWidth()
            .testTag(SignInTags.BACK)
    )
}
