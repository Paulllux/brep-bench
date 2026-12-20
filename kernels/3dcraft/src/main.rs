//! The brep-bench runner for 3DCraft (https://github.com/johancoppens/3dcraft).
//!
//!     brep-bench-3dcraft CASE OUT.stl [OUT.step]
//!     brep-bench-3dcraft --version
//!
//! In 3DCraft every action is a command: its window, its command-line program, its JSON control
//! channel and its MCP server all run the same commands, by id, with JSON parameters, and a list
//! of them is how a part is written down. So each case is one: `cases/<category>/<name>.json`
//! beside this file, a JSON array of steps `["command.id", {params}]`, the form
//! `craft3d-cli run --script` takes, alone or as the `steps` of an object (below). Its solid is
//! the body of the feature named `Result`.
//!
//! A case file is one of:
//! - an array of steps;
//! - `{"comment": "…", "steps": [...]}`, the same with a comment beside the code (what a
//!   workaround builds instead, and why it is the same solid);
//! - `{"refuse": "…", "comment": "…"}`: a case 3DCraft has no command for; the runner refuses with
//!   `refuse`, one line, and `comment` says more;
//! - for a parameterized case, `{"params": {name: unit}, "tolerance": {"factor": f, "least":
//!   expression}, "steps": [...]}`: its `variable.set` steps of those names take the numbers
//!   BREP_BENCH_PARAMS gives, in those units, and the document's tolerance is `f` times the
//!   value of `least`, an expression in 3DCraft's own language of those variables (the least
//!   length the numbers give the solid), as a user sets the tolerance of a part a thousandth of a
//!   millimetre across. A number whose name 3DCraft keeps for itself (`round`, a function of its
//!   expressions) is given as `name: {"unit": unit, "variable": another name}`, and the
//!   `variable.set` step of that other name takes it. A unit is one of `UNITS`, and a variable
//!   is a name and not another number's: anything else is an error in the case file, which the
//!   runner prints before it exits with code 2 (a crash, not a refusal).
//!
//! The runner opens a session of 3DCraft's engine and finds the case before its first pause; then
//! it runs the steps one by one, in the session, as `craft3d-cli` does, and writes the body of
//! `Result` with 3DCraft's own STEP writer (`file.export`). Given OUT.step, that file is the whole
//! answer: nothing is measured or meshed. Where the writer declines, the runner says why in
//! `step_error` and answers with 3DCraft's own measures of the solid (`document.measure`,
//! `document.check`, `select.query`) and its triangles (`file.export`, STL).
//!
//! A feature that fails, or a command the engine declines, is the kernel's refusal, in its own
//! words. An error the engine says is a bug (a panic it caught: `craft3d_engine::BUG`,
//! `craft3d_engine::PANICKED`) is a crash, and so is a script the engine does not know a command
//! of: the runner prints it and exits non-zero, with no reply. A panic that escapes ends the
//! runner with exit code 101, a crash too.
use craft3d_engine::{BUG, PANICKED, Session, Workspace};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

/// The most items `select.query` lists at once (its `limit`'s ceiling; more is refused).
const MAX_SELECTION: usize = 10_000;

/// What became of a case that was not built: refused (why), or a fault (what).
enum Failure {
    Refused(String),
    Fault(String),
}

/// A case's implementation, read.
struct Case {
    steps: Vec<(String, Value)>,
    /// Why 3DCraft cannot build the case, for a case it has no command for.
    refuse: Option<String>,
    /// A parameterized case's tolerance: the factor, and the expression of the least length.
    tolerance: Option<(f64, String)>,
}

