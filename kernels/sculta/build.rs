//! Sets `SCULTA_VERSION` to sculta-core's version and the commit of Sculta in `Cargo.lock`, which
//! the runner's `--version` names.
use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    let package = lock.split("[[package]]").find(|p| p.contains("name = \"sculta-core\"\n"));
    let field = |key: &str| {
        package.and_then(|p| p.lines().find_map(|l| l.strip_prefix(key)))
            .map(|s| s.trim_end_matches('"').to_owned())
    };
    let version = field("version = \"").unwrap_or_else(|| "unknown".into());
    let commit = field("source = \"")
        .and_then(|s| s.rsplit_once('#').map(|(_, c)| c[..c.len().min(12)].to_owned()))
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=SCULTA_VERSION={version} ({commit})");
}
