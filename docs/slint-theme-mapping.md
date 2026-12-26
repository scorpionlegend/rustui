# Slint -> ETUI theming mapping

This document maps common Slint theme tokens to ETUI.

## Color/token mapping

| Slint token (example) | ETUI `Theme` field |
| --- | --- |
| `background` / `window-background` / `bg` | `background` |
| `surface` / `panel` / `card` | `surface` |
| `text` / `foreground` | `text` |
| `muted-text` / `secondary-text` | `muted_text` |
| `accent` / `primary` / `selection` | `accent` |
| `accent-text` / `on-accent` | `accent_text` |
| `border` / `divider` | `border` |
| `error` / `danger` | app-level semantic color (Theme has no dedicated `danger` field yet) |
| `success` | app-level semantic color |

## Size/font mapping

| Slint token | ETUI |
| --- | --- |
| `font-size` / `text-size` | `Theme.font_size` |
| `line-height` | `Theme.line_height` |
| `radius` / `corner-radius` | `Theme.radius` |
| `spacing` / `gap` | `Theme.spacing` |
| `font-family` / `font` | app font selection via `etui_text` (load/select font; `TextStyle` uses theme metrics) |

## Import

`crates/rustcraft-app/src/services/theme_map.rs` provides:
- `parse_slint_theme_toml(&str) -> SlintThemeTokens`
- `theme_from_slint_tokens(&SlintThemeTokens, base: Theme) -> Theme`
- `import_slint_theme_toml(&str, base: Theme) -> Theme`

Supported value formats:
- colors: `#RRGGBB`, `#RRGGBBAA`
- sizes: numbers or `px` suffix (e.g. `14`, `"14px"`)

Example:

```toml
background = "#101010"
surface = "#202020"
text = "#f0f0f0"
accent = "#3366ff"
font_size = 15
radius = 6
```
