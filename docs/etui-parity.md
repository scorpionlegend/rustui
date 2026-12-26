# `.etui` to Rust API

`etui-markup` depends only on the public `etui` facade, so everything lowering
does is available to applications written in Rust. `tests/parity.rs` guards that
dependency rule. Widgets are in `etui::widgets`.

| Element | Rust type | Attributes and their Rust equivalents |
| --- | --- | --- |
| `window`, `panel` | `Panel` | `padding`, `background`, `border`, `radius` |
| `column`, `row` | `Column`, `Row` | `spacing` (`new`), `align` |
| `stack` | `Stack` | |
| `sized-box` | `SizedBox` | `width`, `height` (`new`, `width`, `height`) |
| `flex` | `Flex` | `direction` (`new`), `spacing`, `justify`, `align` |
| `overlay` | `Overlay` | `justify`, `align`, `inset`, `scrim` |
| `popup` | `Popup` | `open`, `above`, `offset` |
| `scroll-view` | `ScrollView` | `direction`, `scrollbar` |
| `split-pane` | `SplitPane` | `direction` (`new`, `vertical`), `fraction`, `divider`, `min-first` and `min-second` (`min_sizes`), `resizable` |
| `label` | `Label` | `text` (`new`), `wrap` (`with_wrap`), `size` (`with_font_size`), `color` (`with_color`) |
| `button` | `Button` | `label` (`new`), `enabled` |
| `text-input` | `TextInput` | `placeholder`, `value` (`set_text`), `font-size` |
| `list` | `List` | `spacing`, `selected` (`set_selected`) |
| `table` | `Table` | `columns` (`new`), `spacing`, `header-rows` |
| `tabs` | `Tabs` | `titles` (`new`), `selected`, `tab-height` |
| `tree`, `tree-node` | `Tree`, `TreeNode` | `label` (`new`), `expanded`, `indent` |
| `dialog` | `Dialog` | `title` (`new`), `open`, `width`, `height` |
| `menu`, `menu-item` | `Menu`, `MenuItem` | `spacing`; `label` (`new`), `shortcut`, `enabled` |
| `context-menu` | `ContextMenu` | |
| `toolbar` | `Toolbar` | `spacing`, `align` |
| `image` | `Image` | `image` (`new`), `fit` (`with_fit`), `opacity` (`with_opacity`) |
| `media-placeholder` | `MediaPlaceholder` | `kind` (`new`), `width` and `height` (`with_size`) |

A method has the attribute's name unless one is shown in parentheses.

- `<window>` lowers to a `Panel`. Its `title`, `width` and `height` do not affect
  the widget; an application reads them from the `Document` to set up its window.
- `virtual-list`, `drop-target` and `open-write-editor` need Rust code and are
  reported as errors by lowering.

Capabilities that [etui-capabilities.md](etui-capabilities.md) designs but lowering
does not implement yet (handlers, bindings, `if`, `for`, components, `class`)
must each ship with a Rust equivalent.

## Paired example

Run `cargo run -p etui-markup --example paired_login --offline` to compare the
same login panel built in Rust and in `examples/paired_login.etui`. The example
checks layout rectangles, accessibility data, and paint commands.

## Parity tests

`crates/etui-markup/tests/feature_parity.rs` builds three interfaces (a login form,
an application shell, and menus, media and layers) through both paths. Together
they use every element that markup can build.

Two trees are equivalent when these match, before any input and after every step
of a keyboard and pointer script:

- structure and accessibility data, ignoring widget IDs
- layout rectangles
- focus position
- paint commands in the light and dark themes
- the outcome of each event

Behavior covered here is what widgets do themselves. `.etui` has no application
event handlers yet.
