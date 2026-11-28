package io.systemprompt.mobile.feature.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import io.systemprompt.mobile.R
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.BrandMark
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.UiAction

/**
 * Sign-in, "enter an instance": the brand, an address, what the instance says about itself, and the
 * library's versions as a quiet footer.
 *
 * The test tags are published as resource ids, so a tool that reads the window from outside the process
 * (uiautomator, the screenshot script) finds the same nodes the instrumented tests do.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
fun InstanceScreen(state: InstanceViewState, onDiscover: (String) -> Unit, modifier: Modifier = Modifier) {
    var address by rememberSaveable { mutableStateOf("") }
    Surface(
        modifier = modifier
            .fillMaxSize()
            .semantics { testTagsAsResourceId = true },
        color = MaterialTheme.colorScheme.surface
    ) {
        BoxWithConstraints(modifier = Modifier.safeDrawingPadding(), contentAlignment = Alignment.TopCenter) {
            Column(
                modifier = Modifier
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .heightIn(min = maxHeight)
                    .padding(horizontal = AppTheme.spacing.x5, vertical = AppTheme.spacing.x6),
                verticalArrangement = Arrangement.SpaceBetween
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x8)) {
                    Header()
                    AddressForm(
                        address = address,
                        onAddressChange = { address = it },
                        discovery = state.discovery,
                        onDiscover = { onDiscover(address) }
                    )
                    DiscoveryResult(state.discovery, onRetry = { onDiscover(address) })
                }
                LibraryVersionLines(state.versions)
            }
        }
    }
}

@Composable
private fun Header() {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        BrandMark(modifier = Modifier.padding(top = AppTheme.spacing.x6, bottom = AppTheme.spacing.x4))
        Text(
            text = stringResource(R.string.app_name),
            style = MaterialTheme.typography.headlineMedium,
            modifier = Modifier
                .testTag(InstanceScreenTags.TITLE)
                .semantics { heading() }
        )
        Text(
            text = stringResource(R.string.sign_in_instance_prompt),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

@Composable
private fun AddressForm(
    address: String,
    onAddressChange: (String) -> Unit,
    discovery: DiscoveryState,
    onDiscover: () -> Unit
) {
    val busy = discovery == DiscoveryState.Discovering
    val invalid = (discovery as? DiscoveryState.Failed)?.takeIf { it.isAboutTheAddress }
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        AppTextField(
            value = address,
            onValueChange = onAddressChange,
            label = stringResource(R.string.sign_in_instance_address_label),
            options = FieldOptions(
                placeholder = stringResource(R.string.sign_in_instance_address_placeholder),
                helper = stringResource(R.string.sign_in_instance_address_helper),
                error = invalid?.let { failureText(it) },
                keyboardOptions = KeyboardOptions(
                    capitalization = KeyboardCapitalization.None,
                    autoCorrectEnabled = false,
                    keyboardType = KeyboardType.Uri,
                    imeAction = ImeAction.Go
                ),
                keyboardActions = KeyboardActions(onGo = { onDiscover() }),
                inputModifier = Modifier.testTag(InstanceScreenTags.ADDRESS),
                errorModifier = Modifier.testTag(InstanceScreenTags.ERROR)
            )
        )
        AppButton(
            text = stringResource(R.string.sign_in_instance_discover),
            onClick = onDiscover,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(InstanceScreenTags.DISCOVER),
            options = ButtonOptions(loading = busy)
        )
    }
}

@Composable
private fun DiscoveryResult(discovery: DiscoveryState, onRetry: () -> Unit) {
    when (discovery) {
        DiscoveryState.Empty -> Unit

        DiscoveryState.Discovering -> Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Text(
                text = stringResource(R.string.sign_in_instance_discovering),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.testTag(InstanceScreenTags.DISCOVERING)
            )
            LoadingSkeleton(rows = 2)
        }

        is DiscoveryState.Found -> FoundInstance(discovery)

        is DiscoveryState.Failed -> if (!discovery.isAboutTheAddress) {
            ErrorState(
                title = stringResource(R.string.sign_in_instance_failed_title),
                body = failureText(discovery),
                retry = UiAction(stringResource(R.string.sign_in_instance_try_again), onRetry),
                bodyModifier = Modifier.testTag(InstanceScreenTags.ERROR)
            )
        }
    }
}

/** An address that is not an instance's is the field's error; every other failure is the instance's. */
private val DiscoveryState.Failed.isAboutTheAddress: Boolean
    get() = message == R.string.sign_in_instance_error_invalid_address

@Composable
private fun failureText(failure: DiscoveryState.Failed): String =
    failure.argument?.let { stringResource(failure.message, it) } ?: stringResource(failure.message)

@Composable
private fun LibraryVersionLines(versions: LibraryVersions) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = AppTheme.spacing.x10),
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
