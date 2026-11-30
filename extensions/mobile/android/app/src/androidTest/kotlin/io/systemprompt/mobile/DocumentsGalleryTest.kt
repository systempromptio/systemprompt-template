package io.systemprompt.mobile

import android.graphics.Bitmap
import android.os.SystemClock
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.feature.documents.CommentDraft
import io.systemprompt.mobile.feature.documents.ComposerActions
import io.systemprompt.mobile.feature.documents.DocumentActions
import io.systemprompt.mobile.feature.documents.DocumentDetailScreen
import io.systemprompt.mobile.feature.documents.DocumentListScreen
import io.systemprompt.mobile.feature.documents.DocumentScreen
import io.systemprompt.mobile.feature.documents.DocumentsTags
import io.systemprompt.mobile.feature.documents.ListActions
import io.systemprompt.mobile.feature.documents.Stale
import java.io.File
import java.time.Instant
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.DocumentListSnapshot
import uniffi.systemprompt_mobile.DriveAnchor
import uniffi.systemprompt_mobile.DriveComment
import uniffi.systemprompt_mobile.DriveDetail
import uniffi.systemprompt_mobile.DriveDocument
import uniffi.systemprompt_mobile.DriveFolder
import uniffi.systemprompt_mobile.DriveRevision
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.TransportFailure

/**
 * The documents states the scripted instance cannot put the app in (a listing or a read still loading, one that
 * failed, one gone stale, folders and more held than listed, a comment in flight, a comment refused), drawn from
 * the snapshot the library would report, in both themes. Each asserts what it draws; with the runner argument
 * `documentsGallery` set, each is also captured (the screenshot tour's documents part pulls them).
 */
@RunWith(AndroidJUnit4::class)
class DocumentsGalleryTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun listStatesTheInstanceCannotScript() = themes { theme ->
        list(listing(FeaturePhase.Loading))
        shows(DocumentsTags.LIST_LOADING)
        capture("documents.list", "loading", theme)

        list(listing(FeaturePhase.Error(offline)))
        shows(DocumentsTags.LIST_ERROR)
        capture("documents.list", "error", theme)

        list(listing(FeaturePhase.Stale(since, offline), listOf(plan, notes)))
        shows(DocumentsTags.STALE)
        capture("documents.list", "stale", theme)

