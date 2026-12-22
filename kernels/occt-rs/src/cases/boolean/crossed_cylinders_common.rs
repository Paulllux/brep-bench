use crate::helpers::{common, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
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
    let radius = param_f64("radius", 5.0);
    let angle = param_f64("angle", 90.0).to_radians();
    let length = param_f64("length", 30.0);

    let (sin_a, cos_a) = angle.sin_cos();
    let along_x = cylinder(
        Ax2::from_pnt_dir(Pnt::new(-length / 2.0, 0.0, 0.0), gp::DX),
        radius,
        length,
    )?;
    let end = Pnt::new(-length / 2.0 * cos_a, -length / 2.0 * sin_a, 0.0);
    let aslant = cylinder(
        Ax2::from_pnt_dir(end, Dir::new(cos_a, sin_a, 0.0)?),
        radius,
        length,
    )?;
    common(&along_x, &aslant)
}
