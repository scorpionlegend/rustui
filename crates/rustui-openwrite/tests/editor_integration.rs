//! Integration tests for [`OpenWriteEditor`] with a fake clipboard and the
//! headless software renderer.

use rustui_openwrite::rustui::core::clipboard::{Clipboard, ClipboardError};
use rustui_openwrite::rustui::core::event::{Event, EventPhase, PointerKind};
use rustui_openwrite::rustui::core::geometry::{Point, Rect, Size};
use rustui_openwrite::rustui::core::id::WidgetId;
use rustui_openwrite::rustui::core::ime::{ImeEvent, TextInputKind};
use rustui_openwrite::rustui::core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
use rustui_openwrite::rustui::core::text_input::TextInputClient;
use rustui_openwrite::rustui::prelude::*;
use rustui_openwrite::rustui::render::renderer::{RenderTarget, Renderer};
use rustui_openwrite::rustui::widgets::{EventCtx, Theme};
use rustui_openwrite::OpenWriteEditor;
use rustui_render_software::{SoftwareRenderer, Surface};

#[derive(Default)]
struct FakeClipboard {
    text: Option<String>,
    html: Option<String>,
}

impl Clipboard for FakeClipboard {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        Ok(self.text.clone())
    }

    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.text = Some(text.to_owned());
        Ok(())
    }

    fn read_html(&mut self) -> Result<Option<String>, ClipboardError> {
        Ok(self.html.clone())
    }

    fn write_html(&mut self, html: &str) -> Result<(), ClipboardError> {
        self.html = Some(html.to_owned());
        Ok(())
    }
}

fn shortcut(character: char) -> Event {
    Event::Keyboard(KeyEvent::new(
        Key::Character(character.to_string()),
        KeyState::Pressed,
        Modifiers::CONTROL,
    ))
}

fn paint(editor: &mut OpenWriteEditor, rect: Rect) -> Scene {
    TextInputClient::focus_changed(editor, true);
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
    scene
}

fn render(editor: &OpenWriteEditor, scene: &Scene, size: Size) -> Surface {
    let mut renderer = SoftwareRenderer::new()
        .with_resources(Box::new(editor.fonts().registry().clone()));
    renderer
        .render(scene, &RenderTarget::new(size, 1.0))
        .expect("infallible");
    renderer.surface().clone()
}

fn opaque(surface: &Surface) -> usize {
    surface.pixels().iter().filter(|pixel| pixel[3] > 0).count()
}

fn dispatch(
    editor: &mut OpenWriteEditor,
    clipboard: &mut FakeClipboard,
    event: &Event,
) -> EventResult {
    let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), Some(&mut *clipboard));
    ctx.rect = Rect::new(0.0, 0.0, 320.0, 160.0);
    editor.event(&mut ctx, &mut [], event)
}

#[test]
fn typed_text_renders_headlessly() {
    let mut editor = OpenWriteEditor::empty();
    editor.text_event("Hello, headless editor!");

    let rect = Rect::new(0.0, 0.0, 320.0, 160.0);
    let scene = paint(&mut editor, rect);
    assert!(!scene.is_empty());

    let surface = render(&editor, &scene, rect.size());
    assert_eq!((surface.width(), surface.height()), (320, 160));
    assert!(opaque(&surface) > 500, "the editor paints its surface");

    if !editor.fonts().registry().is_empty() {
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::DrawText { .. })),
            "text is painted as glyph runs"
        );
    }
}

#[test]
fn caret_and_ime_context_agree_after_painting() {
    let mut editor = OpenWriteEditor::from_text("hello").expect("editor");
    let rect = Rect::new(10.0, 20.0, 300.0, 120.0);
    let _scene = paint(&mut editor, rect);

    let caret = TextInputClient::caret_rect(&editor).expect("caret");
    assert!(caret.x >= rect.x && caret.y >= rect.y);
    assert!(caret.x <= rect.right() && caret.y <= rect.bottom());

    let context = editor.ime_context();
    assert!(context.allowed);
    assert_eq!(context.cursor_area, caret);
    assert_eq!(context.kind, TextInputKind::Multiline);
    let surrounding = context.surrounding_text.expect("surrounding text");
    assert_eq!(surrounding.text, "hello");
    assert_eq!(surrounding.selection, 5..5);
}

