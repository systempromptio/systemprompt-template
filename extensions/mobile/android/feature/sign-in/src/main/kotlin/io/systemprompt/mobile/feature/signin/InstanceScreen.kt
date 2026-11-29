package io.systemprompt.mobile.feature.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.UiAction

/**
 * sign_in.instance.empty: the brand, the instance's address (fixed, when a managed configuration locks it),
 * the failure of the last attempt, and the library's versions as a quiet footer.
 */
@Composable
fun InstanceScreen(
    screen: SignInScreen.Instance,
    versions: LibraryVersions,
    onContinue: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    var typed by rememberSaveable(screen.entered) { mutableStateOf(screen.entered.orEmpty()) }
    val address = screen.locked ?: typed
    val fault = screen.fault
    SignInFrame(
        tag = SignInTags.INSTANCE_SCREEN,
        modifier = modifier,
        footer = { LibraryVersionLines(versions) }
    ) {
        SignInHeader(
            title = stringResource(R.string.sign_in_brand),
            body = stringResource(
                if (screen.locked == null) R.string.sign_in_instance_prompt else R.string.sign_in_instance_locked_prompt
            ),
            titleTag = InstanceScreenTags.TITLE
        )
        screen.locked?.let { LockedNotice() }
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
            // Why: an address a managed configuration sets is not the person's to edit, so it is drawn as text,
            // not as a field that only looks disabled.
            if (screen.locked != null) {
                LockedAddress(screen.locked)
            } else {
                AddressField(address, fault, screen.busy, onTyped = { typed = it }, onGo = { onContinue(address) })
            }
            AppButton(
                text = stringResource(R.string.sign_in_instance_discover),
                onClick = { onContinue(address) },
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(InstanceScreenTags.DISCOVER),
                options = ButtonOptions(loading = screen.busy)
            )
        }
        if (fault != null && !fault.isAboutTheAddress) {
            ErrorState(
                title = stringResource(R.string.sign_in_instance_failed_title),
                body = fault.message().text(),
                retry = UiAction(stringResource(R.string.sign_in_instance_try_again)) { onContinue(address) },
                bodyModifier = Modifier.testTag(InstanceScreenTags.ERROR)
            )
        }
    }
}

@Composable
private fun AddressField(address: String, fault: Fault?, busy: Boolean, onTyped: (String) -> Unit, onGo: () -> Unit) {
    AppTextField(
        value = address,
        onValueChange = onTyped,
        label = stringResource(R.string.sign_in_instance_address_label),
        options = FieldOptions(
            placeholder = stringResource(R.string.sign_in_instance_address_placeholder),
            helper = stringResource(R.string.sign_in_instance_address_helper),
            error = fault?.takeIf { it.isAboutTheAddress }?.message()?.text(),
            enabled = !busy,
            keyboardOptions = KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                keyboardType = KeyboardType.Uri,
                imeAction = ImeAction.Go
            ),
            keyboardActions = KeyboardActions(onGo = { onGo() }),
            inputModifier = Modifier.testTag(InstanceScreenTags.ADDRESS),
            errorModifier = Modifier.testTag(InstanceScreenTags.ERROR)
        )
    )
}

/** The address a managed configuration set, as text: its label, then the address itself. */
@Composable
private fun LockedAddress(locked: String) {
    Column(
        modifier = Modifier.semantics(mergeDescendants = true) {},
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        Text(
            text = stringResource(R.string.sign_in_instance_address_label),
            style = MaterialTheme.typography.titleSmall,
            color = MaterialTheme.colorScheme.onSurface
        )
        Text(
            text = locked,
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.testTag(InstanceScreenTags.ADDRESS)
        )
    }
}

@Composable
private fun LockedNotice() {
    Notice(
        tone = NoticeTone.Info,
        icon = AppIcons.Lock,
        title = stringResource(R.string.sign_in_instance_locked_title),
        body = stringResource(R.string.sign_in_instance_locked_body),
        modifier = Modifier.testTag(InstanceScreenTags.LOCKED)
    )
}

@Composable
private fun LibraryVersionLines(versions: LibraryVersions) {
    Column(
        modifier = Modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        VersionLine(
            label = stringResource(R.string.sign_in_instance_library_version_label),
            version = versions.library,
            tag = InstanceScreenTags.LIBRARY_VERSION
        )
        VersionLine(
            label = stringResource(R.string.sign_in_instance_core_version_label),
            version = versions.core,
            tag = InstanceScreenTags.CORE_VERSION
        )
    }
}

@Composable
private fun VersionLine(label: String, version: String, tag: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Text(
            text = version,
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.testTag(tag)
        )
    }
}
