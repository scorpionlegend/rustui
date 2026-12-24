//! `.rui` is optional: no other crate in the workspace may depend on it, so
//! applications written only in Rust never build the parser.

use std::fs;
use std::path::Path;

#[test]
fn no_other_crate_depends_on_the_rui_frontend() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates directory");
    let mut checked = 0;
    for entry in fs::read_dir(crates).expect("read crates directory") {
        let directory = entry.expect("directory entry").path();
        if directory.file_name().is_some_and(|name| name == "rustui-rui") {
            continue;
        }
        let Ok(manifest) = fs::read_to_string(directory.join("Cargo.toml")) else {
            continue;
        };
        assert!(
            !manifest.contains("rustui-rui"),
            "{} depends on rustui-rui",
            directory.display()
        );
        checked += 1;
    }
    assert!(checked > 0, "no crate manifests found");
}
