//! RustCraft config.toml structure.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub preferred_backend: Option<String>,
    pub recent_opencode_models: Vec<String>,
    pub recent_rustcraft_models: Vec<String>,
    pub providers: Vec<ProviderConfig>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    /// Stable provider id/key (e.g. "openai", "anthropic").
    pub id: String,
    /// Display name.
    pub name: String,
    /// Backend type: "opencode" or "rustcraft" (or other).
    pub kind: String,
    /// Base URL for API/OpenCode server.
    pub base_url: Option<String>,
    /// Environment variable holding API key/token.
    pub api_key_env: Option<String>,
    /// Whether models from this provider are free-tier.
    pub free: bool,
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("read config {}: {e}", path.display()))?;
        toml::from_str(&text).map_err(|e| format!("parse config {}: {e}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = toml::to_string_pretty(self).map_err(|e| format!("serialize config: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create config dir {}: {e}", parent.display()))?;
        }
        std::fs::write(path, text).map_err(|e| format!("write config {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_config_structure() {
        let toml = r#"
preferred_backend = "opencode"
recent_opencode_models = ["openai/gpt-5"]
recent_rustcraft_models = ["anthropic/claude-sonnet-4"]

[[providers]]
id = "openai"
name = "OpenAI"
kind = "rustcraft"
api_key_env = "OPENAI_API_KEY"
free = false
"#;
        let cfg: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(cfg.preferred_backend.as_deref(), Some("opencode"));
        assert_eq!(cfg.recent_opencode_models, vec!["openai/gpt-5"]);
        assert_eq!(cfg.providers[0].id, "openai");
        assert_eq!(cfg.providers[0].api_key_env.as_deref(), Some("OPENAI_API_KEY"));
    }
}
