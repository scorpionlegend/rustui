//! Font bridge: OpenWrite font faces to RustUI font resources.
//!
//! OpenWrite identifies faces with [`FontFaceId`] handles from its
//! [`FontManager`]. RustUI renderers consume font bytes through a
//! [`FontRegistry`] keyed by [`FontId`]. [`FontBridge`] resolves a face with
//! [`FontManager::with_face_data`], registers the bytes once and caches the
//! resulting ID.
//!
//! ```
//! use rustui_openwrite::fonts::FontBridge;
//! use rustui_openwrite::rustui::render::renderer::ResourceProvider;
//!
//! let mut bridge = FontBridge::with_system_fonts();
//! if let Some(face) = bridge.fonts().face_ids().first().copied() {
//!     let id = bridge.resolve(face).expect("registered");
//!     assert_eq!(bridge.resolve(face), Some(id), "ids are stable");
//!     assert!(bridge.registry().font(id).is_some());
//! }
//! ```

use std::collections::HashMap;

use openwrite::{FontFaceId, FontManager};

use crate::paint::FontResolver;
use crate::rustui::render::command::FontId;
use crate::rustui::render::renderer::FontRegistry;

/// Maps OpenWrite font faces to registered RustUI font IDs.
#[derive(Clone, Debug, Default)]
pub struct FontBridge {
    fonts: FontManager,
    registry: FontRegistry,
    faces: HashMap<FontFaceId, FontId>,
}

impl FontBridge {
    /// A bridge over `fonts` with an empty registry.
    #[must_use]
    pub fn new(fonts: FontManager) -> Self {
        Self {
            fonts,
            registry: FontRegistry::new(),
            faces: HashMap::new(),
        }
    }

    /// A bridge over the system fonts.
    #[must_use]
    pub fn with_system_fonts() -> Self {
        Self::new(FontManager::with_system_fonts())
    }

    /// The OpenWrite font manager used for face data.
    #[must_use]
    pub fn fonts(&self) -> &FontManager {
        &self.fonts
    }

    /// The RustUI registry holding resolved font bytes.
    ///
    /// Hand this to a renderer through its resource provider.
    #[must_use]
    pub fn registry(&self) -> &FontRegistry {
        &self.registry
    }

    /// Resolves `face`, registering its bytes on first use.
    ///
    /// Returns `None` when the face is unknown to the font manager.
    pub fn resolve(&mut self, face: FontFaceId) -> Option<FontId> {
        if let Some(&id) = self.faces.get(&face) {
            return Some(id);
        }
        let (data, index) =
            self.fonts
                .with_face_data(face, |data, index| (data.to_vec(), index))?;
        let id = self.registry.register(data, index);
        self.faces.insert(face, id);
        Some(id)
    }

    /// Number of resolved faces.
    #[must_use]
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    /// Whether no face has been resolved yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }
}

impl FontResolver for FontBridge {
    fn resolve(&mut self, face: FontFaceId) -> Option<FontId> {
        FontBridge::resolve(self, face)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::PaintBridge;
    use crate::rustui::render::renderer::ResourceProvider;
    use crate::rustui::render::scene::{PaintCommand, Scene};
    use openwrite::{CharacterFormat, Document, LayoutOptions, Paragraph, TextShaper};

    #[test]
    fn resolves_a_system_face_once() {
        let mut bridge = FontBridge::with_system_fonts();
        let Some(face) = bridge.fonts().face_ids().first().copied() else {
            return;
        };
        assert!(bridge.is_empty());
        let first = bridge.resolve(face).expect("resolved");
        assert_eq!(bridge.len(), 1);
        assert_eq!(bridge.resolve(face), Some(first));
        assert_eq!(bridge.len(), 1, "cached");
        assert!(bridge.registry().font(first).is_some());
        assert_eq!(
            bridge.registry().font_index(first),
            bridge.registry().get(first).map_or(0, |entry| entry.index())
        );
    }

    #[test]
    fn face_data_matches_the_registered_bytes() {
        let mut bridge = FontBridge::with_system_fonts();
        let Some(face) = bridge.fonts().face_ids().first().copied() else {
            return;
        };
        let id = bridge.resolve(face).expect("resolved");
        let registered = bridge.registry().font(id).expect("bytes").to_vec();
        let from_engine = bridge
            .fonts()
            .with_face_data(face, |data, _| data.to_vec())
            .expect("face data");
        assert_eq!(registered, from_engine);
    }

    #[test]
    fn paints_a_layout_through_the_bridge() {
        let shaper = TextShaper::with_system_fonts();
        if shaper.fonts().is_empty() {
            return;
        }
        let mut document = Document::new();
        let mut paragraph = Paragraph::new();
        paragraph
            .push_text("hello", CharacterFormat::default())
            .unwrap();
        document.push_paragraph(paragraph).unwrap();
        let layout = document.layout(&shaper, &LayoutOptions::new(200.0)).unwrap();

        let mut bridge = FontBridge::new(shaper.fonts().clone());
        let mut scene = Scene::new();
        {
            let mut paint = PaintBridge::new(&mut scene, &mut bridge);
            openwrite::render(&layout.display_list(), &mut paint).unwrap();
        }
        assert!(!bridge.is_empty());
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::DrawText { .. }))
        );
    }
}
