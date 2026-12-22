use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::Curve;
use occt_topo::brep::tool as bt;
use occt_topo::Shape;

const TOLERANCE: f64 = 1e-7;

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
                .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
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
    let height = param_f64("height", 10.0);
    let round = param_f64("round", 1.0);

    let cyl = cylinder_z(radius, height)?;
    let mut fillet = MakeFillet::new(cyl.clone());
    for edge in all_edges(&cyl) {
        let (Some(c), _, _) = bt::curve_transformed(&edge)? else {
            continue;
        };
        let mut cur = c.as_ref();
        while let Curve::Trimmed(t) = cur {
            cur = t.basis_curve().as_ref();
        }
        if let Curve::Circle(circ) = cur {
            if (circ.location().z() - height).abs() < TOLERANCE * height {
                fillet.add_radius(round, &edge);
            }
        }
    }
    if fillet.nb_contours() != 1 {
        return Err(Refusal(format!(
            "{} circles at z = {height}",
            fillet.nb_contours()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the rim".into());
    }
    Ok(fillet.shape()?.clone())
}
