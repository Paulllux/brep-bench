use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::PI;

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

fn cut_beyond_line(
    solid: &Shape,
    point: (f64, f64),
    direction: (f64, f64),
    reach: f64,
) -> Result<Shape, Refusal> {
    let (px, pz) = point;
    let (dx, dz) = direction;
    let beyond = |q: (f64, f64)| (q.0 - px) * dz - (q.1 - pz) * dx;
    let corners = [(0.0, -reach), (reach, -reach), (reach, reach), (0.0, reach)];
    let mut section: Vec<(f64, f64)> = Vec::new();
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let (sa, sb) = (beyond(a), beyond(b));
        if sa >= 0.0 {
            section.push(a);
        }
        if (sa < 0.0) != (sb < 0.0) {
            let t = sa / (sa - sb);
            section.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    let mut pts: Vec<Pnt> = Vec::new();
    for (rho, z) in section {
        let p = Pnt::new(rho, 0.0, z);
        if pts.last().map_or(true, |prev| prev.distance(&p) > 1e-9) {
            pts.push(p);
        }
    }
    if pts.len() >= 2 && pts.first().unwrap().distance(pts.last().unwrap()) <= 1e-9 {
        pts.pop();
    }
    let face = polygon_face(&pts)?;
    let tool = revolve(face.as_shape(), gp::OZ, 2.0 * PI)?;
    cut(solid, &tool)
}


pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 5.0);
    let default_half_angle = (4.0_f64 / 5.0).acos().to_degrees();
    let alpha = param_f64("half_angle", default_half_angle).to_radians();
    let down_cone = param_f64("distance", 2.0);
    let angle = param_f64("angle", 45.0).to_radians();

    let side = (alpha.sin(), alpha.cos());
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), radius)?;
    let height = 1.6 * radius;
    let c = MakeOneAxis::cone(0.0, height * alpha.tan(), height)?.solid()?.into_shape();
    let sector = common(&ball, &c)?;

    let start = ((radius - down_cone) * side.0, (radius - down_cone) * side.1);
    let along = (
        side.0 * angle.cos() - side.1 * angle.sin(),
        side.0 * angle.sin() + side.1 * angle.cos(),
    );
    cut_beyond_line(&sector, start, along, 2.4 * radius)
}
