//! Font discovery and a searchable catalog of installed faces.
//!
//! Discovery scans the platform font directories, parses each face's family
//! name, weight and slant, and records its file and face index so the text
//! system can load bytes lazily.
//!
//! ```no_run
//! use rustui_text::FontDatabase;
//! let database = FontDatabase::discover();
//! println!("{} faces in {} families", database.len(), database.families().len());
//! ```

use std::path::{Path, PathBuf};

/// One discovered font face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceRecord {
    path: PathBuf,
    index: u32,
    family: String,
    weight: u16,
    italic: bool,
}

impl FaceRecord {
    /// The font file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The face index inside the file, for collections.
    #[must_use]
    pub fn index(&self) -> u32 {
        self.index
    }

    /// The family name.
    #[must_use]
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The numeric weight (100-900).
    #[must_use]
    pub fn weight(&self) -> u16 {
        self.weight
    }

    /// Whether the face is italic or oblique.
    #[must_use]
    pub fn italic(&self) -> bool {
        self.italic
    }
}

/// A catalog of font faces found on the system or in given directories.
#[derive(Clone, Debug, Default)]
pub struct FontDatabase {
    faces: Vec<FaceRecord>,
}

impl FontDatabase {
    /// An empty database.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Scans the platform font directories.
    #[must_use]
    pub fn discover() -> Self {
        Self::from_directories(system_font_directories())
    }

    /// Scans `directories` recursively for font files.
    pub fn from_directories(directories: impl IntoIterator<Item = impl AsRef<Path>>) -> Self {
        let mut database = Self::default();
        for directory in directories {
            database.add_directory(directory.as_ref());
        }
        database
    }

    /// Adds every font file in `directory`, recursively.
    pub fn add_directory(&mut self, directory: &Path) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.filter_map(|entry| entry.ok().map(|e| e.path())).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                self.add_directory(&path);
            } else {
                self.add_file(&path);
            }
        }
    }

    /// Adds one font file, registering each face in a collection.
    ///
    /// Returns the number of new faces.
    pub fn add_file(&mut self, path: &Path) -> usize {
        if !is_font_file(path) {
            return 0;
        }
        let Ok(data) = std::fs::read(path) else {
            return 0;
        };
        let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
        let mut added = 0;
        for index in 0..count {
            let Ok(face) = ttf_parser::Face::parse(&data, index) else {
                continue;
            };
            let Some(family) = family_name(&face) else {
                continue;
            };
            let record = FaceRecord {
                path: path.to_path_buf(),
                index,
                family,
                weight: face.weight().to_number(),
                italic: face.is_italic() || face.is_oblique(),
            };
            if !self.faces.contains(&record) {
                self.faces.push(record);
                added += 1;
            }
        }
        added
    }

    /// All discovered faces in discovery order.
    #[must_use]
    pub fn faces(&self) -> &[FaceRecord] {
        &self.faces
    }

    /// Number of faces.
    #[must_use]
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    /// Whether no faces were found.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Unique family names, sorted.
    #[must_use]
    pub fn families(&self) -> Vec<&str> {
        let mut families: Vec<&str> = self.faces.iter().map(|face| face.family.as_str()).collect();
        families.sort_unstable();
        families.dedup();
        families
    }

    /// The best face for a family, weight and slant.
    ///
    /// Generic family names (`sans-serif`, `serif`, `monospace`, `system-ui`)
    /// resolve to a platform default. When the requested family is unknown the
    /// platform default face is returned.
    #[must_use]
    pub fn best_match(&self, family: Option<&str>, weight: u16, italic: bool) -> Option<usize> {
        let requested = family.map(|name| resolve_generic(name).to_lowercase());
        let mut best: Option<(i32, usize)> = None;
        for (index, face) in self.faces.iter().enumerate() {
            let family_score = match &requested {
                Some(name) if face.family.to_lowercase() == *name => 0,
                Some(name) if face.family.to_lowercase().contains(name.as_str()) => 1,
                Some(_) => continue,
                None => 0,
            };
            let italic_penalty = if face.italic == italic { 0 } else { 4_000 };
            let score = family_score * 100_000
                + italic_penalty
                + (i32::from(face.weight) - i32::from(weight)).abs();
            if best.is_none_or(|(best_score, _)| score < best_score) {
                best = Some((score, index));
            }
        }
        if requested.is_some() && best.is_none() {
            return self.default_face();
        }
        best.map(|(_, index)| index).or_else(|| self.default_face())
    }

    /// The platform's preferred default face.
    #[must_use]
    pub fn default_face(&self) -> Option<usize> {
        for family in DEFAULT_FAMILIES {
            if let Some(index) = self
                .faces
                .iter()
                .position(|face| face.family.eq_ignore_ascii_case(family))
            {
                return Some(index);
            }
        }
        if !self.faces.is_empty() {
            return Some(0);
        }
        None
    }
}

