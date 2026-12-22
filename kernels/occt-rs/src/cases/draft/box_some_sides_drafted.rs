use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

fn param(name: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let key = format!("\"{name}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&key) {
        let after = rest[pos + key.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + key.len()..];
    }
    default
}

fn section_wire(length: f64, width: f64, count: i32, s: f64, z: f64) -> Result<Wire, Refusal> {
    let x0 = if count >= 4 { s } else { 0.0 };
    let x1 = if count >= 2 { length - s } else { length };
    let y0 = if count >= 1 { s } else { 0.0 };
    let y1 = if count >= 3 { width - s } else { width };
    polygon_wire(&[
        Pnt::new(x0, y0, z),
        Pnt::new(x1, y0, z),
        Pnt::new(x1, y1, z),
        Pnt::new(x0, y1, z),
    ])
}

pub fn build() -> Result<Shape, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 12.0);
    let height = param("height", 10.0);
    let count = param("count", 4.0).round() as i32;
    let neutral = param("neutral", 0.0);
    let slope = param("slope", 85.0);

    let t = if (slope - 90.0).abs() < 1e-15 {
        0.0
    } else {
        let rad = slope.to_radians();
        rad.cos() / rad.sin()
    };
    let s0 = -neutral * t;
    let s1 = (height - neutral) * t;

    let w_bot = section_wire(length, width, count, s0, 0.0)?;
    let w_top = section_wire(length, width, count, s1, height)?;

    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the partially drafted box".into());
    }
    Ok(loft.shape().clone())
}
