//! The brep-bench runner for Sculta (https://github.com/wrong-nebula/sculta).
//!
//!     brep-bench-sculta CASE OUT.stl [OUT.step]
//!     brep-bench-sculta --version
//!
//! A Sculta part is a Sculta-Pipe script, so each case is one: `cases/boolean/boxes_cut.sculta`
//! builds `boolean/boxes-cut` the way Sculta's users write a part, its last part the answer, as
//! `sculta eval --out` exports it. The runner evaluates it in a strict scene (`sculta eval
//! --strict`, the CLI's default), which rolls back any result that is not a closed, manifold,
//! consistently wound solid, and any Boolean that only succeeded by shifting its tool.
//!
//! Given `OUT.step`, the runner writes the part there with Sculta's own STEP writer
//! (`Scene::export`, as `sculta eval --out part.step` writes it: an AP214 B-rep whose faces Sculta
//! lifts from its polyhedral mesh onto their analytic surfaces) and answers `{"status": "ok"}`:
//! nothing is measured or meshed. Where the writer declines, or with no `OUT.step`, the runner
//! writes the part's triangles to `OUT.stl` and answers `"measured": "mesh"`: Sculta is a
//! polyhedral kernel, and its own measures are its mesh's.
//!
//! What fails is sorted as Sculta sorts it: a strict scene's rollback (an invariant the result
//! broke, or `SCULTA_BOOLEAN_APPROXIMATE`) is the kernel declining, a refusal in its own words.
//! Any other error is the script's (a parse error, a bad argument): a fault of the implementation,
//! printed with a non-zero exit, which the harness records as a crash. A script with no code
//! whose comments hold a paragraph beginning `Refused:` refuses, saying why.
use sculta_core::{AnalyticSurface, PolyMesh, Scene};
use sculta_lang::{eval_script_typed, Dialect, LangError};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What became of a case: built, refused (why), or a fault (what).
enum Failure {
    Refused(String),
    Fault(String),
}

/// The script of `case`: `cases/<category>/<name_snake>.sculta`.
fn script_of(case: &str) -> Option<PathBuf> {
    let (category, name) = case.split_once('/')?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cases")
        .join(category)
        .join(format!("{}.sculta", name.replace('-', "_")));
    path.is_file().then_some(path)
}

/// The script with a parameterized case's numbers written into it (SPEC.md, "A parameterized
/// case"): each top-level line `name = …` of a number in `BREP_BENCH_PARAMS` (a JSON object)
/// becomes `name = <its number>`, as a user would edit the part's scalars. A script states its
/// public numbers so, one to a line, before it uses them.
fn with_params(source: String) -> Result<String, String> {
    let Ok(params) = std::env::var("BREP_BENCH_PARAMS") else {
        return Ok(source);
    };
    // a script that only refuses has no numbers to set: it refuses at any of them
    if refusal(&source).is_some() {
        return Ok(source);
    }
    let params: serde_json::Map<String, Value> =
        serde_json::from_str(&params).map_err(|e| format!("BREP_BENCH_PARAMS: {e}"))?;
    let mut unset: Vec<&String> = params.keys().collect();
    let lines = source.lines().map(|line| {
        let name = line.split_once('=').map(|(n, _)| n.trim_end()).filter(|n| {
            !line.starts_with(char::is_whitespace) && !n.is_empty()
                && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        match name.and_then(|n| params.get(n).map(|v| (n, v))) {
            Some((n, v)) => {
                unset.retain(|k| k.as_str() != n);
                format!("{n} = {v}")
            }
            None => line.to_owned(),
        }
    });
    let out: Vec<String> = lines.collect();
    match unset.first() {
        Some(name) => Err(format!("the script states no number `{name}` to set")),
        None => Ok(out.join("\n")),
    }
}

/// Why a script that only refuses refuses: the paragraph of its comments that begins `Refused:`,
/// where the script has no code. None for a script with code.
fn refusal(source: &str) -> Option<String> {
    let mut code = false;
    let mut why: Option<String> = None;
    let mut in_paragraph = false;
    for line in source.lines() {
        let line = line.trim();
        let Some(comment) = line.strip_prefix('#') else {
            code |= !line.is_empty();
            in_paragraph = false;
            continue;
        };
        let comment = comment.trim();
        if let Some(rest) = comment.strip_prefix("Refused:") {
            why = Some(rest.trim().to_owned());
            in_paragraph = true;
        } else if in_paragraph && !comment.is_empty() {
            let why = why.get_or_insert_with(String::new);
            why.push(' ');
            why.push_str(comment);
        } else {
            in_paragraph = false;
        }
    }
    if code {
        None
    } else {
        Some(why.unwrap_or_else(|| "the script builds nothing".into()))
    }
}

/// A failed evaluation, sorted: a strict scene's rollback is Sculta declining; anything else is
/// the script's.
fn sort(err: LangError) -> Failure {
    let text = err.to_string();
    if err.is_invariant_violation() || text.contains("SCULTA_BOOLEAN_APPROXIMATE") {
        Failure::Refused(text)
    } else {
        Failure::Fault(text)
    }
}

fn kind(surface: &AnalyticSurface) -> &'static str {
    match surface {
        AnalyticSurface::Plane { .. } => "plane",
        AnalyticSurface::Cylinder { .. } => "cylinder",
        AnalyticSurface::Cone { .. } => "cone",
        AnalyticSurface::Sphere { .. } => "sphere",
        AnalyticSurface::Torus { .. } => "torus",
    }
}

/// The part's faces by surface: each analytic surface its faces lie on once, and each face on
/// none (a planar facet) as `other`.
fn faces(mesh: &PolyMesh) -> BTreeMap<&'static str, usize> {
    let mut surfaces = std::collections::BTreeSet::new();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for face in &mesh.faces {
        match face.surface {
            Some(s) => {
                surfaces.insert(s.id);
            }
            None => *counts.entry("other").or_default() += 1,
        }
    }
    for id in surfaces {
        if let Some(surface) = mesh.surfaces.get(id as usize) {
            *counts.entry(kind(surface)).or_default() += 1;
        }
    }
    counts
}

