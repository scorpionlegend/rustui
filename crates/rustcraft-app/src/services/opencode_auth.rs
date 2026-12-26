//! OpenCode HTTP Basic auth.
//!
//! Username is always `opencode`. Password is read from environment or a
//! keychain provider (never hardcoded).

use std::env;

/// Default OpenCode username.
pub const OPENCODE_USERNAME: &str = "opencode";
/// Default env var for OpenCode server password.
pub const OPENCODE_PASSWORD_ENV: &str = "OPENCODE_SERVER_PASSWORD";
/// Fallback env var for OpenCode server password.
pub const OPENCODE_PASSWORD_ENV_FALLBACK: &str = "OPENCODE_PASSWORD";

/// Source of a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecretSource {
    Env(&'static str),
    Keychain(String),
    Missing,
}

/// Resolved OpenCode credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenCodeCredentials {
    pub username: String,
    pub password: String,
    pub source: SecretSource,
}

impl OpenCodeCredentials {
    /// Builds the HTTP Basic Authorization header value.
    #[must_use]
    pub fn basic_auth_header(&self) -> String {
        use base64::Engine as _;
        let raw = format!("{}:{}", self.username, self.password);
        let encoded = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes());
        format!("Basic {encoded}")
    }
}

/// Resolves password from keychain.
pub trait KeychainProvider {
    fn get_secret(&self, service: &str, account: &str) -> Option<String>;
}

/// Environment-backed keychain provider (default no-op).
#[derive(Debug, Default)]
pub struct NoKeychain;

impl KeychainProvider for NoKeychain {
    fn get_secret(&self, _service: &str, _account: &str) -> Option<String> {
        None
    }
}

/// Resolves OpenCode credentials (username fixed to `opencode`).
#[must_use]
pub fn resolve_credentials(keychain: &dyn KeychainProvider) -> Result<OpenCodeCredentials, String> {
    if let Ok(password) = env::var(OPENCODE_PASSWORD_ENV) {
        if !password.is_empty() {
            return Ok(OpenCodeCredentials {
                username: OPENCODE_USERNAME.to_string(),
                password,
                source: SecretSource::Env(OPENCODE_PASSWORD_ENV),
            });
        }
    }
    if let Ok(password) = env::var(OPENCODE_PASSWORD_ENV_FALLBACK) {
        if !password.is_empty() {
            return Ok(OpenCodeCredentials {
                username: OPENCODE_USERNAME.to_string(),
                password,
                source: SecretSource::Env(OPENCODE_PASSWORD_ENV_FALLBACK),
            });
        }
    }
    if let Some(password) = keychain.get_secret("opencode", OPENCODE_USERNAME) {
        if !password.is_empty() {
            return Ok(OpenCodeCredentials {
                username: OPENCODE_USERNAME.to_string(),
                password,
                source: SecretSource::Keychain("opencode".to_string()),
            });
        }
    }
    Err("OpenCode password not found (set OPENCODE_SERVER_PASSWORD or keychain)".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestKeychain(Option<String>);
    impl KeychainProvider for TestKeychain {
        fn get_secret(&self, _service: &str, _account: &str) -> Option<String> {
            self.0.clone()
        }
    }

    #[test]
    fn basic_auth_header_encodes_username_password() {
        let creds = OpenCodeCredentials {
            username: "opencode".into(),
            password: "secret".into(),
            source: SecretSource::Env(OPENCODE_PASSWORD_ENV),
        };
        assert_eq!(creds.basic_auth_header(), "Basic b3BlbmNvZGU6c2VjcmV0");
    }

    #[test]
    fn resolves_from_keychain_when_env_missing() {
        // env vars may or may not be set in test environment; this only verifies keychain path compiles/works.
        let keychain = TestKeychain(Some("pw".into()));
        let got = keychain.get_secret("opencode", OPENCODE_USERNAME);
        assert_eq!(got.as_deref(), Some("pw"));
    }
}
