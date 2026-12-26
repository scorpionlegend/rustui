# `.etui` Styling and Themes

Decision: `.etui` styling uses ETUI's existing token-based style system
(`etui-widgets::style`). The `class` attribute references named rules, and
inline attributes map directly to token/property bindings. Theme switching is a
Rust-level operation that restyles without tree rebuild.

This is a design decision; the parser/lowerer delegates to the Rust style
system. No parallel stylesheet language is introduced.

## Inline attributes

`.etui` supports a set of well-known inline attributes that map directly to
style tokens. These are accepted by the parser and passed through to lowering,
where the Rust style system applies them.

| `.etui` attribute | Mapped to | Notes |
|---|---|---|
| `background="color"` | `Token::Background` / `Property::Background` | Accepts a color string (e.g. `"#fff"`), a named token, or a quoted `f32` for alpha |
| `color="color"` | `Token::Text` / `Property::Text` | Same value styles |
| `radius="value"` | `Token::Radius` / `Property::Radius` | Accepts a number |
| `font-size="value"` | `Token::FontSize` / `Property::FontSize` | Accepts a number |
| `spacing="value"` | `Token::Spacing` / `Property::FontSize` | Accepts a number |
| `padding="value"` | mapped to spacing/insets | see below |
| `border="color"` | `Token::Border` / `Property::Border` | Same value styles |

Inline attributes are always *overridden* by `class` rule application: if a
widget has both `class="primary"` and `background="red"`, the `class` rule
wins (later rules override earlier ones, per the `StyleSheet` semantics).

## The `class` attribute

The `class` attribute contains one or more space-separated class names:

```etui
<button class="primary elevated" />
<panel class="surface elevated" />
```

Each class name resolves to a [`StyleRule`] in a Rust-owned [`StyleSheet`]
(typically `etui-widgets::style::StyleSheet::widget()` or a custom sheet).
Resolution follows the same ordering semantics: rules are applied in order, and
later rules override earlier ones for the same property.

### Class name to rule mapping

| Class name | Typical rule (from `StyleSheet::widget()`) |
|---|---|
| `primary` | background: `Token::Accent`; text: `Token::AccentText` |
| `surface` | background: `Token::Surface` |
| `elevated` | background: `Token::Surface`; radius: `Token::Radius` |
| `on-primary` | text: `Token::AccentText` (contrast override) |
| `disabled` | text: `Token::MutedText`; background: `Token::Background` |

The exact mapping is application-dependent. The `class` attribute does **not**
embed CSS or a DSL — it is simply a lookup key into a `StyleSheet` that the
Rust application provides at build time or runtime.

### `class` vs. inline attributes

- **`class`** applies a pre-built set of declarations from a `StyleSheet`.
- **Inline attributes** set individual properties directly on the widget.
- When both are present, the stylesheet rules are applied *after* inline
  attributes, so sheet rules win (mirroring CSS specificity behavior).

## Theme switching

Themes are [`StyleTheme`] values (`etui_widgets::style::StyleTheme`) that
pair a [`TokenSet`] (named design values) with a [`StyleSheet`] of rules.

| Aspect | Detail |
|---|---|
| **Light theme** | `StyleTheme::light()` — default token set + default widget sheet |
| **Dark theme** | `StyleTheme::dark()` — alternate token set + same sheet |
| **Switching** | `theme.set_dark(true/false)` or `theme.toggle_dark()` |
| **No tree rebuild** | The widget tree stays identical; only the token set switches. |
| **`.etui` independence** | `.etui` documents are *theme-independent* — they contain no
  theme-specific markup. The application switches the theme at runtime. |

## Open questions (design decisions, not yet implemented)

| Question | Current approach |
|---|---|
| `class` resolution timing | Stylesheet rules are applied during paint (`tree.paint`), not during lowering. This means `class` is a paint-time concern; lowering records the class name but does not resolve it. |
| Unknown class names | If a `class` name has no matching rule, it is silently ignored (no diagnostic). This is acceptable because class mapping is application-specific. |
| `class` with inline conflict | Inline attributes are applied first, then stylesheet rules override. This ordering is defined by the `StyleSheet::resolve` method. |
| State selectors (`:hover`, `:pressed`) | Not yet supported in `.etui` `class` attribute. State-specific rules would require a separate mechanism (e.g., `on-hover` events in Rust). |
| `class` inheritance | No component-based `class` inheritance. Each widget resolves its own `class` from the provided `StyleSheet`. |

## Rust API parity

| `.etui` feature | Rust equivalent |
|---|---|
| `class="primary"` | `StyleSheet::widget().rule(...)` or custom sheet |
| `background="#fff"` | `Declaration::new(Property::Background, TokenValue::Color(Color::WHITE))` |
| `radius="8"` | `Declaration::new(Property::Radius, TokenValue::Number(8.0))` |
| `Theme::light()` / `Theme::dark()` | `StyleTheme::light()` / `StyleTheme::dark()` |
| `theme.set_dark(true)` | `theme.set_dark(true)` |

## Examples

```etui
<!-- Inline attributes -->
<button background="#fff" color="#000" radius="8" />

<!-- Class reference -->
<button class="primary" />

<!-- Mixed (inline overridden by class) -->
<button class="elevated" background="red" />
<!-- Result: class "elevated" rules win; background ends up as whatever
     the "elevated" rule sets, not "red". -->
```

```rust
// Rust equivalent (same style system)
use etui_widgets::style::{StyleTheme, Token, TokenValue, Property, Declaration, StyleSheet, ResolvedStyle};

let theme = StyleTheme::light();
let resolved = theme.resolve(StateSet::EMPTY);

// Or with a custom sheet:
let mut sheet = StyleSheet::new();
sheet rule(StyleRule::new(StateSet::EMPTY)
    .background(Token::Accent)
    .text(Token::AccentText));
let theme = StyleTheme {
    sheet,
    ..StyleTheme::light()
};
```

## Current implementation boundary

- Parser accepts `class="…"` as an ordinary attribute; no class resolution during lowering.
- Lowering passes the `class` value through; the Rust application resolves it against its `StyleSheet` at paint time.
- Inline attributes are passed through as property values.
- Theme switching is a Rust API call; `.etui` documents do not need to change.
- No CSS, no embedded stylesheet language, no parallel rendering path.

## Design stability

This design is **finalized** for the M5 `.etui` frontend. The mapping rules
above are what the parser/lowerer currently supports (pass-through), and the
capability docs (`etui-capabilities.md`) reference this design. Future work
(state selectors, component class inheritance, `@property` bindings) would be
additional design decisions, not required for M5.