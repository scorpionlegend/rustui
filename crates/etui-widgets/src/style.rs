//! Token-based styling with state selectors and theme switching.
//!
//! A [`StyleTheme`] pairs a [`TokenSet`] (named design values) with a
//! [`StyleSheet`] of [`StyleRule`]s keyed by widget state. Resolving a state
//! yields a [`ResolvedStyle`]; switching between the light and dark token sets
//! restyles everything without rebuilding the widget tree.
//!
//! ```
//! use etui_widgets::style::{State, StateSet, StyleTheme};
//!
//! let mut theme = StyleTheme::light();
//! let normal = theme.resolve(StateSet::EMPTY);
//! let hovered = theme.resolve(StateSet::from(State::Hovered));
//! assert_ne!(normal.background, hovered.background);
//!
//! let light = normal.background;
//! theme.toggle_dark();
//! assert_ne!(theme.resolve(StateSet::EMPTY).background, light);
//! ```

use std::collections::HashMap;
use std::ops::BitOr;

use etui_core::color::Color;

use crate::theme::Theme;

/// A named design value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Token {
    /// Window background.
    Background,
    /// Control and panel surface.
    Surface,
    /// Primary text.
    Text,
    /// Secondary text.
    MutedText,
    /// Accent color.
    Accent,
    /// Text drawn on the accent color.
    AccentText,
    /// Borders and separators.
    Border,
    /// Base font size.
    FontSize,
    /// Base line height.
    LineHeight,
    /// Default gap.
    Spacing,
    /// Default corner radius.
    Radius,
}

/// A token's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenValue {
    /// A color.
    Color(Color),
    /// A scalar measurement in logical pixels.
    Number(f32),
}

impl TokenValue {
    /// The color, if this is one.
    #[must_use]
    pub fn as_color(self) -> Option<Color> {
        match self {
            Self::Color(color) => Some(color),
            Self::Number(_) => None,
        }
    }

    /// The number, if this is one.
    #[must_use]
    pub fn as_number(self) -> Option<f32> {
        match self {
            Self::Number(number) => Some(number),
            Self::Color(_) => None,
        }
    }
}

/// Named design values, typically one set per theme.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenSet {
    values: HashMap<Token, TokenValue>,
}

impl TokenSet {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The light theme tokens.
    #[must_use]
    pub fn light() -> Self {
        Self::from_theme(&Theme::light())
    }

    /// The dark theme tokens.
    #[must_use]
    pub fn dark() -> Self {
        Self::from_theme(&Theme::dark())
    }

    /// Builds tokens from a concrete [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let pairs = [
            (Token::Background, TokenValue::Color(theme.background)),
            (Token::Surface, TokenValue::Color(theme.surface)),
            (Token::Text, TokenValue::Color(theme.text)),
            (Token::MutedText, TokenValue::Color(theme.muted_text)),
            (Token::Accent, TokenValue::Color(theme.accent)),
            (Token::AccentText, TokenValue::Color(theme.accent_text)),
            (Token::Border, TokenValue::Color(theme.border)),
            (Token::FontSize, TokenValue::Number(theme.font_size)),
            (Token::LineHeight, TokenValue::Number(theme.line_height)),
            (Token::Spacing, TokenValue::Number(theme.spacing)),
            (Token::Radius, TokenValue::Number(theme.radius)),
        ];
        Self {
            values: pairs.into_iter().collect(),
        }
    }

    /// Sets a token.
    pub fn set(&mut self, token: Token, value: TokenValue) {
        self.values.insert(token, value);
    }

    /// Sets a color token.
    pub fn set_color(&mut self, token: Token, color: Color) {
        self.set(token, TokenValue::Color(color));
    }

    /// Sets a numeric token.
    pub fn set_number(&mut self, token: Token, number: f32) {
        self.set(token, TokenValue::Number(number));
    }

    /// Looks up a token.
    #[must_use]
    pub fn get(&self, token: Token) -> Option<TokenValue> {
        self.values.get(&token).copied()
    }

    /// A color token.
    #[must_use]
    pub fn color(&self, token: Token) -> Option<Color> {
        self.get(token).and_then(TokenValue::as_color)
    }

    /// A numeric token.
    #[must_use]
    pub fn number(&self, token: Token) -> Option<f32> {
        self.get(token).and_then(TokenValue::as_number)
    }

    /// Overlays `other` on top of this set.
    pub fn merge(&mut self, other: &Self) {
        for (token, value) in &other.values {
            self.values.insert(*token, *value);
        }
    }
}

