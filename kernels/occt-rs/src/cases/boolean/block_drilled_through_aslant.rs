use crate::helpers::{box_from_origin, cut, cylinder};
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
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
    let length = param_f64("length", 10.0);
    let width = param_f64("width", 10.0);
    let height = param_f64("height", 10.0);
    let tilt = param_f64("tilt", 0.0).to_radians();
    let turn = param_f64("turn", 0.0).to_radians();
    let radius = param_f64("radius", 3.0);
    let x = param_f64("x", 5.0);
    let y = param_f64("y", 5.0);

    let block = box_from_origin(length, width, height)?;
    let ax = tilt.sin() * turn.cos();
    let ay = tilt.sin() * turn.sin();
    let az = tilt.cos();
    let reach = (height / 2.0 + radius * tilt.sin()) / tilt.cos() + 1.0;
    let start = Pnt::new(x - reach * ax, y - reach * ay, height / 2.0 - reach * az);
    let drill = cylinder(
        Ax2::from_pnt_dir(start, Dir::new(ax, ay, az)?),
        radius,
        2.0 * reach,
    )?;
    cut(&block, &drill)
}
