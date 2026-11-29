package io.systemprompt.mobile.feature.signin

/** How the pairing code is being read: the camera (after its rationale, or refused), or typed. */
enum class PairingInput { Rationale, Scanning, Denied, Typing }