#[test]
fn copy_and_paste_round_trip_through_the_clipboard() {
    let mut source = OpenWriteEditor::from_text("hello clipboard").expect("editor");
    source.editor_mut().select_all();
    let mut clipboard = FakeClipboard::default();
    assert!(dispatch(&mut source, &mut clipboard, &shortcut('c')).handled);
    assert_eq!(clipboard.text.as_deref(), Some("hello clipboard"));
    assert!(
        clipboard.html.as_deref().is_some_and(|html| html.contains("hello")),
        "html is offered too: {:?}",
        clipboard.html
    );

    let mut destination = OpenWriteEditor::empty();
    assert!(dispatch(&mut destination, &mut clipboard, &shortcut('v')).handled);
    assert_eq!(destination.text(), "hello clipboard");
}

#[test]
fn paste_prefers_html_over_plain_text() {
    let mut editor = OpenWriteEditor::empty();
    let mut clipboard = FakeClipboard {
        text: Some("plain".into()),
        html: Some("<p><strong>rich</strong></p>".into()),
    };
    assert!(dispatch(&mut editor, &mut clipboard, &shortcut('v')).handled);
    assert!(editor.text().contains("rich"), "got {:?}", editor.text());
}

#[test]
fn ime_preedit_then_commit_renders() {
    let mut editor = OpenWriteEditor::empty();
    let rect = Rect::new(0.0, 0.0, 240.0, 96.0);

    editor.ime_event(ImeEvent::preedit("かな"));
    assert!(editor.editor().is_composing());
    assert_eq!(editor.text(), "");
    let scene = paint(&mut editor, rect);
    let surface = render(&editor, &scene, rect.size());
    assert!(opaque(&surface) > 100, "the preedit preview paints");

    editor.ime_event(ImeEvent::Commit("仮名".into()));
    assert!(!editor.editor().is_composing());
    assert_eq!(editor.text(), "仮名");
    let scene = paint(&mut editor, rect);
    let _surface = render(&editor, &scene, rect.size());
}

#[test]
fn ime_cancel_leaves_the_document_unchanged() {
    let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
    editor.ime_event(ImeEvent::preedit("xyz"));
    editor.ime_event(ImeEvent::Cancel);
    assert_eq!(editor.text(), "abc");
    assert!(!editor.editor().is_composing());
}

#[test]
fn pointer_hit_testing_moves_the_caret() {
    let mut editor = OpenWriteEditor::from_text("hello world").expect("editor");
    let rect = Rect::new(0.0, 0.0, 320.0, 120.0);
    let _scene = paint(&mut editor, rect);

    let mut pointer = PointerEvent::new(Point::new(300.0, 24.0), PointerKind::Down);
    pointer.button = Some(PointerButton::Primary);
    let mut clipboard = FakeClipboard::default();
    dispatch(&mut editor, &mut clipboard, &Event::Pointer(pointer));
    assert!(
        editor.selection().focus().offset() > 0,
        "a click near the right edge moves the caret forward"
    );
}

#[test]
fn format_undo_redo_and_copy_paste_workflow() {
    use rustui_openwrite::openwrite::to_html_fragment;

    let mut editor = OpenWriteEditor::from_text("hello").expect("editor");
    let mut clipboard = FakeClipboard::default();
    editor.editor_mut().select_all();

    assert!(dispatch(&mut editor, &mut clipboard, &shortcut('b')).handled);
    let bold = to_html_fragment(editor.editor().document()).expect("html");
    assert!(
        bold.to_lowercase().contains("bold")
            || bold.contains("<strong")
            || bold.contains("700"),
        "bold is exported: {bold}"
    );

    assert!(dispatch(&mut editor, &mut clipboard, &shortcut('z')).handled);
    let plain = to_html_fragment(editor.editor().document()).expect("html");
    assert!(!plain.contains("<strong"), "undo removes bold: {plain}");

    assert!(dispatch(&mut editor, &mut clipboard, &shortcut('y')).handled);
    let bold = to_html_fragment(editor.editor().document()).expect("html");
    assert!(
        bold.to_lowercase().contains("bold") || bold.contains("<strong"),
        "redo restores bold: {bold}"
    );

    editor.editor_mut().select_all();
    assert!(dispatch(&mut editor, &mut clipboard, &shortcut('c')).handled);
    let mut destination = OpenWriteEditor::empty();
    assert!(dispatch(&mut destination, &mut clipboard, &shortcut('v')).handled);
    assert_eq!(destination.text(), "hello");
}

#[test]
fn keyboard_commands_edit_through_the_widget() {
    let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
    let mut clipboard = FakeClipboard::default();
    let backspace = Event::Keyboard(KeyEvent::new(
        Key::Named(NamedKey::Backspace),
        KeyState::Pressed,
        Modifiers::NONE,
    ));
    assert!(dispatch(&mut editor, &mut clipboard, &backspace).handled);
    assert_eq!(editor.text(), "ab");
}
