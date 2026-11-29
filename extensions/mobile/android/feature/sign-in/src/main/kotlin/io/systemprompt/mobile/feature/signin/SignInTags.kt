package io.systemprompt.mobile.feature.signin

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object InstanceScreenTags {
    const val TITLE = "root.title"
    const val ADDRESS = "sign_in.instance.address"
    const val DISCOVER = "sign_in.instance.discover"
    const val ERROR = "sign_in.instance.error"
    const val LOCKED = "sign_in.instance.locked"
    const val LIBRARY_VERSION = "sign_in.instance.library_version"
    const val CORE_VERSION = "sign_in.instance.core_version"
}

/** The ids of the other sign-in screens: one per screen, and one per control a test drives. */
object SignInTags {
    const val INSTANCE_SCREEN = "sign_in.instance"
    const val RESTORING = "sign_in.restoring"
    const val BELOW_MINIMUM = "sign_in.instance.below_minimum_version"
    const val UPDATE = "sign_in.instance.update"
    const val OPTIONS = "sign_in.options"
    const val INSTANCE_NAME = "sign_in.options.instance_name"
    const val SIGNED_OUT = "sign_in.options.signed_out"
    const val REFUSED_CREDENTIAL = "sign_in.options.refused_credential"
    const val BROWSER = "sign_in.options.browser"
    const val PAIRING = "sign_in.options.pairing"
    const val PASSKEY = "sign_in.options.passkey"
    const val OPTIONS_ERROR = "sign_in.options.error"
    const val PAIRING_SCREEN = "sign_in.pairing"
    const val PAIRING_CODE = "sign_in.pairing.code"
    const val PAIRING_SUBMIT = "sign_in.pairing.submit"
    const val PAIRING_ERROR = "sign_in.pairing.error"
    const val BROWSER_WAITING = "sign_in.browser"
    const val EXCHANGING = "sign_in.exchanging"
    const val BACK = "sign_in.back"
    const val KEY_PROMPT = "sign_in.key_trust.prompt"
    const val KEY_CHANGED = "sign_in.key_trust.changed_key"
    const val KEY_OFFERED = "sign_in.key_trust.offered"
    const val KEY_PINNED = "sign_in.key_trust.pinned"
    const val KEY_TRUST = "sign_in.key_trust.trust"
    const val KEY_REFUSE = "sign_in.key_trust.refuse"
    const val KEY_REVIEW = "sign_in.key_trust.review"
    const val KEY_CONFIRM = "sign_in.key_trust.confirm"
    const val SYNCING = "sign_in.sync.syncing"
    const val SYNC_ERROR = "sign_in.sync.error"
    const val SYNC_ERROR_MESSAGE = "sign_in.sync.error.message"
    const val SYNC_RETRY = "sign_in.sync.retry"
    const val SYNC_SIGN_OUT = "sign_in.sync.sign_out"
    const val BUILD_REFUSED = "sign_in.sync.build_refused"
}
