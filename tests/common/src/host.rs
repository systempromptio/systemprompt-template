//! An in-process `ExtensionContext` for tests that need a `HostContext`.
//!
//! Production builds a `HostContext` from the context core hands an extension
//! at boot. Tests build the same value from [`TestHost`]: a profile parsed from
//! YAML whose services path is the chosen services root, a `Config` derived
//! from that profile's URLs, a services view resolved from a supplied or loaded
//! `ServicesConfig`, an in-memory secret store, a freshly generated token
//! authority, and either a subject source with no dimensions or the registered
//! subject-attribute providers over a test database.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use systemprompt::extension::{Extension, ExtensionContext};
use systemprompt::identifiers::{InstanceId, UserId};
use systemprompt::loader::{ConfigLoader, ServicesState};
use systemprompt::manifest::profile::{
    ConfigPlanesConfig, ContentNegotiationConfig, NodeRole, RateLimitsConfig, RetentionConfig,
    SecurityHeadersConfig, ShutdownConfig,
};
use systemprompt::manifest::services::ServicesView;
use systemprompt::manifest::services::root::ActiveServicesRoot;
use systemprompt::manifest::{Config, Profile, ServicesConfig};
use systemprompt::models::auth::TokenAuthority;
use systemprompt::governance::authz::{AuthzHookContext, NullAuditSink, SubjectProviderSet};
use systemprompt::models::authz::{
    SubjectAttributeSource, SubjectSourceHandle, SubjectAttributes, SubjectDimension, SubjectSourceError,
};
use systemprompt::security::DeploymentTokenAuthority;
use systemprompt::security::keys::{RsaSigningKey, SigningKeys};
use systemprompt::traits::{
    BackgroundTasks, ConfigProvider, DatabaseHandle, Dependencies, ExtensionSecret, FileStorage,
    ProviderTokenCache, ReloadOutcome, SECRET_SEED_BYTES, SecretStore, SecretStoreError,
    SecretsStatus,
};
use systemprompt_web_shared::HostContext;

pub fn write_services_tree(root: &Path, files: &[(&str, &str)]) {
    for (relative, body) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create services fixture dir");
        }
        std::fs::write(&path, body).expect("write services fixture file");
    }
    let config = root.join("config/config.yaml");
    if !config.exists() {
        std::fs::create_dir_all(root.join("config")).expect("create services config dir");
        std::fs::write(&config, "{}\n").expect("write services config");
    }
}

pub const TEST_EXTERNAL_URL: &str = "https://host.test";

pub struct TestHost {
    services_root: PathBuf,
    services: Option<ServicesConfig>,
    external_url: String,
    secrets: HashMap<String, String>,
    master_key: Option<[u8; SECRET_SEED_BYTES]>,
    subjects_pool: Option<Arc<sqlx::PgPool>>,
}

impl TestHost {
    #[must_use]
    pub fn new(services_root: impl Into<PathBuf>) -> Self {
        Self {
            services_root: services_root.into(),
            services: None,
            external_url: TEST_EXTERNAL_URL.to_owned(),
            secrets: HashMap::new(),
            master_key: Some([7; SECRET_SEED_BYTES]),
            subjects_pool: None,
        }
    }

    #[must_use]
    pub fn repo_services() -> Self {
        Self::new(crate::repo_path("services"))
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::new(std::env::temp_dir().join("template-tests-no-services"))
    }

    #[must_use]
    pub fn services(mut self, services: ServicesConfig) -> Self {
        self.services = Some(services);
        self
    }

    #[must_use]
    pub fn external_url(mut self, url: &str) -> Self {
        url.clone_into(&mut self.external_url);
        self
    }

    #[must_use]
    pub fn secret(mut self, name: &str, value: &str) -> Self {
        self.secrets.insert(name.to_owned(), value.to_owned());
        self
    }

    #[must_use]
    pub fn subjects_from(mut self, pool: Arc<sqlx::PgPool>) -> Self {
        self.subjects_pool = Some(pool);
        self
    }

    #[must_use]
    pub const fn without_master_key(mut self) -> Self {
        self.master_key = None;
        self
    }

    #[must_use]
    pub fn context(self) -> TestExtensionContext {
        let profile = Arc::new(test_profile(&self.services_root, &self.external_url));
        let services = self.services.unwrap_or_else(|| {
            let config = self.services_root.join("config/config.yaml");
            if config.is_file() {
                ConfigLoader::load_from_path(&config, Some(&profile))
                    .unwrap_or_else(|e| panic!("load {}: {e}", config.display()))
            } else {
                ServicesConfig::default()
            }
        });
        let state =
            ServicesState::from_config(&profile, services).expect("the services config resolves");
        let config = Arc::new(test_config(&profile, &self.external_url));
        let secrets: Arc<dyn SecretStore> = Arc::new(MemorySecrets {
            values: self.secrets,
            master_key: self.master_key,
        });
        let subjects: Arc<dyn SubjectAttributeSource> = match self.subjects_pool {
            Some(pool) => Arc::new(SubjectProviderSet::discover(&AuthzHookContext {
                pool,
                sink: Arc::new(NullAuditSink),
                services: state.view(),
                subjects: SubjectSourceHandle::default(),
                secrets: Arc::clone(&secrets),
            })),
            None => Arc::new(NoSubjects),
        };
        TestExtensionContext {
            tokens: token_authority(&config.jwt_issuer),
            root: ActiveServicesRoot::baked(&profile),
            profile,
            config,
            services: state.view(),
            secrets,
            subjects,
        }
    }

