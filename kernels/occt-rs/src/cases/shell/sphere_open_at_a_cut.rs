use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::brep::tool as bt;
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;

fn param_f64(key: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{key}\"");
    let mut search = raw.as_str();
    while let Some(idx) = search.find(&needle) {
        let after = search[idx + needle.len()..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            let val = rest.trim_start();
            let end = val
                .find(|c: char| !matches!(c, '0'..='9' | '+' | '-' | '.' | 'e' | 'E'))
                .unwrap_or(val.len());
            if let Ok(v) = val[..end].parse::<f64>() {
                return v;
            }
        }
        search = &search[idx + needle.len()..];
    }
    default
}

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 5.0);
    let height = param_f64("height", 8.0);
    let thickness = param_f64("thickness", 1.0);
    let cut_z = height - radius;
    let vmax = (cut_z / radius).clamp(-1.0, 1.0).asin();
    let solid = MakeOneAxis::sphere_lat(radius, -FRAC_PI_2, vmax)?
        .solid()?
        .into_shape();
    let flat = all_faces(&solid)
        .into_iter()
        .find(|f| {
            matches!(
                bt::surface(f).0.as_deref(),
                Some(occt_geom::Surface::Plane(_))
            )
        })
        .ok_or_else(|| Refusal("sphere cut flat face not found".into()))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &[flat],
        -thickness,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the sphere open at a cut".into());
    }
    Ok(maker.shape().clone())
}
