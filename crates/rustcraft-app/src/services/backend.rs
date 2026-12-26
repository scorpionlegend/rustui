//! Backend selection (OpenCode / RustCraft) and cross-backend switching.

use crate::services::config::AppConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    OpenCode,
    RustCraft,
}

impl BackendKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpenCode => "opencode",
            Self::RustCraft => "rustcraft",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "opencode" => Some(Self::OpenCode),
            "rustcraft" | "native" => Some(Self::RustCraft),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendState {
    pub active: BackendKind,
    pub opencode_model: Option<String>,
    pub rustcraft_model: Option<String>,
}

impl Default for BackendState {
    fn default() -> Self {
        Self {
            active: BackendKind::OpenCode,
            opencode_model: None,
            rustcraft_model: None,
        }
    }
}

impl BackendState {
    #[must_use]
    pub fn from_config(config: &AppConfig) -> Self {
        let active = config
            .preferred_backend
            .as_deref()
            .and_then(BackendKind::parse)
            .unwrap_or(BackendKind::OpenCode);
        Self {
            active,
            opencode_model: config.recent_opencode_models.first().cloned(),
            rustcraft_model: config.recent_rustcraft_models.first().cloned(),
        }
    }

    pub fn switch(&mut self, backend: BackendKind) {
        self.active = backend;
    }

    #[must_use]
    pub fn active_model(&self) -> Option<&str> {
        match self.active {
            BackendKind::OpenCode => self.opencode_model.as_deref(),
            BackendKind::RustCraft => self.rustcraft_model.as_deref(),
        }
    }

    pub fn set_active_model(&mut self, model: impl Into<String>) {
        let model = model.into();
        match self.active {
            BackendKind::OpenCode => self.opencode_model = Some(model),
            BackendKind::RustCraft => self.rustcraft_model = Some(model),
        }
    }

    pub fn apply_to_config(&self, config: &mut AppConfig) {
        config.preferred_backend = Some(self.active.as_str().to_string());
        if let Some(model) = &self.opencode_model {
            config.record_recent_opencode_model(model.clone());
        }
        if let Some(model) = &self.rustcraft_model {
            config.record_recent_rustcraft_model(model.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_backends_seamlessly_preserving_models() {
        let mut config = AppConfig::default();
        config.preferred_backend = Some("opencode".into());
        config.recent_opencode_models = vec!["openai/gpt-5".into()];
        config.recent_rustcraft_models = vec!["anthropic/claude-sonnet-4".into()];

        let mut state = BackendState::from_config(&config);
        assert_eq!(state.active, BackendKind::OpenCode);
        assert_eq!(state.active_model(), Some("openai/gpt-5"));

        state.switch(BackendKind::RustCraft);
        assert_eq!(state.active, BackendKind::RustCraft);
        assert_eq!(state.active_model(), Some("anthropic/claude-sonnet-4"));

        state.set_active_model("openai/gpt-4.1");
        state.switch(BackendKind::OpenCode);
        assert_eq!(state.active_model(), Some("openai/gpt-5"));
        state.switch(BackendKind::RustCraft);
        assert_eq!(state.active_model(), Some("openai/gpt-4.1"));

        state.apply_to_config(&mut config);
        assert_eq!(config.preferred_backend.as_deref(), Some("rustcraft"));
        assert_eq!(config.recent_rustcraft_models.first().map(String::as_str), Some("openai/gpt-4.1"));
        assert_eq!(config.recent_opencode_models.first().map(String::as_str), Some("openai/gpt-5"));
    }
}
