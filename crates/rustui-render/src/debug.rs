//! A renderer that prints a scene as text, for headless examples and tests.

use std::convert::Infallible;
use std::fmt::Write;

use crate::renderer::{RenderTarget, Renderer};
use crate::scene::{PaintCommand, Scene};

/// Formats paint commands into an inspectable string.
#[derive(Debug, Default)]
pub struct DebugRenderer {
    output: String,
}

impl DebugRenderer {
    /// Creates an empty renderer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The output of the last [`Renderer::render`] call.
    #[must_use]
    pub fn output(&self) -> &str {
        &self.output
    }

    /// Clears the output.
    pub fn clear(&mut self) {
        self.output.clear();
    }
}

impl Renderer for DebugRenderer {
    type Error = Infallible;

    fn render(&mut self, scene: &Scene, target: &RenderTarget) -> Result<(), Self::Error> {
        self.output.clear();
        let _ = writeln!(
            self.output,
            "render {}x{} @ {}x",
            target.size.width, target.size.height, target.scale_factor
        );
        for command in scene.commands() {
            match command {
                PaintCommand::FillRect { rect, color } => {
                    let _ = writeln!(
                        self.output,
                        "fill rect {:.1},{:.1} {:.1}x{:.1} rgba({},{},{},{})",
                        rect.x, rect.y, rect.width, rect.height, color.r, color.g, color.b, color.a
                    );
                }
                PaintCommand::StrokeRect { rect, width, color } => {
                    let _ = writeln!(
                        self.output,
                        "stroke rect {:.1},{:.1} {:.1}x{:.1} width {:.1} rgba({},{},{},{})",
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        width,
                        color.r,
                        color.g,
                        color.b,
                        color.a
                    );
                }
                PaintCommand::FillPath { path, color } => {
                    let _ = writeln!(
                        self.output,
                        "fill path ({} verbs) rgba({},{},{},{})",
                        path.verbs.len(),
                        color.r,
                        color.g,
                        color.b,
                        color.a
                    );
                }
                PaintCommand::StrokePath { path, width, color } => {
                    let _ = writeln!(
                        self.output,
                        "stroke path ({} verbs) width {:.1} rgba({},{},{},{})",
                        path.verbs.len(),
                        width,
                        color.r,
                        color.g,
                        color.b,
                        color.a
                    );
                }
                PaintCommand::DrawText { origin, run } => {
                    let _ = writeln!(
                        self.output,
                        "text at {:.1},{:.1} font {} size {:.1} glyphs {} rgba({},{},{},{})",
                        origin.x,
                        origin.y,
                        run.font.raw(),
                        run.size,
                        run.glyphs.len(),
                        run.color.r,
                        run.color.g,
                        run.color.b,
                        run.color.a
                    );
                }
                PaintCommand::DrawImage {
                    rect,
                    image,
                    fit,
                    opacity,
                } => {
                    let _ = writeln!(
                        self.output,
                        "image {} at {:.1},{:.1} {:.1}x{:.1} fit {:?} opacity {:.2}",
                        image.raw(),
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        fit,
                        opacity
                    );
                }
                PaintCommand::PushClip { rect } => {
                    let _ = writeln!(
                        self.output,
                        "push clip {:.1},{:.1} {:.1}x{:.1}",
                        rect.x, rect.y, rect.width, rect.height
                    );
                }
                PaintCommand::PopClip => {
                    let _ = writeln!(self.output, "pop clip");
                }
                PaintCommand::PushLayer { layer } => {
                    let _ = writeln!(
                        self.output,
                        "push layer {} opacity {:.2}",
                        layer.id.raw(),
                        layer.opacity
                    );
                }
                PaintCommand::PopLayer => {
                    let _ = writeln!(self.output, "pop layer");
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::painter::Painter;
    use rustui_core::color::Color;
    use rustui_core::geometry::Rect;

    #[test]
    fn formats_commands() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(1.0, 2.0, 3.0, 4.0), Color::BLACK);
        scene.push_clip(Rect::new(0.0, 0.0, 10.0, 10.0));
        scene.pop_clip();

        let mut renderer = DebugRenderer::default();
        renderer
            .render(
                &scene,
                &RenderTarget::new(rustui_core::geometry::Size::new(10.0, 10.0), 1.0),
            )
            .unwrap();
        let output = renderer.output();
        assert!(output.contains("render 10x10"));
        assert!(output.contains("fill rect 1.0,2.0 3.0x4.0"));
        assert!(output.contains("push clip"));
        assert!(output.contains("pop clip"));
    }

    #[test]
    fn physical_size_rounds_up() {
        let target = RenderTarget::new(rustui_core::geometry::Size::new(10.2, 4.0), 2.0);
        assert_eq!(target.physical_size(), (21, 8));
    }
}
