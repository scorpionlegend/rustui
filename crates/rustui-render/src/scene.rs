//! A recorded list of drawing commands.

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect};

use crate::command::{GlyphRun, ImageFit, ImageId, Path};
use crate::painter::{Layer, Painter};

/// One recorded drawing command.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PaintCommand {
    /// Fill a rectangle.
    FillRect {
        /// Destination.
        rect: Rect,
        /// Fill color.
        color: Color,
    },
    /// Stroke a rectangle.
    StrokeRect {
        /// Rectangle.
        rect: Rect,
        /// Line width.
        width: f32,
        /// Line color.
        color: Color,
    },
    /// Fill a path.
    FillPath {
        /// Path.
        path: Path,
        /// Fill color.
        color: Color,
    },
    /// Stroke a path.
    StrokePath {
        /// Path.
        path: Path,
        /// Line width.
        width: f32,
        /// Line color.
        color: Color,
    },
    /// Draw shaped text.
    DrawText {
        /// Origin of the run.
        origin: Point,
        /// Shaped glyphs.
        run: GlyphRun,
    },
    /// Draw an image.
    DrawImage {
        /// Destination.
        rect: Rect,
        /// Image resource.
        image: ImageId,
        /// Fit mode.
        fit: ImageFit,
        /// Opacity in `[0, 1]`.
        opacity: f32,
    },
    /// Push a clip rectangle.
    PushClip {
        /// Clip in window coordinates.
        rect: Rect,
    },
    /// Pop the current clip.
    PopClip,
    /// Push a compositing layer.
    PushLayer {
        /// Layer parameters.
        layer: Layer,
    },
    /// Pop the current layer.
    PopLayer,
}

/// A recorded sequence of paint commands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    commands: Vec<PaintCommand>,
}

impl Scene {
    /// An empty scene.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The recorded commands in painting order.
    #[must_use]
    pub fn commands(&self) -> &[PaintCommand] {
        &self.commands
    }

    /// Removes every command.
    pub fn clear(&mut self) {
        self.commands.clear();
    }

    /// Whether no commands were recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Records one command.
    pub fn push(&mut self, command: PaintCommand) {
        self.commands.push(command);
    }
}

impl Painter for Scene {
    fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.push(PaintCommand::FillRect { rect, color });
    }

    fn stroke_rect(&mut self, rect: Rect, width: f32, color: Color) {
        self.push(PaintCommand::StrokeRect { rect, width, color });
    }

    fn fill_path(&mut self, path: &Path, color: Color) {
        self.push(PaintCommand::FillPath {
            path: path.clone(),
            color,
        });
    }

    fn stroke_path(&mut self, path: &Path, width: f32, color: Color) {
        self.push(PaintCommand::StrokePath {
            path: path.clone(),
            width,
            color,
        });
    }

    fn draw_text(&mut self, origin: Point, run: &GlyphRun) {
        self.push(PaintCommand::DrawText {
            origin,
            run: run.clone(),
        });
    }

    fn draw_image(&mut self, rect: Rect, image: ImageId, fit: ImageFit, opacity: f32) {
        self.push(PaintCommand::DrawImage {
            rect,
            image,
            fit,
            opacity,
        });
    }

    fn push_clip(&mut self, rect: Rect) {
        self.push(PaintCommand::PushClip { rect });
    }

    fn pop_clip(&mut self) {
        self.push(PaintCommand::PopClip);
    }

    fn push_layer(&mut self, layer: Layer) {
        self.push(PaintCommand::PushLayer { layer });
    }

    fn pop_layer(&mut self) {
        self.push(PaintCommand::PopLayer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_records_in_order() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::BLACK);
        scene.push_clip(Rect::new(0.0, 0.0, 5.0, 5.0));
        scene.pop_clip();

        assert_eq!(scene.commands().len(), 3);
        assert!(matches!(scene.commands()[0], PaintCommand::FillRect { .. }));
        assert!(matches!(scene.commands()[1], PaintCommand::PushClip { .. }));
        assert_eq!(scene.commands()[2], PaintCommand::PopClip);

        scene.clear();
        assert!(scene.is_empty());
    }
}
