//! Exit criterion: no mail-specific widget exists in RustUI.
//!
//! This guards the public widget inventory: every `pub struct`/`pub enum` in
//! `rustui-widgets` must be general purpose. Mail, account and message-store
//! concepts belong to the application (SparkPC Mail), not the framework.

use std::path::{Path, PathBuf};

/// Terms that would indicate an application-specific widget.
const FORBIDDEN: &[&str] = &[
    "mail",
    "inbox",
    "outbox",
    "folder",
    "composer",
    "message_list",
    "reading_pane",
    "attachment",
];

fn rust_sources(directory: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(directory).expect("widget sources");
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_mail_specific_widget_types() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&root, &mut files);
    assert!(!files.is_empty());

    let mut checked = 0;
    for file in files {
        let source = std::fs::read_to_string(&file).expect("read source");
        for line in source.lines() {
            let line = line.trim_start();
            let Some(rest) = line
                .strip_prefix("pub struct ")
                .or_else(|| line.strip_prefix("pub enum "))
            else {
                continue;
            };
            let name = rest
                .split(|character: char| !character.is_alphanumeric() && character != '_')
                .next()
                .unwrap_or("");
            let lower = name.to_ascii_lowercase();
            for term in FORBIDDEN {
                assert!(
                    !lower.contains(term),
                    "`{name}` in {} looks like a mail-specific widget",
                    file.display()
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 50, "the scan found the widget inventory: {checked}");
}

#[test]
fn the_mail_shell_uses_only_general_widgets() {
    // The shell test is the positive counterpart: it builds a mail-style UI
    // from general-purpose widgets only, with no mail widget to import.
    let shell = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mail_shell.rs"),
    )
    .expect("mail shell test");
    for term in FORBIDDEN {
        let import = format!("::{term}");
        assert!(
            !shell.to_ascii_lowercase().contains(&import),
            "the shell imports something named `{term}`"
        );
    }
}
