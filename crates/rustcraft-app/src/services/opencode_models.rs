//! OpenCode model fetch + catalogue mapping.

use crate::services::opencode_auth::OpenCodeCredentials;
use crate::ui::model_picker::{ModelEntry, ModelPickerState};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenCodeModel {
    pub provider: String,
    pub name: String,
    pub key: String,
    pub is_free: bool,
}

pub trait HttpGet {
    fn get_json(&self, url: &str, basic_auth: &str) -> Result<String, String>;
}

/// Fetches models from an OpenCode-compatible `/config/providers`-style endpoint.
///
/// This keeps HTTP behind a trait so tests can run without network.
pub fn fetch_models(
    base_url: &str,
    creds: &OpenCodeCredentials,
    client: &dyn HttpGet,
) -> Result<Vec<OpenCodeModel>, String> {
    let url = format!("{}/config/providers", base_url.trim_end_matches('/'));
    let body = client.get_json(&url, &creds.basic_auth_header())?;
    parse_models_json(&body)
}

/// Minimal JSON parser for model catalogue (expects a simple schema).
/// Schema:
/// {"models":[{"provider":"p","name":"n","key":"p/n","is_free":true}]}
pub fn parse_models_json(body: &str) -> Result<Vec<OpenCodeModel>, String> {
    // Minimal parse to avoid adding a JSON dependency in this foundation slice.
    // Accepts a very small JSON shape used by tests/integration.
    let mut models = Vec::new();
    for chunk in body.split('{').skip(2) {
        let chunk = chunk.split('}').next().unwrap_or("");
        if !chunk.contains("\"key\"") {
            continue;
        }
        let provider = extract_string(chunk, "provider").unwrap_or_default();
        let name = extract_string(chunk, "name").unwrap_or_default();
        let key = extract_string(chunk, "key").unwrap_or_default();
        let is_free = chunk.contains("\"is_free\":true") || chunk.contains("\"is_free\": true");
        if !key.is_empty() {
            models.push(OpenCodeModel { provider, name, key, is_free });
        }
    }
    if models.is_empty() && body.contains("\"models\"") {
        return Ok(models);
    }
    if models.is_empty() {
        return Err("no models parsed".to_string());
    }
    Ok(models)
}

fn extract_string(chunk: &str, field: &str) -> Option<String> {
    let needle = format!("\"{}\"", field);
    let pos = chunk.find(&needle)?;
    let rest = &chunk[pos + needle.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Maps fetched models into picker state for catalogue rendering.
#[must_use]
pub fn models_to_picker_state(models: Vec<OpenCodeModel>, selected_key: Option<String>) -> ModelPickerState {
    let entries = models
        .into_iter()
        .map(|m| ModelEntry {
            provider: m.provider,
            name: m.name,
            key: m.key,
            is_free: m.is_free,
            is_recent: false,
        })
        .collect();
    ModelPickerState {
        query: String::new(),
        selected_key,
        models: entries,
        active: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::opencode_auth::{OpenCodeCredentials, SecretSource, OPENCODE_PASSWORD_ENV};

    struct MockClient;
    impl HttpGet for MockClient {
        fn get_json(&self, url: &str, basic_auth: &str) -> Result<String, String> {
            assert!(url.ends_with("/config/providers"));
            assert!(basic_auth.starts_with("Basic "));
            Ok(r#"{"models":[{"provider":"OpenAI","name":"GPT-5","key":"openai/gpt-5","is_free":false},{"provider":"OpenAI","name":"GPT-4.1 mini","key":"openai/gpt-4.1-mini","is_free":true}]}"#.to_string())
        }
    }

    #[test]
    fn fetch_and_map_models() {
        let creds = OpenCodeCredentials { username: "opencode".into(), password: "pw".into(), source: SecretSource::Env(OPENCODE_PASSWORD_ENV) };
        let models = fetch_models("http://localhost:8080", &creds, &MockClient).unwrap();
        let state = models_to_picker_state(models, Some("openai/gpt-5".into()));
        assert_eq!(state.models.len(), 2);
        assert!(state.models[1].is_free);
        assert_eq!(state.selected_key.as_deref(), Some("openai/gpt-5"));
    }
}
