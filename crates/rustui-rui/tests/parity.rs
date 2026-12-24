//! Rust API parity is structural: this crate builds widgets only through the
//! public `rustui` facade, so an application can do anything `.rui` does.

#[test]
fn lowering_uses_only_the_public_facade() {
    let manifest = include_str!("../Cargo.toml");
    let dependencies: Vec<&str> = manifest
        .lines()
        .skip_while(|line| line.trim() != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .filter_map(|(name, _)| name.trim().split('.').next())
        .collect();
    assert_eq!(dependencies, ["rustui"]);
}