    #[must_use]
    pub fn build(self) -> HostContext {
        HostContext::from_extension(&self.context())
    }
}

fn test_profile(services_root: &Path, external_url: &str) -> Profile {
    let root = services_root.display();
    let yaml = format!(
        r"name: test
display_name: Template Test Profile
target: local
site:
  name: testsite
  github_link: null
database:
  type: postgres
  external_db_access: false
server:
  host: 127.0.0.1
  port: 8080
  external_url: {external_url}
paths:
  system: {root}
  services: {root}
  bin: {root}
  storage: {root}
security:
  jwt_access_token_expiration: 3600
  jwt_refresh_token_expiration: 86400
  jwt_audiences:
    - api
  signing_key_path: signing_key.pem
rate_limits:
  disabled: true
system_admin:
  username: testadmin
  email: testadmin@localhost.localdomain
"
    );
    Profile::from_yaml(&yaml, &services_root.join("profile.yaml"))
        .unwrap_or_else(|e| panic!("the test profile parses: {e}"))
}

fn test_config(profile: &Profile, external_url: &str) -> Config {
    let services = profile.paths.services.clone();
    Config {
        instance_id: InstanceId::new("template-tests"),
        max_concurrent_streams: 16,
        role: NodeRole::All,
        advertise_url: None,
        max_in_flight: None,
        shutdown: ShutdownConfig::default(),
        sitename: "testsite".to_owned(),
        database_type: "postgres".to_owned(),
        database_url: "postgres://unused".to_owned(),
        database_write_url: None,
        database_session_url: None,
        github_link: String::new(),
        github_token: None,
        system_path: services.clone(),
        services_path: services.clone(),
        bin_path: services.clone(),
        skills_path: format!("{services}/skills"),
        settings_path: services.clone(),
        content_config_path: format!("{services}/content/config.yaml"),
        geoip_database_path: None,
        web_path: services.clone(),
        web_config_path: format!("{services}/web/config.yaml"),
        web_metadata_path: format!("{services}/web/metadata.yaml"),
        host: "127.0.0.1".to_owned(),
        port: 0,
        metrics_port: None,
        api_server_url: external_url.to_owned(),
        api_internal_url: external_url.to_owned(),
        api_external_url: external_url.to_owned(),
        jwt_issuer: external_url.to_owned(),
        jwt_access_token_expiration: 3_600,
        jwt_refresh_token_expiration: 86_400,
        jwt_audiences: vec![],
        allowed_resource_audiences: vec![],
        trusted_issuers: vec![],
        id_jag_ttl_secs: 300,
        signing_key_path: PathBuf::from("signing_key.pem"),
        use_https: true,
        rate_limits: RateLimitsConfig::default(),
        retention: RetentionConfig::default(),
        planes: ConfigPlanesConfig::default(),
        cors_allowed_origins: vec![],
        trusted_proxies: vec![],
        is_cloud: false,
        content_negotiation: ContentNegotiationConfig::default(),
        security_headers: SecurityHeadersConfig::default(),
        allow_dynamic_client_registration: false,
        allow_registration: false,
        api_key_max_lifetime_days: None,
        login_page_url: None,
        system_admin_username: "testadmin".to_owned(),
        system_admin_email: None,
    }
}

fn token_authority(issuer: &str) -> Arc<dyn TokenAuthority> {
    static KEY_PEM: OnceLock<String> = OnceLock::new();
    let pem = KEY_PEM.get_or_init(|| {
        RsaSigningKey::generate()
            .expect("generate a test signing key")
            .to_pkcs8_pem()
            .expect("encode the test signing key")
    });
    let rsa = RsaSigningKey::from_pkcs8_pem(pem).expect("decode the test signing key");
    let keys = SigningKeys::new(rsa, &[0; 32]).expect("build the test signing keys");
    Arc::new(DeploymentTokenAuthority::new(keys, issuer))
}

pub struct TestExtensionContext {
    profile: Arc<Profile>,
    config: Arc<Config>,
    services: ServicesView,
    root: ActiveServicesRoot,
    secrets: Arc<dyn SecretStore>,
    tokens: Arc<dyn TokenAuthority>,
    subjects: Arc<dyn SubjectAttributeSource>,
}

