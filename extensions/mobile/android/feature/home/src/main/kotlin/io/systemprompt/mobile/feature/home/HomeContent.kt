package io.systemprompt.mobile.feature.home

import androidx.annotation.PluralsRes
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.RunStatus
import uniffi.systemprompt_mobile.HomeSnapshot

/** A line of text a row shows: the library's own text, or a string of the catalogue. */
sealed interface RowText {
    data class Raw(val value: String) : RowText

    data class Res(@param:StringRes val id: Int, val args: List<String> = emptyList()) : RowText

    data class Plural(@param:PluralsRes val id: Int, val count: Int) : RowText
}

@Composable
internal fun RowText.text(): String = when (this) {
    is RowText.Raw -> value

    is RowText.Res -> when (args.size) {
        0 -> stringResource(id)
        1 -> stringResource(id, args[0])
        else -> stringResource(id, args[0], args[1])
    }

    is RowText.Plural -> pluralStringResource(id, count, count)
}

/** One item home shows, and the route it opens. */
data class HomeRow(
    val key: String,
    val title: RowText,
    val supporting: RowText? = null,
    val status: RunStatus? = null,
    @param:StringRes val statusLabel: Int? = null,
    val route: String? = null
)

/** The parts of home, in the order they are drawn. */
enum class HomeSectionKind(@param:StringRes val title: Int, val icon: ImageVector, val tag: String) {
    Approvals(R.string.home_section_approvals, AppIcons.Approval, "shell.home.approvals"),
    Runs(R.string.home_section_runs, AppIcons.Runs, "shell.home.runs"),
    Agents(R.string.home_section_agents, AppIcons.Chat, "shell.home.agents"),
    Inbox(R.string.home_section_inbox, AppIcons.Inbox, "shell.home.inbox")
}

/** A part of home with what it holds; a part whose feature is absent or not loaded is not drawn. */
data class HomeSection(val kind: HomeSectionKind, val rows: List<HomeRow>)

/**
 * One part of home: what one compiled feature's part of [HomeSnapshot] shows. Each lives in a source directory
 * of its own (src/part/<feature>), compiled only when the feature is in the build; an absent feature's
 * directory (src/absent/<feature>) declares the part as null.
 */
fun interface HomePart {
    fun section(snapshot: HomeSnapshot): HomeSection?
}

/** Every part this build compiles, in the order home draws them. */
internal val homeParts: List<HomePart> = listOfNotNull(approvalsPart, runsPart, agentsPart, inboxPart)

/** The sections [snapshot] holds, in drawing order; an empty one is dropped. */
fun homeSections(snapshot: HomeSnapshot): List<HomeSection> =
    homeParts.mapNotNull { it.section(snapshot) }.filter { it.rows.isNotEmpty() }
