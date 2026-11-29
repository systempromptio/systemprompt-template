package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.feature.api.Routes

/** Home's approvals part: each pending approval, opening its request. */
internal val approvalsPart: HomePart? = HomePart { snapshot ->
    snapshot.pendingApprovals?.let { pending ->
        HomeSection(
            HomeSectionKind.Approvals,
            pending.map { approval ->
                HomeRow(
                    key = approval.callId,
                    title = RowText.Raw(approval.summary),
                    supporting = RowText.Res(R.string.home_approval_supporting, listOf(approval.agent, approval.tool)),
                    status = RunStatus.Waiting,
                    statusLabel = R.string.home_status_needs_you,
                    route = Routes.approval(approval.callId)
                )
            }
        )
    }
}
