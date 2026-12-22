//! Headless OpenWrite editor demo.
//!
//! Feeds keyboard, text and IME input to [`OpenWriteEditor`], paints it into a
//! scene and prints the resulting state. Run with:
//!
//! ```text
//! cargo run -p rustui-openwrite --example editor_demo
//! ```

use rustui_openwrite::rustui::core::keyboard::{Key, KeyState, Modifiers, NamedKey};
use rustui_openwrite::rustui::prelude::*;
use rustui_openwrite::{ImeBridge, OpenWriteEditor};

fn main() {
    let mut editor = OpenWriteEditor::from_text("Hello, OpenWrite!\nSecond line.").expect("editor");
    TextInputClient::focus_changed(&mut editor, true);

    editor.text_event(" Typed text.");
    editor.key_event(&KeyEvent::new(
        Key::Named(NamedKey::ArrowLeft),
        KeyState::Pressed,
        Modifiers::NONE,
    ));

    // Compose and commit through the IME bridge, as a platform IME would.
    editor.ime_event(ImeEvent::preedit("かな"));
    println!("preedit (document unchanged): {:?}", editor.text());
    editor.ime_event(ImeEvent::Commit("仮名".into()));

    let rect = Rect::new(0.0, 0.0, 320.0, 160.0);
    let theme = Theme::light();
    let mut scene = Scene::new();
    let mut text = SimpleTextSystem::default();
    let mut ctx = PaintCtx {
        painter: &mut scene,
        text: &mut text,
        theme: &theme,
        rect,
        scale_factor: 1.0,
    };
    editor.paint(&mut ctx, &[]);

    println!("text: {:?}", editor.text());
    println!("selection: {:?}", editor.selection());
    println!("caret: {:?}", editor.caret_rect());
    println!("registered fonts: {}", editor.fonts().registry().len());
    println!("paint commands: {}", scene.commands().len());

    let context = ImeBridge::context(
        editor.editor().document(),
        editor.selection(),
        editor.caret_rect(),
        TextInputKind::Multiline,
    );
    println!(
        "IME context: allowed={}, caret={:?}, surrounding={:?}",
        context.allowed,
        context.cursor_area,
        context
            .surrounding_text
            .map(|surrounding| surrounding.selection)
    );
}
