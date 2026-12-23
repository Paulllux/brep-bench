//! The brep-bench runner for truck-craft (https://crates.io/crates/truck-craft).
//!
//!     brep-bench-truck-craft CASE OUT.stl [OUT.step]      (CASE as `boolean/napkin-ring`)
//!     brep-bench-truck-craft --version
//!     brep-bench-truck-craft --split [PREFIX]
//!
//! Builds the case with its own file, `src/cases/<category>/<name_snake>.rs`, then writes the
//! solid as STEP if asked (the kernel's own writer, via `CompleteStepDisplay`/`StepModel`), or
//! measures and meshes it into OUT.stl if the writer declines or no STEP is requested, and prints
//! one line of JSON. A case that refuses, or a kernel operation that declines, is a refusal saying
//! why. The runner never reads the case's description.
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use crate::shared::Solid;
use truck_craft::meshing::prelude::*;
use truck_craft::modeling::*;
use truck_craft::step::save::{CompleteStepDisplay, StepHeaderDescriptor, StepModel};

mod shared;

mod params;

/// Every case file, found by `build.rs`.
mod cases {
    include!(concat!(env!("OUT_DIR"), "/cases.rs"));
}

fn json(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn refused(why: impl std::fmt::Display) -> String {
    format!(
        "{{\"status\":\"refused\",\"reason\":{}}}",
        json(&why.to_string())
    )
}

fn face_kind(s: &Surface) -> &'static str {
    match s {
        Surface::Plane(_) => "plane",
        Surface::SphericalSurface(_) => "sphere",
        Surface::ToroidalSurface(_) => "torus",
        Surface::RevolutionSurface(_) => "other",
        Surface::BsplineSurface(_) | Surface::NurbsSurface(_) | Surface::TsplineSurface(_) => {
            "bspline"
        }
    }
}