/// The file implementing `case`: `cases/<category>/<name>.json`.
fn case_file(case: &str) -> Option<PathBuf> {
    let (category, name) = case.split_once('/')?;
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !plain(category) || !plain(name) {
        return None;
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cases")
        .join(category)
        .join(format!("{name}.json"));
    path.is_file().then_some(path)
}

/// The steps of a script: `[["command.id", {params}], ...]`.
fn steps_of(value: &Value) -> Result<Vec<(String, Value)>, String> {
    let Value::Array(items) = value else {
        return Err("the steps must be a JSON array".into());
    };
    let mut steps = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let step = match item.as_array().map(Vec::as_slice) {
            Some([Value::String(id)]) => (id.clone(), Value::Object(Map::new())),
            Some([Value::String(id), params @ Value::Object(_)]) => (id.clone(), params.clone()),
            _ => return Err(format!("step {i} must be [\"command.id\", {{params}}]")),
        };
        steps.push(step);
    }
    Ok(steps)
}

/// The units a parameterized case's number may be given in: none (a count), a length or an angle.
const UNITS: [&str; 9] = ["", "um", "mm", "cm", "m", "in", "ft", "deg", "rad"];

/// Whether `s` can name a variable of 3DCraft's expressions: a letter or `_`, then letters,
/// digits and `_`.
fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A number as 3DCraft's expressions read it: plain decimals, no exponent.
fn number_text(x: f64) -> String {
    format!("{x}")
}

/// Reads a case file (see the module's comment).
fn read_case(path: &Path) -> Result<Case, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| format!("{}: not valid JSON: {e}", path.display()))?;
    let map = match &value {
        Value::Array(_) => return Ok(Case { steps: steps_of(&value)?, refuse: None, tolerance: None }),
        Value::Object(map) => map,
        _ => return Err("a case is a JSON array of steps or an object".into()),
    };
    if let Some(key) = map
        .keys()
        .find(|k| !["comment", "refuse", "steps", "params", "tolerance"].contains(&k.as_str()))
    {
        return Err(format!("{}: unknown key `{key}`", path.display()));
    }
    if let Some(why) = map.get("refuse") {
        let why = why.as_str().ok_or("`refuse` must be a string")?;
        return Ok(Case { steps: Vec::new(), refuse: Some(why.to_string()), tolerance: None });
    }
    let mut steps = steps_of(map.get("steps").ok_or("a case object needs `steps` or `refuse`")?)?;
    if let Some(units) = map.get("params") {
        let units = units.as_object().ok_or("`params` must be an object")?;
        // every number's unit and variable, checked before any is used
        let mut specs: BTreeMap<String, (String, String)> = BTreeMap::new();
        for (name, spec) in units {
            // a unit, or {"unit": …, "variable": …} for a number whose name 3DCraft keeps for
            // itself (`round` is a function in its expressions, so no variable is called so)
            let (unit, variable) = match spec {
                Value::String(unit) => (unit.as_str(), name.as_str()),
                Value::Object(spec) => (
                    spec.get("unit").and_then(Value::as_str).ok_or_else(|| format!("`params`: `{name}` needs `unit`"))?,
                    spec.get("variable").and_then(Value::as_str).ok_or_else(|| format!("`params`: `{name}` needs `variable`"))?,
                ),
                _ => return Err(format!("`params`: `{name}` must be a unit or {{\"unit\", \"variable\"}}")),
            };
            if !UNITS.contains(&unit) {
                return Err(format!("`params`: `{name}` has the unit `{unit}`, which is none of {UNITS:?}"));
            }
            if !is_name(variable) {
                return Err(format!("`params`: `{name}` is read into `{variable}`, which is no variable's name"));
            }
            if variable != name.as_str() && units.contains_key(variable) {
                return Err(format!("`params`: `{name}` is read into `{variable}`, the name of another of the case's numbers"));
            }
            if specs.values().any(|(_, other)| other == variable) {
                return Err(format!("`params`: `{name}` is read into `{variable}`, as another of the case's numbers is"));
            }
            specs.insert(name.clone(), (unit.to_string(), variable.to_string()));
        }
        let given = match std::env::var("BREP_BENCH_PARAMS") {
            Ok(text) if !text.trim().is_empty() => match serde_json::from_str(&text) {
                Ok(Value::Object(given)) => given,
                _ => return Err("BREP_BENCH_PARAMS is not a JSON object".into()),
            },
            _ => Map::new(),
        };
        for (name, value) in &given {
            let (unit, variable) = specs
                .get(name)
                .ok_or_else(|| format!("BREP_BENCH_PARAMS gives `{name}`, which the case has no number of"))?;
            let number = value.as_f64().ok_or_else(|| format!("BREP_BENCH_PARAMS: `{name}` is not a number"))?;
            let expr = format!("{} {unit}", number_text(number)).trim().to_string();
            let mut found = false;
            for (id, params) in &mut steps {
                if id == "variable.set" && params.get("name").and_then(Value::as_str) == Some(variable.as_str()) {
                    if let Value::Object(params) = params {
                        params.insert("expr".into(), json!(expr));
                    }
                    found = true;
                }
            }
            if !found {
                return Err(format!("the case sets no variable `{variable}`"));
            }
        }
    }
    let tolerance = match map.get("tolerance") {
        None => None,
        Some(rule) => Some((
            rule.get("factor").and_then(Value::as_f64).ok_or("`tolerance` needs `factor`")?,
            rule.get("least").and_then(Value::as_str).ok_or("`tolerance` needs `least`")?.to_string(),
        )),
    };
    Ok(Case { steps, refuse: None, tolerance })
}

