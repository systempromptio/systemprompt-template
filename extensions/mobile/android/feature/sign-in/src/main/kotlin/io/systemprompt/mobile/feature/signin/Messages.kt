package io.systemprompt.mobile.feature.signin

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.PhoneFeature
import uniffi.systemprompt_mobile.SignInFault
import uniffi.systemprompt_mobile.SyncFault
import uniffi.systemprompt_mobile.VaultFailure

/** Whether the fault is about what was typed in the address field, so the field shows it. */
val Fault.isAboutTheAddress: Boolean
    get() = when (this) {
        is Fault.OfSignIn -> fault == SignInFault.UnusableAddress || fault is SignInFault.Locked
        is Fault.OfAction -> fault == ActionFault.CleartextRefused || fault == ActionFault.ManagedLock
    }

/** The message a fault is drawn as; [pairing] words a refusal as the pairing code's. */
fun Fault.message(pairing: Boolean = false): Message = when (this) {
    is Fault.OfSignIn -> fault.message(pairing)
    is Fault.OfAction -> fault.message()
}

private fun ActionFault.message(): Message = when (this) {
    ActionFault.CleartextRefused -> Message(R.string.sign_in_error_cleartext_refused)
    ActionFault.ManagedLock -> Message(R.string.sign_in_error_managed_lock)
    is ActionFault.Internal -> Message(R.string.sign_in_error_internal, listOf(correlationId))
    ActionFault.Unexpected -> Message(R.string.sign_in_error_unexpected)
}

private fun SignInFault.message(pairing: Boolean): Message = when (this) {
    SignInFault.UnusableAddress -> Message(R.string.sign_in_error_unusable_address)

    SignInFault.NotAnInstance -> Message(R.string.sign_in_error_not_an_instance)

    SignInFault.Unreachable -> Message(R.string.sign_in_error_unreachable)

    SignInFault.Incompatible -> Message(R.string.sign_in_error_incompatible)

    is SignInFault.Locked -> Message(R.string.sign_in_error_locked, listOf(instance))

    SignInFault.OutOfStep -> Message(R.string.sign_in_error_out_of_step)

    SignInFault.ForeignRedirect -> Message(R.string.sign_in_error_foreign_redirect)

    SignInFault.CodeExpired, SignInFault.CodeRejected, is SignInFault.RateLimited -> codeMessage()

    SignInFault.Refused ->
        Message(if (pairing) R.string.sign_in_error_pairing_refused else R.string.sign_in_error_refused)

    is SignInFault.Passkey, is SignInFault.Vault, SignInFault.NothingKept, is SignInFault.CertificateRefused ->
        deviceMessage()
}

/** The message a fault of the device or the platform (passkey, vault, certificate) is drawn as. */
private fun SignInFault.deviceMessage(): Message = when (this) {
    is SignInFault.Passkey -> Message(R.string.sign_in_error_passkey)
    is SignInFault.Vault -> failure.message()
    SignInFault.NothingKept -> Message(R.string.sign_in_error_unexpected)
    is SignInFault.CertificateRefused -> refusal.message()
    else -> Message(R.string.sign_in_error_unexpected)
}

private fun VaultFailure.message(): Message = when (this) {
    VaultFailure.UNAVAILABLE -> Message(R.string.sign_in_error_vault_unavailable)
    VaultFailure.UNREADABLE -> Message(R.string.sign_in_error_vault_unreadable)
    VaultFailure.WRITE -> Message(R.string.sign_in_error_vault_write)
}

/** The message a refused pairing code is drawn as. */
private fun SignInFault.codeMessage(): Message = when (this) {
    SignInFault.CodeExpired -> Message(R.string.sign_in_error_code_expired)

    SignInFault.CodeRejected -> Message(R.string.sign_in_error_code_rejected)

    is SignInFault.RateLimited -> retryAfterSecs?.let {
        Message(R.string.sign_in_error_rate_limited_after, listOf(it.toString()))
    } ?: Message(R.string.sign_in_error_rate_limited)

    else -> Message(R.string.sign_in_error_refused)
}

/** The message a refused certificate is drawn as. */
fun CertificateRefusal.message(): Message = when (this) {
    CertificateRefusal.UNTRUSTED -> Message(R.string.sign_in_error_certificate_untrusted)
    CertificateRefusal.HOSTNAME_MISMATCH -> Message(R.string.sign_in_error_certificate_hostname)
    CertificateRefusal.EXPIRED -> Message(R.string.sign_in_error_certificate_expired)
    CertificateRefusal.OTHER -> Message(R.string.sign_in_error_certificate_other)
}

/** The message a failed sync is drawn as. */
fun SyncFault.message(): Message = when (this) {
    SyncFault.Unreachable -> Message(R.string.sign_in_sync_error_unreachable)
    SyncFault.SignatureInvalid -> Message(R.string.sign_in_sync_error_signature)
    SyncFault.Incompatible -> Message(R.string.sign_in_sync_error_incompatible)
    SyncFault.Refused -> Message(R.string.sign_in_sync_error_refused)
    is SyncFault.Modes -> Message(R.string.sign_in_sync_error_modes)
    SyncFault.PinUnreadable -> Message(R.string.sign_in_sync_error_pin_unreadable)
    SyncFault.PinUnwritable -> Message(R.string.sign_in_sync_error_pin_unwritable)
}

/** The name a feature of the instance's policy is shown by. */
@StringRes
fun PhoneFeature.title(): Int = when (this) {
    PhoneFeature.CHAT -> R.string.sign_in_feature_chat
    PhoneFeature.RUNS -> R.string.sign_in_feature_runs
    PhoneFeature.APPROVALS -> R.string.sign_in_feature_approvals
    PhoneFeature.INBOX -> R.string.sign_in_feature_inbox
    PhoneFeature.DOCUMENTS -> R.string.sign_in_feature_documents
    PhoneFeature.PREFERENCES -> R.string.sign_in_feature_preferences
    PhoneFeature.ATTACHMENTS -> R.string.sign_in_feature_attachments
    PhoneFeature.DICTATION -> R.string.sign_in_feature_dictation
}

/** [instant] as the device shows a date and time, in its zone and locale. */
fun formatInstant(instant: Instant): String =
    DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM).withZone(ZoneId.systemDefault()).format(instant)
