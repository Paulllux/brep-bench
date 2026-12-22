use crate::helpers::{common, sphere};
use crate::Refusal;
use occt_gp::Pnt;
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
    let radius = param_f64("radius", 5.511);
    let other = param_f64("other", 3.317);
    let center = Pnt::new(
        param_f64("x", 4.231),
        param_f64("y", 3.467),
        param_f64("z", 2.653),
    );
    let first = sphere(Pnt::new(0.0, 0.0, 0.0), radius)?;
    let second = sphere(center, other)?;
    common(&first, &second)
}
