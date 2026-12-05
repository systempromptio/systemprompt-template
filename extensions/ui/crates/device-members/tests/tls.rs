//! The process-wide rustls crypto provider the tests install before they
//! build an HTTP client.

// Why: core's reqwest is built with `rustls-no-provider`, so rustls needs a
// process-wide provider before the first client is built or reqwest panics;
// the desktop host installs ring at start-up.
pub(crate) fn install_crypto_provider() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _installed = rustls::crypto::ring::default_provider().install_default();
    }
}