/// A widget state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum State {
    /// Resting state.
    Normal,
    /// Pointer is over the widget.
    Hovered,
    /// Primary button is held.
    Pressed,
    /// Keyboard focus.
    Focused,
    /// Interaction is disabled.
    Disabled,
    /// Item is selected.
    Selected,
    /// Toggle is checked.
    Checked,
}

impl State {
    fn mask(self) -> u32 {
        match self {
            Self::Normal => 0,
            Self::Hovered => 1 << 0,
            Self::Pressed => 1 << 1,
            Self::Focused => 1 << 2,
            Self::Disabled => 1 << 3,
            Self::Selected => 1 << 4,
            Self::Checked => 1 << 5,
        }
    }
}

/// A set of active states, also used as a selector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StateSet(u32);

impl StateSet {
    /// No states (the resting state).
    pub const EMPTY: Self = Self(0);

    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::EMPTY
    }

    /// Adds `state`.
    #[must_use]
    pub fn with(mut self, state: State) -> Self {
        self.0 |= state.mask();
        self
    }

    /// Whether `state` is active.
    #[must_use]
    pub fn contains(self, state: State) -> bool {
        self.0 & state.mask() != 0
    }

    /// Whether every state in `selector` is active.
    #[must_use]
    pub fn matches(self, selector: Self) -> bool {
        self.0 & selector.0 == selector.0
    }

    /// Whether no state is active.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl From<State> for StateSet {
    fn from(state: State) -> Self {
        Self::EMPTY.with(state)
    }
}

impl BitOr for StateSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

/// A style property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Property {
    /// Fill color.
    Background,
    /// Text color.
    Text,
    /// Border color.
    Border,
    /// Corner radius.
    Radius,
    /// Font size.
    FontSize,
}

/// One property bound to a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Declaration {
    /// The property to set.
    pub property: Property,
    /// The token holding its value.
    pub token: Token,
}

impl Declaration {
    /// Binds `property` to `token`.
    #[must_use]
    pub const fn new(property: Property, token: Token) -> Self {
        Self { property, token }
    }
}

/// A rule applied when its selector matches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleRule {
    /// Required states.
    pub selector: StateSet,
    /// Declarations in application order.
    pub declarations: Vec<Declaration>,
}

impl StyleRule {
    /// A rule for `selector`.
    #[must_use]
    pub fn new(selector: StateSet) -> Self {
        Self {
            selector,
            declarations: Vec::new(),
        }
    }

    /// Adds a declaration.
    #[must_use]
    pub fn with(mut self, declaration: Declaration) -> Self {
        self.declarations.push(declaration);
        self
    }

    /// Shorthand for a background declaration.
    #[must_use]
    pub fn background(self, token: Token) -> Self {
        self.with(Declaration::new(Property::Background, token))
    }

    /// Shorthand for a text declaration.
    #[must_use]
    pub fn text(self, token: Token) -> Self {
        self.with(Declaration::new(Property::Text, token))
    }
}

/// Ordered rules, later rules winning on conflicts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleSheet {
    rules: Vec<StyleRule>,
}

impl StyleSheet {
    /// An empty sheet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The default widget sheet: surface background, text color and radius,
    /// then hover/press/focus/disabled overrides in that order.
    #[must_use]
    pub fn widget() -> Self {
        let mut sheet = Self::new();
        sheet.rule(
            StyleRule::new(StateSet::EMPTY)
                .background(Token::Surface)
                .text(Token::Text)
                .with(Declaration::new(Property::Radius, Token::Radius)),
        );
        sheet.rule(
            StyleRule::new(State::Hovered.into())
                .background(Token::Accent)
                .text(Token::AccentText),
        );
        sheet.rule(
            StyleRule::new(StateSet::from(State::Pressed) | State::Hovered.into())
                .with(Declaration::new(Property::Border, Token::AccentText)),
        );
        sheet.rule(
            StyleRule::new(State::Focused.into())
                .with(Declaration::new(Property::Border, Token::Accent)),
        );
        sheet.rule(
            StyleRule::new(State::Disabled.into())
                .background(Token::Background)
                .text(Token::MutedText),
        );
        sheet
    }

    /// Appends a rule.
    pub fn rule(&mut self, rule: StyleRule) {
        self.rules.push(rule);
    }

