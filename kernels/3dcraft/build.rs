//! Sets `CRAFT3D_VERSION` to the version and the tag and commit of 3DCraft's engine in
//! `Cargo.lock`, which the runner's `--version` names.
use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"craft3d-engine\"\n"));
    let version = package
        .and_then(|p| p.lines().find_map(|l| l.strip_prefix("version = \"")))
        .map_or("unknown", |v| v.trim_end_matches('"'));
    // source = "git+URL?tag=v0.4.0#COMMIT"
    let source = package.and_then(|p| p.lines().find_map(|l| l.strip_prefix("source = \"")));
    let tag = source
        .and_then(|s| s.split_once("?tag="))
        .and_then(|(_, rest)| rest.split('#').next())
        .unwrap_or("untagged");
    let commit = source
        .and_then(|s| s.trim_end_matches('"').rsplit_once('#'))
        .map_or("unknown", |(_, c)| &c[..c.len().min(12)]);
    println!("cargo:rustc-env=CRAFT3D_VERSION={version} ({tag}, {commit})");
}
