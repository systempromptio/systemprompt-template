package io.systemprompt.mobile.feature.documents

import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.TransportFailure

class DocumentsStateTest {
    private val offline = FeatureFault.Network(TransportFailure.Connect)
    private val since = Instant.parse("2026-11-28T10:00:00Z")

    @Test
    fun theListIsDrawnForEachPhaseTheLibraryReports() {
        assertEquals(ListScreen.Loading, listScreen(listSnapshot(FeaturePhase.Loading)))
        assertEquals(ListScreen.Empty(null), listScreen(listSnapshot(FeaturePhase.Empty)))
        assertEquals(ListScreen.Empty("zzz"), listScreen(listSnapshot(FeaturePhase.Empty, query = "zzz")))
        assertEquals(ListScreen.Failed(offline), listScreen(listSnapshot(FeaturePhase.Error(offline))))
        val docs = listOf(document("b", "B.md"), document("a", "A.md"))
        val shown = listScreen(listSnapshot(FeaturePhase.Stale(since, offline), docs)) as ListScreen.Shown
        // The library's order is kept: nothing is sorted here.
        assertEquals(docs, shown.documents)
        assertEquals(Stale(since, offline), shown.stale)
    }

    @Test
    fun aDocumentIsDrawnForEachPhaseAndANotFoundReadIsItsOwnState() {
        assertEquals(DocumentScreen.Loading, documentScreen(documentSnapshot(FeaturePhase.Loading, detail = null)))
        assertEquals(
            DocumentScreen.NotFound,
            documentScreen(documentSnapshot(FeaturePhase.Error(FeatureFault.NotFound("unscripted")), detail = null))
        )
        assertEquals(
            DocumentScreen.Failed(FeatureFault.Forbidden(null)),
            documentScreen(documentSnapshot(FeaturePhase.Error(FeatureFault.Forbidden(null)), detail = null))
        )
        val refused = FeatureFault.PolicyDenied
        val shown = documentScreen(documentSnapshot(commenting = true, fault = refused)) as DocumentScreen.Shown
        assertEquals(true, shown.commenting)
        assertEquals(refused, shown.commentFault)
        assertNull(shown.stale)
    }

    @Test
    fun aReplyNamesTheCommentItAnswersWhenTheThreadHoldsIt() {
        val first = comment("c1")
        val reply = comment("c2", parent = "c1")
        val orphan = comment("c3", parent = "gone")
        val thread = listOf(first, reply, orphan)
        assertEquals(first, parentOf(thread, reply))
        assertNull(parentOf(thread, orphan))
        assertNull(parentOf(thread, first))
    }
}
