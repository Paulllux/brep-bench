use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let root = Path::new(&manifest);
    let cases = root.join("src/cases");
    println!("cargo:rerun-if-changed={}", cases.display());

    let mut categories: Vec<_> = fs::read_dir(&cases)
        .expect("src/cases reads")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.is_dir())
        .collect();
    categories.sort();

    let (mut modules, mut table) = (String::new(), String::new());
    for dir in &categories {
        println!("cargo:rerun-if-changed={}", dir.display());
        let category = dir.file_name().unwrap().to_str().expect("UTF-8 category");
        let mut files: Vec<_> = fs::read_dir(dir)
            .expect("category reads")
            .map(|e| e.expect("dir entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
            .collect();
        files.sort();
        writeln!(modules, "pub mod {category} {{").unwrap();
        for file in &files {
            let name = file.file_stem().unwrap().to_str().expect("UTF-8 name");
            writeln!(
                modules,
                "    #[path = {:?}]\n    pub mod r#{name};",
                file.display().to_string()
            )
            .unwrap();
            writeln!(
                table,
                "    ({:?}, || {category}::r#{name}::build().map(IntoShape::into_shape).map_err(Refusal::from)),",
                format!("{category}/{}", name.replace('_', "-"))
            )
            .unwrap();
        }
        writeln!(modules, "}}").unwrap();
    }
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("cases.rs");
    let text = format!(
        "{modules}\npub const CASES: &[(&str, Build)] = &[\n{table}];\n"
    );
    fs::write(out, text).expect("cases.rs writes");
}
