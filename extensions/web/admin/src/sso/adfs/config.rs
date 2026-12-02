//! ADFS SSO connection config, loaded from `services/web/config/adfs.yaml`.
//! The two SAML URLs are derived from the profile rather than authored in
//! YAML, so one committed config is correct on every deployment host.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;
use systemprompt_web_shared::config_loader::{ConfigError, load_config_section, parse_section};

// Why: The claim URIs AD FS emits by default for the standard issuance
// templates. An installation whose issuance rules name them differently
// overrides them in `adfs.yaml`.
fn default_email_attribute() -> String {
    "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/emailaddress".to_owned()
}

fn default_name_attribute() -> String {
    "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/name".to_owned()
}

fn default_groups_attribute() -> String {
    "http://schemas.xmlsoap.org/claims/Group".to_owned()
}

// Why: ADFS SSO is the only way a non-operator account comes into existence,
// so this list is one half of the provisioning gate; the group map is the
// other. Operators are created out-of-band with `admin users create` and
// enrol a passkey. No domain is allowed until the operator names the
// directory's own in `allowed_email_domains`: a shipped default would admit
// addresses at a domain nobody on this installation chose.
const fn default_allowed_domains() -> Vec<String> {
    Vec::new()
}

// Why: Default off. An allow-listed domain says an address *could* belong to
// someone who should have access; it does not say anyone approved them. With
// ADFS the approval is the AD group — a login carrying a mapped group is one
// IT has already authorised — so an installation that trusts its group map
// turns this on. Off, SSO only signs in *existing* accounts.
const fn default_auto_provision() -> bool {
    false
}

const fn default_deny_without_group() -> bool {
    true
}

// Why: IdP-initiated sign-in — the user picks this app on the AD FS portal —
// is how most enterprise staff first reach an application. The assertion is
// verified exactly as a solicited one; only the request-id correlation is
// absent.
const fn default_allow_idp_initiated() -> bool {
    true
}

const fn default_clock_skew_seconds() -> u64 {
    120
}

// Why: core serves every contributed provider under its SSO base, so the
// assertion consumer service is core's callback for the `adfs` provider. The
// loader appends these to the profile's external URL when the YAML names
// neither, so the registered relying-party trust and the values sent to AD FS
// are derived from one fact.
pub const METADATA_PATH: &str = "/api/v1/core/sso/adfs/metadata";
// Why: the relying-party identifier the trust is registered under. It is an
// identifier, not a served URL, so it keeps the value it had before the
// endpoints moved under core's SSO base.
pub const ENTITY_ID_PATH: &str = "/saml/metadata";
pub const ACS_PATH: &str = "/api/v1/core/sso/adfs/callback";
pub const START_PATH: &str = "/api/v1/core/sso/adfs/start";