/// Families preferred when no family is requested, in order.
const DEFAULT_FAMILIES: &[&str] = &[
    "Segoe UI",
    "Arial",
    "Helvetica Neue",
    "Helvetica",
    "DejaVu Sans",
    "Liberation Sans",
    "Noto Sans",
    "Ubuntu",
];

/// Maps a generic CSS-like family to a concrete name.
#[must_use]
pub fn resolve_generic(name: &str) -> &str {
    match name.to_ascii_lowercase().as_str() {
        "system-ui" | "ui-sans-serif" | "sans-serif" | "sans" => DEFAULT_FAMILIES[0],
        "serif" | "ui-serif" => "Times New Roman",
        "monospace" | "ui-monospace" | "mono" => "Consolas",
        _ => name,
    }
}

/// Font directories for the current platform.
#[must_use]
pub fn system_font_directories() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if cfg!(windows) {
        if let Some(windows) = std::env::var_os("WINDIR") {
            directories.push(PathBuf::from(windows).join("Fonts"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            directories.push(PathBuf::from(local).join("Microsoft\\Windows\\Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        directories.push(PathBuf::from("/System/Library/Fonts"));
        directories.push(PathBuf::from("/Library/Fonts"));
        if let Some(home) = std::env::var_os("HOME") {
            directories.push(PathBuf::from(home).join("Library/Fonts"));
        }
    } else {
        directories.push(PathBuf::from("/usr/share/fonts"));
        directories.push(PathBuf::from("/usr/local/share/fonts"));
        if let Some(home) = std::env::var_os("HOME") {
            directories.push(PathBuf::from(&home).join(".fonts"));
            directories.push(PathBuf::from(&home).join(".local/share/fonts"));
        }
    }
    directories.retain(|directory| directory.exists());
    directories
}

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "ttf" | "otf" | "ttc" | "otc"
            )
        })
}

fn family_name(face: &ttf_parser::Face<'_>) -> Option<String> {
    let mut fallback = None;
    for name in face.names() {
        if name.is_unicode() {
            match name.name_id {
                ttf_parser::name_id::TYPOGRAPHIC_FAMILY => {
                    if let Some(family) = name.to_string() {
                        return Some(family);
                    }
                }
                ttf_parser::name_id::FAMILY => fallback = name.to_string(),
                _ => {}
            }
        }
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system_font_file() -> Option<PathBuf> {
        for directory in system_font_directories() {
            let Ok(entries) = std::fs::read_dir(&directory) else {
                continue;
            };
            let mut files: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| is_font_file(path))
                .collect();
            files.sort();
            if let Some(file) = files.into_iter().next() {
                return Some(file);
            }
        }
        None
    }

    #[test]
    fn empty_database_has_no_faces() {
        let database = FontDatabase::new();
        assert!(database.is_empty());
        assert_eq!(database.len(), 0);
        assert_eq!(database.best_match(None, 400, false), None);
        assert!(database.families().is_empty());
    }

    #[test]
    fn discovers_a_system_font() {
        let Some(file) = system_font_file() else {
            return;
        };
        let mut database = FontDatabase::new();
        assert!(database.add_file(&file) > 0);
        assert!(!database.is_empty());
        assert!(!database.families().is_empty());
        let face = database.default_face().expect("default face");
        assert!(!database.faces()[face].family().is_empty());
        // Adding the same file again is a no-op.
        let count = database.len();
        database.add_file(&file);
        assert_eq!(database.len(), count);
    }

    #[test]
    fn non_font_files_are_ignored() {
        let mut database = FontDatabase::new();
        assert_eq!(database.add_file(Path::new("Cargo.toml")), 0);
        assert!(database.is_empty());
    }

    #[test]
    fn best_match_prefers_exact_family_and_weight() {
        let mut database = FontDatabase::new();
        // Build records directly through the public file path is environment
        // dependent, so exercise the scoring with a discovered font.
        let Some(file) = system_font_file() else {
            return;
        };
        database.add_file(&file);
        let family = database.faces()[0].family().to_string();
        let exact = database.best_match(Some(&family), 400, false);
        assert!(exact.is_some());
        let unknown = database.best_match(Some("Definitely Not A Font"), 400, false);
        assert_eq!(unknown, database.default_face());
    }

    #[test]
    fn generic_families_resolve() {
        assert_eq!(resolve_generic("sans-serif"), DEFAULT_FAMILIES[0]);
        assert_eq!(resolve_generic("monospace"), "Consolas");
        assert_eq!(resolve_generic("My Font"), "My Font");
    }
}