    /// The rules in order.
    #[must_use]
    pub fn rules(&self) -> &[StyleRule] {
        &self.rules
    }

    /// Resolves the style for `states` against `tokens`.
    #[must_use]
    pub fn resolve(&self, states: StateSet, tokens: &TokenSet) -> ResolvedStyle {
        let mut style = ResolvedStyle::default();
        for rule in &self.rules {
            if !states.matches(rule.selector) {
                continue;
            }
            for declaration in &rule.declarations {
                let Some(value) = tokens.get(declaration.token) else {
                    continue;
                };
                match (declaration.property, value) {
                    (Property::Background, TokenValue::Color(color)) => {
                        style.background = Some(color);
                    }
                    (Property::Text, TokenValue::Color(color)) => style.text = Some(color),
                    (Property::Border, TokenValue::Color(color)) => style.border = Some(color),
                    (Property::Radius, TokenValue::Number(number)) => style.radius = Some(number),
                    (Property::FontSize, TokenValue::Number(number)) => {
                        style.font_size = Some(number);
                    }
                    _ => {}
                }
            }
        }
        style
    }
}

/// A style after tokens and rules are applied.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResolvedStyle {
    /// Fill color.
    pub background: Option<Color>,
    /// Text color.
    pub text: Option<Color>,
    /// Border color.
    pub border: Option<Color>,
    /// Corner radius.
    pub radius: Option<f32>,
    /// Font size.
    pub font_size: Option<f32>,
}

/// Tokens plus a stylesheet, with light/dark switching.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleTheme {
    tokens: TokenSet,
    sheet: StyleSheet,
    dark: bool,
}

impl Default for StyleTheme {
    fn default() -> Self {
        Self::light()
    }
}

impl StyleTheme {
    /// The light theme with the default widget sheet.
    #[must_use]
    pub fn light() -> Self {
        Self {
            tokens: TokenSet::light(),
            sheet: StyleSheet::widget(),
            dark: false,
        }
    }