        list(listing(FeaturePhase.Content, listOf(plan, notes)).copy(folders = listOf(folder), hasNextPage = true))
        shows(DocumentsTags.FOLDERS)
        shows(DocumentsTags.LIST_MORE)
        capture("documents.list", "more", theme)
    }

    @Test
    fun documentStatesTheInstanceCannotScript() = themes { theme ->
        document(DocumentScreen.Loading)
        shows(DocumentsTags.DOCUMENT_LOADING)
        capture("documents.document", "loading", theme)

        document(DocumentScreen.Failed(FeatureFault.Protocol(PROTOCOL_STATUS)))
        shows(DocumentsTags.DOCUMENT_ERROR)
        capture("documents.document", "error", theme)

        document(shown(stale = Stale(since, offline)))
        shows(DocumentsTags.STALE)
        capture("documents.document", "stale", theme)

        document(shown(commenting = true), CommentDraft("Agreed, ship on Thursday."))
        shows(DocumentsTags.COMMENTING)
        capture("documents.document", "commenting", theme)

        document(shown(fault = FeatureFault.Forbidden(null)), CommentDraft("Agreed, ship on Thursday."))
        shows(DocumentsTags.COMMENT_FAULT)
        capture("documents.document", "comment_refused", theme)
    }

    private val content = mutableStateOf<@Composable () -> Unit>({})
    private val dark = mutableStateOf(false)

    private fun themes(body: (String) -> Unit) {
        compose.setContent {
            AppTheme(darkTheme = dark.value) {
                Surface(
                    modifier = Modifier
                        .fillMaxSize()
                        .semantics { testTagsAsResourceId = true },
                    color = MaterialTheme.colorScheme.surface
                ) { content.value() }
            }
        }
        // Why: the test's window is shown after setContent returns; the first capture of a run came back blank.
        compose.waitForIdle()
        SystemClock.sleep(WINDOW_SHOWN_MILLIS)
        listOf(false to "light", true to "dark").forEach { (isDark, theme) ->
            compose.runOnIdle { dark.value = isDark }
            body(theme)
        }
    }

    private fun list(state: DocumentListSnapshot) = draw {
        DocumentListScreen(state, refreshing = false, actions = ListActions({}, {}, {}, onBack = {}, onNextPage = {}))
    }

    private fun document(screen: DocumentScreen, draft: CommentDraft = CommentDraft()) = draw {
        DocumentDetailScreen(screen, draft, DocumentActions({}, {}, onBack = {}), ComposerActions({}, {}, {}, {}))
    }

    private fun draw(next: @Composable () -> Unit) {
        compose.runOnIdle { content.value = next }
        compose.waitForIdle()
    }

    private fun shows(tag: String) {
        compose.onNodeWithTag(tag, useUnmergedTree = true).assertExists()
    }

    private fun capture(screen: String, name: String, theme: String) {
        val out = InstrumentationRegistry.getArguments().getString("documentsGallery") ?: return
        // Why: the window posts its first frame after the composition is idle; a screenshot taken before it is blank.
        compose.waitForIdle()
        SystemClock.sleep(FRAME_SETTLE_MILLIS)
        val shot = InstrumentationRegistry.getInstrumentation().uiAutomation.takeScreenshot() ?: return
        val directory = File(InstrumentationRegistry.getInstrumentation().targetContext.getExternalFilesDir(null), out)
        directory.mkdirs()
        File(directory, "$screen--$name--$theme.png").outputStream().use {
            shot.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it)
        }
    }

    private fun listing(phase: FeaturePhase, documents: List<DriveDocument> = emptyList()) = DocumentListSnapshot(
        phase = phase,
        query = null,
        folder = null,
        folders = emptyList(),
        documents = documents,
        hasNextPage = false,
        people = emptyList(),
        peopleFault = null,
        refreshedAt = null
    )

    private fun shown(commenting: Boolean = false, fault: FeatureFault? = null, stale: Stale? = null) =
        DocumentScreen.Shown(detail, listOf(question), commenting, fault, stale)

    private companion object {
        const val PNG_QUALITY = 100
        const val FRAME_SETTLE_MILLIS = 500L
        const val WINDOW_SHOWN_MILLIS = 2_000L
        const val PROTOCOL_STATUS: UShort = 502u
        val since: Instant = Instant.parse("2026-11-28T10:05:00Z")
        val offline = FeatureFault.Network(TransportFailure.Connect)

        fun drive(id: String, name: String, size: ULong) = DriveDocument(
            id = id,
            folderId = null,
            name = name,
            format = "markdown",
            mimeType = "text/markdown",
            headRevisionId = "9a8b7c6d-5e4f-4a3b-8c2d-1e0f9a8b7c6d",
            templateId = null,
            ownerUserId = "scripted-user",
            createdAt = "2026-11-28T09:00:00Z",
            updatedAt = "2026-11-28T09:30:00Z",
            sizeBytes = size,
            myAccess = "owner"
        )

        val plan = drive("3c4d5e6f-7a8b-4c9d-8e0f-1a2b3c4d5e6f", "Release plan", 2048u)
        val notes = drive("5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d", "Meeting notes", 512u)
        val folder = DriveFolder(
            id = "2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e",
            parentId = null,
            name = "Plans",
            ownerUserId = "scripted-user",
            agentEditPolicy = null,
            createdAt = "2026-11-20T09:00:00Z",
            updatedAt = "2026-11-28T09:30:00Z"
        )
        val detail = DriveDetail(
            document = plan,
            head = DriveRevision(
                id = "9a8b7c6d-5e4f-4a3b-8c2d-1e0f9a8b7c6d",
                documentId = plan.id,
                parentRevisionId = null,
                contentSha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
                authorUserId = "scripted-user",
                actorKind = "user",
                originKind = "edit",
                message = "Add the rollout steps",
                createdAt = "2026-11-28T09:30:00Z"
            ),
            myAccess = "owner",
            folderPath = "/Plans"
        )
        val question = DriveComment(
            id = "6e5d4c3b-2a19-4f8e-9d7c-6b5a4f3e2d1c",
            anchor = DriveAnchor(node = "p1", find = "first step"),
            authorUserId = "scripted-user",
            body = "Is this the first step, or does the freeze come before it?",
            parentId = null,
            createdAt = "2026-11-28T09:40:00Z",
            resolvedAt = null,
            resolvedBy = null
        )
    }
}