/// Sorts an error of the engine: a bug it caught, or a script it cannot read, is a fault; any
/// other is its refusal.
fn sort(why: &str) -> Failure {
    if why.contains(BUG) || why.contains(PANICKED) || why.starts_with("unknown command") {
        Failure::Fault(why.to_string())
    } else {
        Failure::Refused(why.to_string())
    }
}

/// Runs one command: its result, or why it failed (a feature it made or changed that fails is
/// the kernel's refusal too).
fn run(session: &mut Session, id: &str, params: &Value) -> Result<Value, Failure> {
    let result = session.execute(id, params).map_err(|e| sort(e.message()))?;
    if result.get("status").and_then(Value::as_str) == Some("failed") {
        let why = result.get("error").and_then(Value::as_str).unwrap_or("a feature failed");
        return Err(sort(why));
    }
    // a variable whose expression was stored but cannot be worked out
    if id == "variable.set"
        && let Some(error) = result.get("error").and_then(Value::as_str)
    {
        return Err(sort(&format!("variable.set: {error}")));
    }
    Ok(result)
}

/// The value of the variable a `variable.set` result describes.
fn value_of(result: &Value) -> Option<f64> {
    result
        .get("value")
        .or_else(|| result.get("variable").and_then(|v| v.get("value")))
        .and_then(Value::as_f64)
}

