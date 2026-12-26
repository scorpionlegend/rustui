//! RustCraft native agent (local agent abstraction).

use crate::services::api_keys::{resolve_api_key, ApiKey, SecretReader};

/// Configuration for the native agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeAgentConfig {
    pub provider: String,
    pub model: String,
    pub api_key_env: Option<String>,
}

impl NativeAgentConfig {
    #[must_use]
    pub fn new(provider: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            model: model.into(),
            api_key_env: None,
        }
    }

    #[must_use]
    pub fn api_key_env(mut self, env_var: impl Into<String>) -> Self {
        self.api_key_env = Some(env_var.into());
        self
    }
}

/// A minimal native agent handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeAgent {
    pub config: NativeAgentConfig,
    api_key: ApiKey,
}

impl NativeAgent {
    /// Creates a native agent, resolving the API key from env/keychain.
    pub fn new(config: NativeAgentConfig, secrets: &dyn SecretReader) -> Result<Self, String> {
        let api_key = resolve_api_key(&config.provider, config.api_key_env.as_deref(), secrets)?;
        Ok(Self { config, api_key })
    }

    #[must_use]
    pub fn provider(&self) -> &str {
        &self.config.provider
    }

    #[must_use]
    pub fn model(&self) -> &str {
        &self.config.model
    }

    #[must_use]
    pub fn api_key_source(&self) -> &crate::services::api_keys::ApiKeySource {
        &self.api_key.source
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::api_keys::{ApiKeySource, MemorySecretStore, SecretStore};

    #[test]
    fn native_agent_resolves_key_from_keychain() {
        let mut store = MemorySecretStore::default();
        store.set_secret("rustcraft", "openai", "sk-test").unwrap();
        let agent = NativeAgent::new(
            NativeAgentConfig::new("openai", "gpt-5")
                .api_key_env("RUSTCRAFT_NONEXISTENT_KEY_12345"),
            &store,
        )
        .unwrap();
        assert_eq!(agent.provider(), "openai");
        assert_eq!(agent.model(), "gpt-5");
        assert_eq!(
            agent.api_key_source(),
            &ApiKeySource::Keychain {
                service: "rustcraft".into(),
                account: "openai".into()
            }
        );
    }
}