    /// The dark theme with the default widget sheet.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            tokens: TokenSet::dark(),
            sheet: StyleSheet::widget(),
            dark: true,
        }
    }

    /// A custom theme from application-provided tokens (palette/skin).
    #[must_use]
    pub fn from_tokens(tokens: TokenSet) -> Self {
        Self {
            tokens,
            sheet: StyleSheet::widget(),
            dark: false,
        }
    }

    /// A custom theme from an existing [`Theme`] palette.
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        Self::from_tokens(TokenSet::from_theme(theme))
    }

    /// The active tokens.
    #[must_use]
    pub fn tokens(&self) -> &TokenSet {
        &self.tokens
    }

    /// The active tokens, mutably.
    pub fn tokens_mut(&mut self) -> &mut TokenSet {
        &mut self.tokens
    }

    /// The stylesheet.
    #[must_use]
    pub fn sheet(&self) -> &StyleSheet {
        &self.sheet
    }

    /// The stylesheet, mutably.
    pub fn sheet_mut(&mut self) -> &mut StyleSheet {
        &mut self.sheet
    }

    /// Whether the dark tokens are active.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// Switches between the light and dark token sets.
    pub fn set_dark(&mut self, dark: bool) {
        if dark == self.dark {
            return;
        }
        self.dark = dark;
        self.tokens = if dark { TokenSet::dark() } else { TokenSet::light() };
    }

    /// Replaces the active tokens with an application-provided palette/skin.
    ///
    /// This allows runtime skin switching without rebuilding the widget tree.
    pub fn set_tokens(&mut self, tokens: TokenSet) {
        self.tokens = tokens;
        self.dark = false;
    }

    /// Switches to a palette derived from an existing [`Theme`].
    pub fn set_theme(&mut self, theme: &Theme) {
        self.set_tokens(TokenSet::from_theme(theme));
    }

    /// Flips between light and dark.
    pub fn toggle_dark(&mut self) {
        self.set_dark(!self.dark);
    }

    /// Resolves the style for `states`.
    #[must_use]
    pub fn resolve(&self, states: StateSet) -> ResolvedStyle {
        self.sheet.resolve(states, &self.tokens)
    }

    /// A concrete [`Theme`] matching the active tokens.
    #[must_use]
    pub fn theme(&self) -> Theme {
        let color = |token: Token, fallback: Color| self.tokens.color(token).unwrap_or(fallback);
        let number = |token: Token, fallback: f32| self.tokens.number(token).unwrap_or(fallback);
        Theme {
            background: color(Token::Background, Color::WHITE),
            surface: color(Token::Surface, Color::WHITE),
            text: color(Token::Text, Color::BLACK),
            muted_text: color(Token::MutedText, Color::BLACK),
            accent: color(Token::Accent, Color::BLACK),
            accent_text: color(Token::AccentText, Color::WHITE),
            border: color(Token::Border, Color::BLACK),
            font_size: number(Token::FontSize, 14.0),
            line_height: number(Token::LineHeight, 20.0),
            spacing: number(Token::Spacing, 8.0),
            radius: number(Token::Radius, 4.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_sets_expose_colors_and_numbers() {
        let light = TokenSet::light();
        assert_eq!(light.color(Token::Surface), Some(Color::WHITE));
        assert_eq!(light.number(Token::Radius), Some(4.0));
        assert_eq!(light.color(Token::FontSize), None, "wrong value kind");
        assert_ne!(
            TokenSet::dark().color(Token::Background),
            light.color(Token::Background)
        );
    }

    #[test]
    fn tokens_can_be_overridden_and_merged() {
        let mut tokens = TokenSet::light();
        tokens.set_color(Token::Accent, Color::rgb(1, 2, 3));
        assert_eq!(tokens.color(Token::Accent), Some(Color::rgb(1, 2, 3)));
        let mut overlay = TokenSet::new();
        overlay.set_number(Token::Radius, 9.0);
        tokens.merge(&overlay);
        assert_eq!(tokens.number(Token::Radius), Some(9.0));
        assert_eq!(tokens.color(Token::Surface), Some(Color::WHITE));
    }

    #[test]
    fn selectors_require_all_states() {
        let selector = StateSet::from(State::Hovered) | State::Focused.into();
        assert!(selector.matches(selector));
        assert!(StateSet::from(State::Hovered).matches(StateSet::EMPTY));
        assert!(!StateSet::from(State::Hovered).matches(selector));
        assert!(
            (StateSet::from(State::Hovered) | State::Focused.into()).matches(selector)
        );
        assert!(StateSet::EMPTY.is_empty());
    }

    #[test]
    fn later_rules_override_earlier_ones() {
        let mut sheet = StyleSheet::new();
        sheet.rule(StyleRule::new(StateSet::EMPTY).background(Token::Surface));
        sheet.rule(StyleRule::new(StateSet::EMPTY).background(Token::Accent));
        let style = sheet.resolve(StateSet::EMPTY, &TokenSet::light());
        assert_eq!(style.background, Some(TokenSet::light().color(Token::Accent).unwrap()));
    }

    #[test]
    fn state_rules_apply_only_when_active() {
        let sheet = StyleSheet::widget();
        let tokens = TokenSet::light();
        let normal = sheet.resolve(StateSet::EMPTY, &tokens);
        let hovered = sheet.resolve(State::Hovered.into(), &tokens);
        assert_eq!(normal.background, tokens.color(Token::Surface));
        assert_eq!(hovered.background, tokens.color(Token::Accent));
        assert_eq!(hovered.text, tokens.color(Token::AccentText));

        let disabled = sheet.resolve(State::Disabled.into(), &tokens);
        assert_eq!(disabled.text, tokens.color(Token::MutedText));
    }

    #[test]
    fn focused_sets_the_border() {
        let theme = StyleTheme::light();
        let style = theme.resolve(State::Focused.into());
        assert_eq!(style.border, theme.tokens().color(Token::Accent));
    }

    #[test]
    fn theme_switching_restyles_without_rebuilding() {
        let mut theme = StyleTheme::light();
        let light = theme.resolve(StateSet::EMPTY).background.expect("color");
        theme.toggle_dark();
        assert!(theme.is_dark());
        let dark = theme.resolve(StateSet::EMPTY).background.expect("color");
        assert_ne!(light, dark);
        theme.set_dark(false);
        assert_eq!(theme.resolve(StateSet::EMPTY).background, Some(light));
    }

    #[test]
    fn converts_back_to_a_concrete_theme() {
        let theme = StyleTheme::dark();
        let concrete = theme.theme();
        assert_eq!(concrete.background, Theme::dark().background);
        assert_eq!(concrete.accent, Theme::dark().accent);
        assert_eq!(concrete.font_size, Theme::dark().font_size);
    }
}
