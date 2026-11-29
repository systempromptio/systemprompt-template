package io.systemprompt.mobile.feature.documents

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.PullToRefresh
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.DocumentListSnapshot
import uniffi.systemprompt_mobile.DriveDocument
import uniffi.systemprompt_mobile.DriveFolder

/**
 * documents.list: the person's documents and folders as the library lists them, a search by name, and every
 * phase of the listing (loading, empty, a search that matched nothing, stale with its time, error with a retry,
 * more held than listed); pull to refresh.
 */
@Composable
fun DocumentListScreen(
    state: DocumentListSnapshot,
    refreshing: Boolean,
    actions: ListActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().imePadding().testTag(DocumentsTags.LIST)) {
        AppTopBar(
            title = stringResource(R.string.documents_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.documents_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.documents_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(DocumentsTags.REFRESH)
            )
        }
        PullToRefresh(refreshing = refreshing, onRefresh = actions.onRefresh, modifier = Modifier.weight(1f)) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .align(Alignment.TopCenter)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
            ) {
                SearchBox(query = state.query, onSearch = actions.onSearch)
                ListBody(listScreen(state), actions)
            }
        }
    }
}

/** The search by name: sent when the person asks (the keyboard's search key or the button), never per letter. */
@Composable
private fun SearchBox(query: String?, onSearch: (String?) -> Unit) {
    var text by rememberSaveable(query) { mutableStateOf(query.orEmpty()) }
    val submit = { onSearch(text.ifBlank { null }) }
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        AppTextField(
            value = text,
            onValueChange = { text = it },
            label = stringResource(R.string.documents_search_label),
            options = FieldOptions(
                placeholder = stringResource(R.string.documents_search_placeholder),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { submit() }),
                inputModifier = Modifier.testTag(DocumentsTags.SEARCH)
            )
        )
        AppButton(
            text = stringResource(R.string.documents_search_submit),
            onClick = submit,
            variant = ButtonVariant.Secondary,
            modifier = Modifier.fillMaxWidth().testTag(DocumentsTags.SEARCH_SUBMIT)
        )
        if (query != null) {
            AppButton(
                text = stringResource(R.string.documents_search_clear),
                onClick = {
                    text = ""
                    onSearch(null)
                },
                variant = ButtonVariant.Text,
                modifier = Modifier.fillMaxWidth().testTag(DocumentsTags.SEARCH_CLEAR)
            )
        }
    }
}

@Composable
private fun ListBody(screen: ListScreen, actions: ListActions) {
    when (screen) {
        ListScreen.Loading -> LoadingSkeleton(rows = 4, modifier = Modifier.testTag(DocumentsTags.LIST_LOADING))

        is ListScreen.Empty -> EmptyListing(screen.query, actions)

        is ListScreen.Failed -> ErrorState(
            title = stringResource(R.string.documents_list_error_title),
            body = faultText(screen.fault),
            retry = UiAction(stringResource(R.string.documents_refresh), actions.onRefresh),
            modifier = Modifier.testTag(DocumentsTags.LIST_ERROR)
        )

        is ListScreen.Shown -> Listing(screen, actions)
    }
}

@Composable
private fun EmptyListing(query: String?, actions: ListActions) {
    if (query == null) {
        EmptyState(
            icon = AppIcons.Document,
            title = stringResource(R.string.documents_list_empty_title),
            body = stringResource(R.string.documents_list_empty_body),
            action = UiAction(stringResource(R.string.documents_refresh), actions.onRefresh),
            modifier = Modifier.testTag(DocumentsTags.LIST_EMPTY)
        )
    } else {
        EmptyState(
            icon = AppIcons.Document,
            title = stringResource(R.string.documents_search_empty_title, query),
            body = stringResource(R.string.documents_search_empty_body),
            action = UiAction(stringResource(R.string.documents_search_clear)) { actions.onSearch(null) },
            modifier = Modifier.testTag(DocumentsTags.LIST_SEARCH_EMPTY)
        )
    }
}

@Composable
private fun Listing(screen: ListScreen.Shown, actions: ListActions) {
    screen.stale?.let { StaleBanner(it, actions.onRefresh) }
    if (screen.query != null) {
        Text(
            text = stringResource(R.string.documents_matching, screen.query),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.testTag(DocumentsTags.MATCHING)
        )
    }
    if (screen.folders.isEmpty() && screen.documents.isEmpty()) {
        EmptyListing(screen.query, actions)
    }
    if (screen.folders.isNotEmpty()) Folders(screen.folders)
    if (screen.documents.isNotEmpty()) Documents(screen.documents, actions.onOpen)
    if (screen.hasNextPage) {
        Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.documents_more_title),
            body = stringResource(R.string.documents_more_body),
            modifier = Modifier.testTag(DocumentsTags.LIST_MORE)
        )
    }
}

@Composable
private fun Documents(documents: List<DriveDocument>, onOpen: (String) -> Unit) {
    Column(modifier = Modifier.testTag(DocumentsTags.LIST_CONTENT)) {
        SectionHeader(title = pluralStringResource(R.plurals.documents_count, documents.size, documents.size))
        RowsCard(documents.size) { index ->
            val document = documents[index]
            ListRow(
                title = document.name,
                details = RowDetails(
                    supporting = document.sizeBytes?.let {
                        stringResource(R.string.documents_row_format_size, document.format, sizeText(it))
                    } ?: document.format,
                    secondarySupporting = stringResource(R.string.documents_updated, servedTime(document.updatedAt)),
                    leadingIcon = AppIcons.Document,
                    chevron = true
                ),
                onClick = { onOpen(document.id) },
                modifier = Modifier.testTag(DocumentsTags.row(document.id))
            )
        }
    }
}

/** The folders the instance listed. The library lists them but offers no way into one, so they do not open. */
@Composable
private fun Folders(folders: List<DriveFolder>) {
    Column(modifier = Modifier.testTag(DocumentsTags.FOLDERS)) {
        SectionHeader(title = pluralStringResource(R.plurals.documents_folders, folders.size, folders.size))
        RowsCard(folders.size) { index ->
            val folder = folders[index]
            ListRow(
                title = folder.name,
                details = RowDetails(
                    supporting = stringResource(R.string.documents_updated, servedTime(folder.updatedAt)),
                    leadingIcon = AppIcons.Document,
                    muted = true
                ),
                modifier = Modifier.testTag(DocumentsTags.folder(folder.id))
            )
        }
        Text(
            text = stringResource(R.string.documents_folders_note),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = AppTheme.spacing.x2)
        )
    }
}

@Composable
private fun RowsCard(count: Int, row: @Composable (Int) -> Unit) {
    AppCard(contentPadding = PaddingValues(vertical = AppTheme.spacing.x1)) {
        repeat(count) { index ->
            if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            Column(modifier = Modifier.fillMaxWidth().padding(horizontal = AppTheme.spacing.x4)) { row(index) }
        }
    }
}
