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

    /// Records a recently used model key (most-recent first, deduped, capped).
    pub fn record_recent_opencode_model(&mut self, key: impl Into<String>) {
        record_recent(&mut self.recent_opencode_models, key.into(), 10);
    }

    /// Records a recently used RustCraft model key (most-recent first, deduped, capped).
    pub fn record_recent_rustcraft_model(&mut self, key: impl Into<String>) {
        record_recent(&mut self.recent_rustcraft_models, key.into(), 10);
    }
}

fn record_recent(list: &mut Vec<String>, key: String, cap: usize) {
    if key.is_empty() { return; }
    list.retain(|k| k != &key);
    list.insert(0, key);
    list.truncate(cap);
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

    #[test]
    fn persistence_round_trip_save_reload() {
        let dir = std::env::temp_dir().join(format!("etui-config-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");

        let mut cfg = AppConfig::default();
        cfg.preferred_backend = Some("opencode".into());
        cfg.record_recent_opencode_model("openai/gpt-5");
        cfg.record_recent_opencode_model("openai/gpt-4.1");
        cfg.record_recent_opencode_model("openai/gpt-5"); // moves to front
        cfg.record_recent_rustcraft_model("anthropic/claude-sonnet-4");
        cfg.providers.push(ProviderConfig {
            id: "openai".into(),
            name: "OpenAI".into(),
            kind: "rustcraft".into(),
            base_url: None,
            api_key_env: Some("OPENAI_API_KEY".into()),
            free: false,
        });
        cfg.save(&path).unwrap();

        // simulate relaunch
        let loaded = AppConfig::load(&path).unwrap();
        assert_eq!(loaded.preferred_backend.as_deref(), Some("opencode"));
        assert_eq!(loaded.recent_opencode_models, vec!["openai/gpt-5", "openai/gpt-4.1"]);
        assert_eq!(loaded.recent_rustcraft_models, vec!["anthropic/claude-sonnet-4"]);
        assert_eq!(loaded.providers.len(), 1);
        assert_eq!(loaded.providers[0].id, "openai");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