/// Evaluate the case's script and report the part it built; with `out_step`, the part written
/// there as STEP, which is then the whole answer.
fn build(source: &str, out: &Path, out_step: Option<&Path>) -> Result<Value, Failure> {
    if let Some(why) = refusal(source) {
        return Err(Failure::Refused(why));
    }
    let mut scene = Scene::new();
    scene.strict_manifold = true;
    eval_script_typed(&mut scene, Dialect::Pipe, source).map_err(sort)?;
    let name = scene
        .last_part_name()
        .map(str::to_owned)
        .ok_or_else(|| Failure::Fault("the script built no part".into()))?;
    let mut declined = None;
    if let Some(path) = out_step {
        match scene.export(path, Some(&name)) {
            Ok(_) => return Ok(json!({"status": "ok"})),
            Err(e) => declined = Some(e.to_string()),
        }
    }
    let mesh = scene
        .get_part(&name)
        .map_err(|e| Failure::Fault(e.to_string()))?
        .clone();
    sculta_core::export::write_stl_binary(&mesh, out)
        .map_err(|e| Failure::Fault(format!("no STL written: {e}")))?;
    let inv = sculta_core::MeshInvariants::compute(&mesh);
    let mut reply = json!({
        "status": "ok",
        "measured": "mesh",
        "faces": faces(&mesh),
        "valid": inv.is_valid_solid(),
    });
    if let Some(why) = declined {
        reply["step_error"] = json!(why);
    }
    Ok(reply)
}

/// Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
/// harness continues it: once it has loaded and found its case, and once it has answered, so that
/// the harness times the kernel alone, between the two.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        extern "C" {
            fn raise(signal: std::ffi::c_int) -> std::ffi::c_int;
        }
        #[cfg(target_os = "linux")]
        const SIGSTOP: std::ffi::c_int = 19;
        #[cfg(target_os = "macos")]
        const SIGSTOP: std::ffi::c_int = 17;
        // SAFETY: raise only sends a signal to this process
        unsafe { raise(SIGSTOP) };
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn pause() {}

/// The reply with the kernel's own time added to it, `seconds` (SPEC.md, "A runner").
fn timed(reply: &Value, seconds: f64) -> String {
    let reply = reply.to_string();
    match reply.strip_suffix('}') {
        Some(open) => format!("{open},\"seconds\":{seconds:e}}}"),
        None => reply,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("sculta {} (runner {})", env!("SCULTA_VERSION"), env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let (case, out, out_step) = match &args[..] {
        [case, out] => (case, out, None),
        [case, out, step] => (case, out, Some(Path::new(step))),
        _ => {
            eprintln!("usage: brep-bench-sculta CASE OUT.stl [OUT.step] | --version");
            return ExitCode::from(2);
        }
    };
    let Some(script) = script_of(case) else {
        eprintln!("no implementation of `{case}`");
        return ExitCode::from(2);
    };
    let source = match std::fs::read_to_string(&script).map_err(|e| e.to_string()).and_then(with_params) {
        Ok(source) => source,
        Err(e) => {
            eprintln!("{}: {e}", script.display());
            return ExitCode::FAILURE;
        }
    };
    pause();
    let since = std::time::Instant::now();
    let result = build(&source, Path::new(out), out_step);
    let seconds = since.elapsed().as_secs_f64();
    match result {
        Ok(reply) => println!("{}", timed(&reply, seconds)),
        Err(Failure::Refused(why)) => {
            println!("{}", timed(&json!({"status": "refused", "reason": why}), seconds))
        }
        Err(Failure::Fault(what)) => {
            eprintln!("{what}");
            return ExitCode::FAILURE;
        }
    }
    pause();
    ExitCode::SUCCESS
}
