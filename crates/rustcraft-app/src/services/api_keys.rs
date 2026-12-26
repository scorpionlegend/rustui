//! API key storage for RustCraft agents/providers.
//!
//! Keys are resolved from environment variables or a keychain provider.

use std::collections::BTreeMap;
use std::env;

/// Resolves secrets (read-only).
pub trait SecretReader {
    fn get_secret(&self, service: &str, account: &str) -> Option<String>;
}

/// Stores secrets (read/write).
pub trait SecretStore: SecretReader {
    fn set_secret(&mut self, service: &str, account: &str, secret: &str) -> Result<(), String>;
    fn delete_secret(&mut self, service: &str, account: &str) -> Result<(), String>;
}

/// In-memory secret store for tests/dev.
#[derive(Debug, Default, Clone)]
pub struct MemorySecretStore {
    entries: BTreeMap<(String, String), String>,
}

impl SecretReader for MemorySecretStore {
    fn get_secret(&self, service: &str, account: &str) -> Option<String> {
        self.entries
            .get(&(service.to_string(), account.to_string()))
            .cloned()
    }
}

impl SecretStore for MemorySecretStore {
    fn set_secret(&mut self, service: &str, account: &str, secret: &str) -> Result<(), String> {
        self.entries.insert(
            (service.to_string(), account.to_string()),
            secret.to_string(),
        );
        Ok(())
    }

    fn delete_secret(&mut self, service: &str, account: &str) -> Result<(), String> {
        self.entries
            .remove(&(service.to_string(), account.to_string()));
        Ok(())
    }
}

/// Where an API key came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiKeySource {
    Env(String),
    Keychain { service: String, account: String },
    Missing,
}

/// Resolved API key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiKey {
    pub value: String,
    pub source: ApiKeySource,
}

/// Resolves an API key for a provider.
/// Lookup order: explicit env var, then keychain (service=`rustcraft`, account=`<provider>`).
pub fn resolve_api_key(
    provider: &str,
    env_var: Option<&str>,
    store: &dyn SecretReader,
) -> Result<ApiKey, String> {
    if let Some(env_var) = env_var {
        if let Ok(value) = env::var(env_var) {
            if !value.is_empty() {
                return Ok(ApiKey {
                    value,
                    source: ApiKeySource::Env(env_var.to_string()),
                });
            }
        }
    }
    let account = provider.to_string();
    if let Some(value) = store.get_secret("rustcraft", &account) {
        if !value.is_empty() {
            return Ok(ApiKey {
                value,
                source: ApiKeySource::Keychain {
                    service: "rustcraft".to_string(),
                    account,
                },
            });
        }
    }
    Err(format!(
        "no API key for provider '{provider}' (set env var or keychain)"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_round_trip() {
        let mut store = MemorySecretStore::default();
        store.set_secret("rustcraft", "openai", "sk-test").unwrap();
        assert_eq!(
            store.get_secret("rustcraft", "openai").as_deref(),
            Some("sk-test")
        );
        store.delete_secret("rustcraft", "openai").unwrap();
        assert_eq!(store.get_secret("rustcraft", "openai"), None);
    }

    #[test]
    fn resolves_from_keychain() {
        let mut store = MemorySecretStore::default();
        store.set_secret("rustcraft", "anthropic", "key123").unwrap();
        let key =
            resolve_api_key("anthropic", Some("RUSTCRAFT_NONEXISTENT_KEY_12345"), &store).unwrap();
        assert_eq!(key.value, "key123");
        assert_eq!(
            key.source,
            ApiKeySource::Keychain {
                service: "rustcraft".into(),
                account: "anthropic".into()
            }
        );
    }

    #[test]
    fn env_var_takes_priority_over_keychain() {
        let mut store = MemorySecretStore::default();
        store.set_secret("rustcraft", "openai", "keychain-value").unwrap();
        // Use an env var that is always present on Windows.
        let env_name = "OS";
        let expected = std::env::var(env_name).unwrap();
        let key = resolve_api_key("openai", Some(env_name), &store).unwrap();
        assert_eq!(key.value, expected);
        assert_eq!(key.source, ApiKeySource::Env(env_name.to_string()));
    }
}
