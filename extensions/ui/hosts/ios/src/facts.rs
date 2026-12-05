//! What the Swift shell reads off the device at launch, and the facts the
//! mobile core is opened with from it.

use std::ffi::c_char;

use systemprompt_mobile::{AppBuild, AppFacts, CleartextPolicy, MobilePlatform};

use crate::abi::text_in;

// Why: the Swift shell's struct of the same name: the system's version
// (`UIDevice.systemVersion`), the device's name (`UIDevice.name`) and the
// app's version (`CFBundleShortVersionString`), each NUL-terminated UTF-8.
#[repr(C)]
#[derive(Debug)]
pub(crate) struct SpPhoneFacts {
    pub os_version: *const c_char,
    pub device_name: *const c_char,
    pub app_version: *const c_char,
}

// Why: the device as the instance lists it; a fact the shell left empty
// falls back to what this library knows, so the core still opens.
pub(crate) struct Device {
    os_version: String,
    pub(crate) name: String,
    app_version: String,
}

impl Device {
    pub(crate) fn read(facts: *const SpPhoneFacts) -> Self {
        // SAFETY: the caller passes valid facts, each field a NUL-terminated
        // string or null, or null for none.
        let given = unsafe { facts.as_ref() };
        let field = |pick: fn(&SpPhoneFacts) -> *const c_char, fallback: &str| {
            given
                .map(|facts| text_in(pick(facts)).trim().to_owned())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        Self {
            os_version: field(|facts| facts.os_version, "unknown"),
            name: field(|facts| facts.device_name, "iPhone"),
            app_version: field(|facts| facts.app_version, env!("CARGO_PKG_VERSION")),
        }
    }

    pub(crate) fn facts(&self) -> AppFacts {
        AppFacts {
            app_id: "io.systemprompt.mobile".to_owned(),
            app_version: self.app_version.clone(),
            platform: MobilePlatform::Ios,
            os_version: self.os_version.clone(),
            cleartext: CleartextPolicy {
                build: AppBuild::Release,
                debug_hosts: Vec::new(),
            },
            product_features: Vec::new(),
            host: systemprompt_identifiers::HostId::new("harness"),
        }
    }
}
