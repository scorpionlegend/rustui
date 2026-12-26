//! Application state and update cycle.

/// Root application state.
#[derive(Debug, Default)]
pub struct AppState {
    /// Placeholder for model-selection state.
    pub selected_model: Option<String>,
}

impl AppState {
    /// Creates default state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}
