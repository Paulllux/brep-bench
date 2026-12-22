use crate::helpers::{cut, cylinder, rotate};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

fn param_f64(name: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{name}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&needle) {
        let after_key = rest[pos + needle.len()..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + needle.len()..];
    }
    default
}

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 20.0);
    let thickness = param_f64("thickness", 5.0);
    let count = param_f64("count", 6.0).round() as usize;
    let circle = param_f64("circle", 12.0);
    let hole = param_f64("hole", 2.0);

    let mut disc = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -thickness), gp::DZ),
        radius,
        thickness,
    )?;
    let first = cylinder(
        Ax2::from_pnt_dir(Pnt::new(circle, 0.0, -thickness - 1.0), gp::DZ),
        hole,
        thickness + 2.0,
    )?;
    for i in 0..count {
        let angle = (i as f64 * 360.0 / count as f64).to_radians();
        let drill = rotate(&first, gp::OZ, angle)?;
        disc = cut(&disc, &drill)?;
    }
    Ok(disc)
}