/// ADFS SSO connection config (SAML 2.0 relying party).
///
/// There is no client secret: trust runs on the `IdP`'s published signing
/// certificate, read from the federation metadata file named by
/// `idp_metadata_path` and pinned in the repository.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdfsConfig {
    #[serde(default)]
    pub enabled: bool,
    // Why: Our relying-party identifier — the `<Audience>` the IdP writes into
    // every assertion and the `<Issuer>` of our AuthnRequests. Also the
    // federated-identity `issuer`-side key, together with the IdP entity id.
    // Derived by the loader from the profile's external URL when the YAML
    // leaves it out, so one committed config is correct on every host.
    #[serde(default)]
    pub entity_id: String,
    // Why: Where AD FS posts the assertion; must match the ACS registered on
    // the relying-party trust character for character. Derived from the same
    // external URL as `entity_id`, so the two can never name different hosts.
    #[serde(default)]
    pub acs_url: String,
    // Why: The IdP federation metadata, relative to `services/web/config/`.
    // Committed so the signing certificate is pinned and rotation is a
    // reviewable diff, not a network fetch at sign-in time.
    pub idp_metadata_path: String,
    // Why: Filled by the loader from `idp_metadata_path`; never authored in
    // YAML.
    #[serde(skip)]
    pub idp_metadata_xml: String,
    #[serde(default = "default_allowed_domains")]
    pub allowed_email_domains: Vec<String>,
    #[serde(default = "default_auto_provision")]
    pub auto_provision: bool,
    #[serde(default = "default_email_attribute")]
    pub email_attribute: String,
    #[serde(default = "default_name_attribute")]
    pub name_attribute: String,
    #[serde(default = "default_groups_attribute")]
    pub groups_attribute: String,
    // Why: A login whose assertion carries no group AT ALL gets no session.
    // The AD group is the entitlement; without one there is nothing to grant.
    // A group this file's role map does not name is not a refusal — the DB
    // mapping decides membership, and the member signs in as a plain `user`.
    // Off only for evaluation instances where every domain user is welcome.
    #[serde(default = "default_deny_without_group")]
    pub deny_without_group: bool,
    #[serde(default = "default_allow_idp_initiated")]
    pub allow_idp_initiated: bool,
    #[serde(default = "default_clock_skew_seconds")]
    pub clock_skew_seconds: u64,
    // Why: AD group name → systemprompt roles. Re-projected onto the directory
    // half of `users.roles` on every login, so removing someone from the AD
    // group revokes the role at their next sign-in; roles an admin granted by
    // hand are a separate half and survive.
    #[serde(default)]
    pub group_roles: BTreeMap<String, Vec<String>>,
    // Why: AD group name *glob* → systemprompt roles, for entitlements the
    // directory spreads across many regional groups. Project managers arrive
    // as `Systemprompt-ProjectManagers-UK`, `-India`, `-Europe` and so on;
    // enumerating them here would go stale every time IT adds a region.
    // Applied on top of `group_roles`, never instead of it.
    #[serde(default)]
    pub group_role_patterns: BTreeMap<String, Vec<String>>,
}


// Why: the relying-party identifier and the ACS are the instance's own public
// URLs, and the profile already names that host. Deriving both from
// `api_external_url` keeps one committed `adfs.yaml` correct on every
// deployment and makes it impossible for them to disagree with each other; a
// tracked literal was right on exactly one host and produced AD FS `MSIS7007`
// on all the others. An explicit value still wins, for a trust registered
// against a URL this instance does not serve itself under.
fn derive_saml_urls(config: &mut AdfsConfig, api_external_url: &str) {
    if !config.entity_id.is_empty() && !config.acs_url.is_empty() {
        return;
    }
    let base = api_external_url.trim_end_matches('/');
    if base.is_empty() {
        return;
    }
    if config.entity_id.is_empty() {
        config.entity_id = format!("{base}{}", ENTITY_ID_PATH);
    }
    if config.acs_url.is_empty() {
        config.acs_url = format!("{base}{}", ACS_PATH);
    }
    tracing::info!(
        entity_id = %config.entity_id,
        acs_url = %config.acs_url,
        "Derived ADFS SAML URLs from the profile"
    );
}

pub fn adfs_config(
    services: &Path,
    api_external_url: &str,
) -> Result<Option<Arc<AdfsConfig>>, ConfigError> {
    let filename = "adfs.yaml".to_owned();
    let Some(value) = load_config_section(services, &filename)? else {
        return Ok(None);
    };

    let mut config: AdfsConfig = parse_section(value, &filename)?;

    derive_saml_urls(&mut config, api_external_url);

    // Why: the IdP signing certificate is pinned in the repository as the
    // federation metadata file; a missing file is a config error, not a
    // silent "SSO unavailable".
    if config.enabled {
        let metadata_path = services.join("web/config").join(&config.idp_metadata_path);
        config.idp_metadata_xml =
            std::fs::read_to_string(&metadata_path).map_err(|source| ConfigError::Read {
                path: metadata_path.clone(),
                source,
            })?;
    }

    tracing::info!(
        enabled = config.enabled,
        file = %filename,
        "Loaded ADFS SSO config"
    );

    Ok(Some(Arc::new(config)))
}