/// Flatten a truck-craft solid into binary STL and return `(volume, area)` from its triangles.
fn stl(solid: &Solid, path: &str) -> std::result::Result<(f64, f64), String> {
    let mesh = solid.triangulation(0.01).to_polygon();
    let positions = mesh.positions();
    let mut triangles: Vec<[Point3; 3]> = Vec::new();
    let mut volume = 0.0f64;
    let mut area = 0.0f64;
    for tri in mesh.faces().triangle_iter() {
        let pts = [
            positions[tri[0].pos],
            positions[tri[1].pos],
            positions[tri[2].pos],
        ];
        let cross = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        area += 0.5 * cross.magnitude();
        volume += pts[0]
            .to_vec()
            .dot((pts[1] - pts[0]).cross(pts[2] - pts[0]))
            / 6.0;
        triangles.push(pts);
    }
    let mut out = Vec::with_capacity(84 + 50 * triangles.len());
    out.extend_from_slice(&[0u8; 80]);
    out.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for t in &triangles {
        let n = (t[1] - t[0]).cross(t[2] - t[0]);
        let n = if n.magnitude() > 0.0 {
            n.normalize()
        } else {
            Vector3::zero()
        };
        for p in [
            n,
            t[0] - Point3::origin(),
            t[1] - Point3::origin(),
            t[2] - Point3::origin(),
        ] {
            for x in [p.x, p.y, p.z] {
                out.extend_from_slice(&(x as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&[0u8; 2]);
    }
    std::fs::write(path, out).map_err(|e| e.to_string())?;
    Ok((volume.abs(), area))
}

fn write_step(solid: &Solid) -> std::result::Result<String, String> {
    let compressed = solid.compress();
    let display = CompleteStepDisplay::new(
        StepModel::from(&compressed),
        StepHeaderDescriptor {
            organization_system: "truck-craft".to_owned(),
            ..Default::default()
        },
    );
    Ok(display.to_string())
}

fn measured(solid: &Solid, out: &str, out_step: Option<&str>, clock: &Clock) -> String {
    let step_error = out_step.and_then(|path| {
        catch_unwind(AssertUnwindSafe(|| write_step(solid)))
            .map_err(|_| "STEP writer panicked".to_string())
            .and_then(|r| r)
            .and_then(|text| std::fs::write(path, text).map_err(|e| e.to_string()))
            .err()
    });
    if out_step.is_some() && step_error.is_none() {
        clock.stop();
        return "{\"status\":\"ok\"}".into();
    }
    let measured = catch_unwind(AssertUnwindSafe(|| stl(solid, out)));
    clock.stop();
    let step_error = step_error
        .map(|e| format!(",\"step_error\":{}", json(&e)))
        .unwrap_or_default();
    let mut faces: BTreeMap<&'static str, usize> = BTreeMap::new();
    for face in solid.face_iter() {
        *faces.entry(face_kind(&face.surface())).or_insert(0) += 1;
    }
    let faces = faces
        .iter()
        .map(|(k, n)| format!("\"{k}\":{n}"))
        .collect::<Vec<_>>()
        .join(",");
    match measured {
        Ok(Ok((v, a))) => format!(
            "{{\"status\":\"ok\",\"volume\":{v:e},\"area\":{a:e},\"faces\":{{{faces}}},\"valid\":{},\"measured\":\"mesh\"{step_error}}}",
            !solid.is_empty()
        ),
        Ok(Err(e)) => refused(format!("not meshed: {e}")),
        Err(_) => refused("meshing panicked"),
    }
}

/// Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
/// harness continues it: once it has loaded and found its case, and once it has answered, so that
/// the harness times the kernel alone, between the two.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        unsafe extern "C" {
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

fn split(prefix: &str) {
    use std::time::Instant;
    let ms = |t: Instant| format!("{:.3}", t.elapsed().as_secs_f64() * 1e3);
    for &(case, build) in cases::CASES.iter().filter(|(id, _)| id.starts_with(prefix)) {
        let t = Instant::now();
        let built = catch_unwind(AssertUnwindSafe(build));
        let build_ms = ms(t);
        let write_ms = match &built {
            Ok(Ok(b)) => {
                let t = Instant::now();
                match write_step(b) {
                    Ok(_) => ms(t),
                    Err(_) => "-".into(),
                }
            }
            _ => "-".into(),
        };
        println!("{case}\t{build_ms}\t{write_ms}");
    }
}

struct Clock {
    since: std::time::Instant,
    stopped: std::cell::Cell<Option<f64>>,
}

impl Clock {
    fn start() -> Clock {
        Clock {
            since: std::time::Instant::now(),
            stopped: std::cell::Cell::new(None),
        }
    }

    fn stop(&self) -> f64 {
        let seconds = self
            .stopped
            .get()
            .unwrap_or_else(|| self.since.elapsed().as_secs_f64());
        self.stopped.set(Some(seconds));
        seconds
    }
}

fn timed(reply: &impl std::fmt::Display, clock: &Clock) -> String {
    let seconds = clock.stop();
    let reply = reply.to_string();
    match reply.strip_suffix('}') {
        Some(open) => format!("{open},\"seconds\":{seconds:e}}}"),
        None => reply,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--version") {
        println!(
            "truck-craft {} (brep-bench runner {})",
            env!("TRUCK_CRAFT_REV"),
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    if args.get(1).map(String::as_str) == Some("--split") {
        split(args.get(2).map_or("", String::as_str));
        return ExitCode::SUCCESS;
    }
    let (case, out, out_step) = match &args[..] {
        [_, case, out] => (case, out, None),
        [_, case, out, step] => (case, out, Some(step.as_str())),
        _ => {
            eprintln!("usage: brep-bench-truck-craft CASE OUT.stl [OUT.step]");
            return ExitCode::from(2);
        }
    };
    let Some(&(_, build)) = cases::CASES.iter().find(|(id, _)| id == case) else {
        eprintln!("no implementation of `{case}`");
        return ExitCode::from(2);
    };
    pause();
    let clock = Clock::start();
    let built = catch_unwind(AssertUnwindSafe(build));
    let reply = match built {
        Ok(Ok(solid)) => measured(&solid, out, out_step, &clock),
        Ok(Err(why)) => {
            clock.stop();
            refused(why)
        }
        Err(_) => {
            clock.stop();
            refused("truck-craft panicked while building this case")
        }
    };
    println!("{}", timed(&reply, &clock));
    pause();
    ExitCode::SUCCESS
}
