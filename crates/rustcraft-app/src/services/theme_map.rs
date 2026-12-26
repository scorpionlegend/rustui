//! Slint theme.toml -> ETUI Theme mapping/import.

use etui::widgets::Theme;
use etui::core::color::Color;

/// Parsed Slint-like theme tokens (subset).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlintThemeTokens {
    pub background: Option<String>,
    pub surface: Option<String>,
    pub text: Option<String>,
    pub muted_text: Option<String>,
    pub accent: Option<String>,
    pub accent_text: Option<String>,
    pub border: Option<String>,
    pub error: Option<String>,
    pub success: Option<String>,
    pub font_size: Option<f32>,
    pub line_height: Option<f32>,
    pub radius: Option<f32>,
    pub spacing: Option<f32>,
    pub font_family: Option<String>,
}

fn parse_hex_color(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    let bytes = s.as_bytes();
    let hex = |i: usize| -> Option<u8> {
        let c = *bytes.get(i)? as char;
        c.to_digit(16).map(|v| v as u8)
    };
    match bytes.len() {
        6 => Some(Color::rgb(
            hex(0)? * 16 + hex(1)?,
            hex(2)? * 16 + hex(3)?,
            hex(4)? * 16 + hex(5)?,
        )),
        8 => Some(Color::rgba(
            hex(0)? * 16 + hex(1)?,
            hex(2)? * 16 + hex(3)?,
            hex(4)? * 16 + hex(5)?,
            hex(6)? * 16 + hex(7)?,
        )),
        _ => None,
    }
}

fn parse_f32(v: &str) -> Option<f32> { v.trim().trim_end_matches("px").trim().parse::<f32>().ok() }

/// Parses a small TOML-like key/value theme map.
///
/// Supports `key = "#RRGGBB"` / `"#RRGGBBAA"` / numbers / quoted strings.
/// Unknown keys are ignored.
#[must_use]
pub fn parse_slint_theme_toml(input: &str) -> SlintThemeTokens {
    let mut out = SlintThemeTokens::default();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((k, v)) = line.split_once('=') else { continue };
        let key = k.trim().to_lowercase().replace('-', "_");
        let raw = v.trim().trim_end_matches(',').trim();
        let val = raw.trim_matches('"').trim_matches('\'').to_string();
        match key.as_str() {
            "background" | "window_background" | "bg" => out.background = Some(val),
            "surface" | "panel" | "panel_background" | "card" => out.surface = Some(val),
            "text" | "foreground" | "fg" => out.text = Some(val),
            "muted_text" | "muted" | "secondary_text" => out.muted_text = Some(val),
            "accent" | "primary" | "selection" => out.accent = Some(val),
            "accent_text" | "primary_text" | "on_accent" => out.accent_text = Some(val),
            "border" | "divider" => out.border = Some(val),
            "error" | "danger" => out.error = Some(val),
            "success" => out.success = Some(val),
            "font_size" | "text_size" => out.font_size = parse_f32(&val),
            "line_height" => out.line_height = parse_f32(&val),
            "radius" | "corner_radius" => out.radius = parse_f32(&val),
            "spacing" | "gap" => out.spacing = parse_f32(&val),
            "font_family" | "font" => out.font_family = Some(val),
            _ => {}
        }
    }
    out
}

/// Maps Slint tokens onto an ETUI `Theme`.
#[must_use]
pub fn theme_from_slint_tokens(tokens: &SlintThemeTokens, base: Theme) -> Theme {
    let mut t = base;
    if let Some(c) = tokens.background.as_deref().and_then(parse_hex_color) { t.background = c; }
    if let Some(c) = tokens.surface.as_deref().and_then(parse_hex_color) { t.surface = c; }
    if let Some(c) = tokens.text.as_deref().and_then(parse_hex_color) { t.text = c; }
    if let Some(c) = tokens.muted_text.as_deref().and_then(parse_hex_color) { t.muted_text = c; }
    if let Some(c) = tokens.accent.as_deref().and_then(parse_hex_color) { t.accent = c; }
    if let Some(c) = tokens.accent_text.as_deref().and_then(parse_hex_color) { t.accent_text = c; }
    if let Some(c) = tokens.border.as_deref().and_then(parse_hex_color) { t.border = c; }
    // error/success are not core Theme fields; map success/error intent via accent/muted text in callers if needed.
    if let Some(v) = tokens.font_size { t.font_size = v; }
    if let Some(v) = tokens.line_height { t.line_height = v; }
    if let Some(v) = tokens.radius { t.radius = v; }
    if let Some(v) = tokens.spacing { t.spacing = v; }
    t
}

/// Convenience: parse TOML-like theme and produce an ETUI Theme.
#[must_use]
pub fn import_slint_theme_toml(input: &str, base: Theme) -> Theme {
    theme_from_slint_tokens(&parse_slint_theme_toml(input), base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_basic_slint_tokens() {
        let toml = r##"
            background = "#101010"
            surface = "#202020"
            text = "#f0f0f0"
            accent = "#3366ff"
            font_size = 15
            radius = 6
        "##;
        let theme = import_slint_theme_toml(toml, Theme::dark());
        assert_eq!(theme.background, Color::rgb(16, 16, 16));
        assert_eq!(theme.surface, Color::rgb(32, 32, 32));
        assert_eq!(theme.text, Color::rgb(240, 240, 240));
        assert_eq!(theme.accent, Color::rgb(51, 102, 255));
        assert_eq!(theme.font_size, 15.0);
        assert_eq!(theme.radius, 6.0);
    }
}
