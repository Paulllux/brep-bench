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
    let count = param_f64("count", 1.0).round() as usize;
    let gone = param_f64("deleted", 1.0).round() as usize;
    let radius = param_f64("radius", 3.0);
    let pitch = param_f64("pitch", 8.0);

    let at = |k: usize| length / 2.0 + (k as f64 - (count as f64 - 1.0) / 2.0) * pitch;

    let mut block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(length, width, height))?;
    for k in 0..count {
        block = drilled(&block, at(k), width / 2.0, radius, -1.0, height + 1.0)?;
    }
    let mut walls = Vec::new();
    for k in 0..gone {
        walls.push(nearest_face(
            &block,
            Pnt::new(at(k) + radius, width / 2.0, height / 2.0),
        )?);
    }
    delete_faces(&block, &walls)
}