/// Builds the case in `session` and writes its solid; the reply.
fn build(session: &mut Session, case: &Case, out_stl: &Path, out_step: Option<&Path>) -> Result<Value, Failure> {
    let mut tolerance = case.tolerance.clone();
    for (id, params) in &case.steps {
        // a parameterized case's tolerance, once its numbers are set and before its geometry
        if id != "file.new" && id != "variable.set"
            && let Some((factor, least)) = tolerance.take()
        {
            let result = run(session, "variable.set", &json!({"name": "brep_bench_least", "expr": least}))?;
            let least = value_of(&result)
                .ok_or_else(|| Failure::Fault(format!("variable.set gave no value: {result}")))?;
            let linear = (factor * least).clamp(1e-12, 1e3);
            run(session, "document.setTolerance", &json!({"linear": linear}))?;
        }
        run(session, id, params)?;
    }
    let mut declined = None;
    if let Some(step) = out_step {
        match session.execute("file.export", &json!({"path": step, "bodies": ["Result"]})) {
            Ok(_) => return Ok(json!({"status": "ok"})),
            Err(e) => match sort(e.message()) {
                Failure::Refused(why) => declined = Some(why),
                fault => return Err(fault),
            },
        }
    }
    let measure = run(session, "document.measure", &json!({"feature": "Result"}))?;
    let check = run(session, "document.check", &json!({"feature": "Result"}))?;
    // `select.query` lists at most MAX_SELECTION items (10000) and says how many fit (`count`)
    let query = run(
        session,
        "select.query",
        &json!({"kind": "face", "where": {"in": "Result"}, "context": true, "limit": MAX_SELECTION}),
    )?;
    run(
        session,
        "file.export",
        &json!({"path": out_stl, "format": "stl", "quality": "fine", "bodies": ["Result"]}),
    )?;
    let mut faces: BTreeMap<&str, usize> = BTreeMap::new();
    let mut listed = 0;
    for item in query.get("items").and_then(Value::as_array).into_iter().flatten() {
        let kind = item.pointer("/surface/type").and_then(Value::as_str).unwrap_or("other");
        let kind = match kind {
            "plane" | "cylinder" | "cone" | "sphere" | "torus" => kind,
            // 3DCraft's Bézier and NURBS surfaces, which its STEP writer writes as B-splines
            "freeform" => "bspline",
            _ => "other",
        };
        *faces.entry(kind).or_default() += 1;
        listed += 1;
    }
    // faces past the first MAX_SELECTION, not listed: their surfaces unknown here
    let unlisted = query
        .get("count")
        .and_then(Value::as_u64)
        .and_then(|count| usize::try_from(count).ok())
        .map_or(0, |count| count.saturating_sub(listed));
    if unlisted > 0 {
        *faces.entry("other").or_default() += unlisted;
    }
    let mut reply = json!({
        "status": "ok",
        "volume": measure.get("volume"),
        "area": measure.get("area"),
        "faces": faces,
        "valid": check.get("ok").and_then(Value::as_bool).unwrap_or(false),
    });
    if let (Some(why), Value::Object(map)) = (declined, &mut reply) {
        map.insert("step_error".into(), json!(why));
    }
    Ok(reply)
}

/// Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
/// harness continues it: once it has loaded and found its case, and once it has answered, so that
/// the harness times the kernel alone, between the two.
#[cfg(unix)]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let _ = rustix::process::kill_process(rustix::process::getpid(), rustix::process::Signal::STOP);
    }
}

#[cfg(not(unix))]
fn pause() {}

/// `reply` with the kernel's own time added (SPEC.md, "A runner").
fn timed(mut reply: Value, seconds: f64) -> Value {
    if let Value::Object(map) = &mut reply {
        map.insert("seconds".into(), json!(seconds));
    }
    reply
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("3DCraft {} (brep-bench runner {})", env!("CRAFT3D_VERSION"), env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let (case_id, out, out_step) = match args.as_slice() {
        [case, out] => (case, out, None),
        [case, out, step] => (case, out, Some(step)),
        _ => {
            eprintln!("usage: brep-bench-3dcraft CASE OUT.stl [OUT.step] | --version");
            return ExitCode::from(2);
        }
    };
    let Some(path) = case_file(case_id) else {
        eprintln!("no implementation of `{case_id}`");
        return ExitCode::from(2);
    };
    let case = match read_case(&path) {
        Ok(case) => case,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    let absolute = |p: &String| std::path::absolute(p).unwrap_or_else(|_| PathBuf::from(p));
    let (out, out_step) = (absolute(out), out_step.map(absolute));
    let mut session = Session::new(Workspace::unrestricted());
    pause();
    // the runner's own clock (SPEC.md, "A runner"): from the first pause's end until the kernel
    // has answered, its solid built and written or its refusal in hand
    let clock = Instant::now();
    let outcome = match &case.refuse {
        Some(why) => Err(Failure::Refused(why.clone())),
        None => build(&mut session, &case, &out, out_step.as_deref()),
    };
    let seconds = clock.elapsed().as_secs_f64();
    match outcome {
        Ok(reply) => println!("{}", timed(reply, seconds)),
        Err(Failure::Refused(why)) => {
            println!("{}", timed(json!({"status": "refused", "reason": why}), seconds));
        }
        Err(Failure::Fault(what)) => {
            eprintln!("{what}");
            return ExitCode::from(101);
        }
    }
    pause();
    ExitCode::SUCCESS
}
