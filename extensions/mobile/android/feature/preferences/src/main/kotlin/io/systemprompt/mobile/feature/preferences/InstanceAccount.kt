package io.systemprompt.mobile.feature.preferences

import uniffi.systemprompt_mobile.Appearance
import uniffi.systemprompt_mobile.InstanceThemeMode
import uniffi.systemprompt_mobile.SessionUser

/** Who is signed in and to what, as the session reports it: what the account section draws. */
data class InstanceAccount(
    val user: String?,
    val email: String?,
    val instanceName: String?,
    val docsUrl: String?,
    val contactEmail: String?,
    val suggestedTheme: InstanceThemeMode?
)

/** The account section's facts from the session's user, the instance's name and its appearance. */
fun accountOf(user: SessionUser?, instanceName: String?, appearance: Appearance): InstanceAccount = InstanceAccount(
    user = user?.displayName ?: user?.email,
    email = if (user?.displayName != null) user.email else null,
    instanceName = appearance.displayName ?: instanceName,
    docsUrl = appearance.docsUrl?.takeIf { it.isNotBlank() },
    contactEmail = appearance.contactEmail?.takeIf { it.isNotBlank() },
    suggestedTheme = appearance.themeMode
)