impl TestExtensionContext {
    #[must_use]
    pub fn host(&self) -> HostContext {
        HostContext::from_extension(self)
    }
}

impl ExtensionContext for TestExtensionContext {
    fn system_owner_id(&self) -> UserId {
        UserId::new("template-test-owner")
    }

    fn config(&self) -> Arc<dyn ConfigProvider> {
        Arc::new(NoConfig)
    }

    fn profile(&self) -> Arc<Profile> {
        Arc::clone(&self.profile)
    }

    fn app_config(&self) -> Arc<Config> {
        Arc::clone(&self.config)
    }

    fn services_root(&self) -> ActiveServicesRoot {
        self.root.clone()
    }

    fn token_authority(&self) -> Arc<dyn TokenAuthority> {
        Arc::clone(&self.tokens)
    }

    fn database(&self) -> Arc<dyn DatabaseHandle> {
        Arc::new(NoDatabase)
    }

    fn file_storage(&self) -> Arc<dyn FileStorage> {
        panic!("the test extension context has no file storage")
    }

    fn instance_id(&self) -> InstanceId {
        self.config.instance_id.clone()
    }

    fn background_tasks(&self) -> BackgroundTasks {
        BackgroundTasks::new()
    }

    fn secrets(&self) -> Arc<dyn SecretStore> {
        Arc::clone(&self.secrets)
    }

    fn dependencies(&self) -> Dependencies {
        Dependencies::new()
    }

    fn get_extension(&self, _id: &str) -> Option<Arc<dyn Extension>> {
        None
    }

    fn services(&self) -> ServicesView {
        self.services.clone()
    }

    fn subject_attributes(&self) -> Arc<dyn SubjectAttributeSource> {
        Arc::clone(&self.subjects)
    }

    fn provider_tokens(&self) -> Arc<dyn ProviderTokenCache> {
        Arc::new(NoProviderTokens)
    }
}

#[derive(Debug)]
struct NoConfig;

impl ConfigProvider for NoConfig {
    fn get(&self, _key: &str) -> Option<String> {
        None
    }

    fn database_url(&self) -> &str {
        "postgres://unused"
    }

    fn system_path(&self) -> &str {
        "/tmp"
    }

    fn api_port(&self) -> u16 {
        0
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[derive(Debug)]
struct NoDatabase;

impl DatabaseHandle for NoDatabase {
    fn is_connected(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[derive(Debug)]
struct NoProviderTokens;

impl ProviderTokenCache for NoProviderTokens {
    fn into_any(self: Arc<Self>) -> Arc<dyn std::any::Any + Send + Sync> {
        self
    }
}

#[derive(Debug)]
pub struct NoSubjects;

#[async_trait::async_trait]
impl SubjectAttributeSource for NoSubjects {
    fn dimensions(&self) -> &[SubjectDimension] {
        &[]
    }

    async fn values_for(
        &self,
        _user: &UserId,
        dimension: &SubjectDimension,
    ) -> Result<Vec<String>, SubjectSourceError> {
        Err(SubjectSourceError::UnknownDimension(
            dimension.rule_type.as_str().to_owned(),
        ))
    }

    async fn resolve_all(&self, _user: &UserId) -> Result<SubjectAttributes, SubjectSourceError> {
        Ok(SubjectAttributes::new())
    }
}

#[derive(Debug)]
struct MemorySecrets {
    values: HashMap<String, String>,
    master_key: Option<[u8; SECRET_SEED_BYTES]>,
}

#[async_trait::async_trait]
impl SecretStore for MemorySecrets {
    fn secret(&self, name: &str) -> Option<ExtensionSecret> {
        self.values
            .get(name)
            .map(|v| ExtensionSecret::new(v.clone()))
    }

    fn key_names(&self) -> Result<Vec<String>, SecretStoreError> {
        Ok(self.values.keys().cloned().collect())
    }

    fn manifest_signing_secret_seed(&self) -> Result<[u8; SECRET_SEED_BYTES], SecretStoreError> {
        Ok([0; SECRET_SEED_BYTES])
    }

    fn encryption_master_key(&self) -> Result<[u8; SECRET_SEED_BYTES], SecretStoreError> {
        self.master_key.ok_or_else(|| {
            SecretStoreError::new(
                "no encryption master key is provisioned",
                std::io::Error::from(std::io::ErrorKind::NotFound),
            )
        })
    }

    fn status(&self) -> SecretsStatus {
        SecretsStatus {
            source: "memory".to_owned(),
            generation: 0,
            initialised_at: chrono::Utc::now(),
            last_reload_at: None,
            last_error: None,
        }
    }

    fn refresh_interval(&self) -> Option<std::time::Duration> {
        None
    }

    async fn reload(&self) -> Result<ReloadOutcome, SecretStoreError> {
        Ok(ReloadOutcome {
            generation: 0,
            changed_keys: Vec::new(),
            swapped: false,
        })
    }
}
