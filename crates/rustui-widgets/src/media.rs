//! Image and media-placeholder widgets.

use rustui_core::accessibility::Role;
use rustui_core::geometry::{Constraints, Size};
use rustui_render::command::{ImageFit, ImageId};
use rustui_render::placeholder::{MediaKind, PlaceholderStyle, paint_placeholder};

use crate::context::{MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

fn preferred_size(size: Option<Size>, constraints: Constraints) -> Size {
    let desired = size.unwrap_or_else(|| {
        let max = constraints.max;
        if max.width.is_finite() && max.height.is_finite() {
            max
        } else {
            constraints.min
        }
    });
    constraints.constrain(desired)
}

/// Draws an image registered in an
/// [`ImageRegistry`](https://docs.rs/rustui-image).
///
/// The widget only holds an [`ImageId`]; decoding and pixel storage belong to
/// the image registry supplied to the renderer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image {
    image: ImageId,
    fit: ImageFit,
    opacity: f32,
    size: Option<Size>,
}

impl Image {
    /// Shows `image`, fitted with [`ImageFit::Contain`].
    #[must_use]
    pub fn new(image: ImageId) -> Self {
        Self {
            image,
            fit: ImageFit::Contain,
            opacity: 1.0,
            size: None,
        }
    }

    /// Fixes the widget's size instead of filling the constraints.
    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets how the image is fitted into the widget rectangle.
    #[must_use]
    pub fn with_fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets opacity in `[0, 1]`.
    #[must_use]
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// The image being shown.
    #[must_use]
    pub fn image(&self) -> ImageId {
        self.image
    }
}

impl Widget for Image {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        preferred_size(self.size, constraints)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        ctx.painter.draw_image(ctx.rect, self.image, self.fit, self.opacity);
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Image;
    }
}

/// A stand-in for media that is missing, loading or unsupported.
///
/// The placeholder is drawn with painter primitives, so it works without a
/// decoded image. Pair it with an [`Image`] that appears once the media loads.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaPlaceholder {
    kind: MediaKind,
    style: Option<PlaceholderStyle>,
    size: Option<Size>,
}

impl MediaPlaceholder {
    /// A placeholder for `kind`.
    #[must_use]
    pub fn new(kind: MediaKind) -> Self {
        Self {
            kind,
            style: None,
            size: None,
        }
    }

    /// Overrides the placeholder colors.
    #[must_use]
    pub fn with_style(mut self, style: PlaceholderStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Fixes the widget's size instead of filling the constraints.
    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// The media kind.
    #[must_use]
    pub fn kind(&self) -> MediaKind {
        self.kind
    }
}

impl Widget for MediaPlaceholder {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        preferred_size(self.size, constraints)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        paint_placeholder(
            ctx.painter,
            ctx.rect,
            self.kind,
            self.style.unwrap_or_default(),
        );
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Image;
        node.label = Some(
            match self.kind {
                MediaKind::Image => "Image",
                MediaKind::Audio => "Audio",
                MediaKind::Video => "Video",
            }
            .to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{MeasureCtx, PaintCtx};
    use crate::theme::Theme;
    use rustui_core::geometry::Rect;
    use rustui_render::scene::{PaintCommand, Scene};
    use rustui_render::text::SimpleTextSystem;

    fn measure_widget(widget: &mut dyn Widget, constraints: Constraints) -> Size {
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        widget.measure(&mut ctx, &mut [], constraints)
    }

    fn paint_widget(widget: &mut dyn Widget, rect: Rect) -> Scene {
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect,
            scale_factor: 1.0,
        };
        widget.paint(&mut ctx, &[]);
        scene
    }

    #[test]
    fn image_fills_constraints_by_default() {
        let mut image = Image::new(ImageId::from_raw(0));
        let size = measure_widget(&mut image, Constraints::loose(Size::new(120.0, 80.0)));
        assert_eq!(size, Size::new(120.0, 80.0));
    }

    #[test]
    fn image_uses_explicit_size() {
        let mut image = Image::new(ImageId::from_raw(0)).with_size(Size::new(32.0, 16.0));
        let size = measure_widget(&mut image, Constraints::loose(Size::new(120.0, 80.0)));
        assert_eq!(size, Size::new(32.0, 16.0));
    }

    #[test]
    fn image_paints_a_draw_image_command() {
        let mut image = Image::new(ImageId::from_raw(7)).with_opacity(0.5);
        let scene = paint_widget(&mut image, Rect::new(0.0, 0.0, 10.0, 10.0));
        assert!(matches!(
            scene.commands()[0],
            PaintCommand::DrawImage { image, opacity, .. } if image.raw() == 7 && opacity == 0.5
        ));
    }

    #[test]
    fn placeholder_paints_background_and_icon() {
        let mut placeholder = MediaPlaceholder::new(MediaKind::Video);
        let scene = paint_widget(&mut placeholder, Rect::new(0.0, 0.0, 64.0, 48.0));
        assert!(matches!(scene.commands()[0], PaintCommand::FillRect { .. }));
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::FillPath { .. }))
        );
    }

    #[test]
    fn placeholder_accessibility_describes_the_kind() {
        let placeholder = MediaPlaceholder::new(MediaKind::Audio);
        let mut node = rustui_core::accessibility::AccessNode::default();
        placeholder.accessibility(&mut node);
        assert_eq!(node.role, Role::Image);
        assert_eq!(node.label.as_deref(), Some("Audio"));
    }
}
