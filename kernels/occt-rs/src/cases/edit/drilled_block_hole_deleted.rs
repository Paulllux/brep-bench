include!("_common/direct_edit.rs");

fn param_f64(key: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{key}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&needle) {
        let after = rest[pos + needle.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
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
    let length = param_f64("length", 20.0);
    let width = param_f64("width", 10.0);
    let height = param_f64("height", 10.0);
    let tilt = param_f64("tilt", 0.0).to_radians();
    let turn = param_f64("turn", 0.0).to_radians();
    let radius = param_f64("radius", 3.0);
    let x = param_f64("x", 10.0);
    let y = param_f64("y", 5.0);

    let along = (tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
    let reach = (height / 2.0 + radius * tilt.sin()) / tilt.cos() + 1.0;
    let start = Pnt::new(
        x - reach * along.0,
        y - reach * along.1,
        height / 2.0 - reach * along.2,
    );
    let drill = cylinder(
        Ax2::from_pnt_dir(start, Dir::new(along.0, along.1, along.2)?),
        radius,
        2.0 * reach,
    )?;
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(length, width, height))?;
    let drilled_block = cut(&block, &drill)?;
    let wall = nearest_face(
        &drilled_block,
        Pnt::new(x - radius * turn.sin(), y + radius * turn.cos(), height / 2.0),
    )?;
    delete_faces(&drilled_block, &[wall])
}
