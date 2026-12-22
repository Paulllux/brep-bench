use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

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
    let length = param_f64("length", 10.0);
    let width = param_f64("width", 10.0);
    let height = param_f64("height", 10.0);
    let count = (param_f64("count", 1.0).round() as usize).min(4);
    let round = param_f64("round", 2.0);

    let all_stands = [(length, width), (0.0, width), (0.0, 0.0), (length, 0.0)];
    let stands = &all_stands[..count];

    let on = |p: Pnt, stand: (f64, f64)| -> bool {
        (p.x() - stand.0).abs() < TOLERANCE * length && (p.y() - stand.1).abs() < TOLERANCE * width
    };

    let block = box_from_origin(length, width, height)?;
    let mut fillet = MakeFillet::new(block.clone());
    for edge in all_edges(&block) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        if v1.is_null() || v2.is_null() {
            continue;
        }
        let p1 = bt::pnt(&v1);
        let p2 = bt::pnt(&v2);
        if stands.iter().any(|&s| on(p1, s) && on(p2, s)) {
            fillet.add_radius(round, &edge);
        }
    }
    if fillet.nb_contours() != count {
        return Err(Refusal(format!(
            "{} upright edges, of {count}",
            fillet.nb_contours()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the edges".into());
    }
    Ok(fillet.shape()?.clone())
}
