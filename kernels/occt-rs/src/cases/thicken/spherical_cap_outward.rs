use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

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

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

pub fn build() -> Result<Shape, Refusal> {
    let radius = param_f64("radius", 10.0);
    let thickness = param_f64("thickness", 2.0);
    let alpha = param_f64("half_angle", (0.6_f64).acos().to_degrees()).to_radians();
    let v0 = FRAC_PI_2 - alpha;

    let r_in = radius.min(radius + thickness);
    let r_out = radius.max(radius + thickness);
    if r_in <= 0.0 || r_out <= r_in {
        return Err("invalid spherical cap radii".into());
    }

    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let ax2 = Ax2::new(Pnt::new(0.0, 0.0, 0.0), ny, Dir::DX)?;
    let inner_c = Arc::new(Curve::Circle(Circle::new(ax2, r_in)?));
    let outer_c = Arc::new(Curve::Circle(Circle::new(ax2, r_out)?));

    let p_in = Pnt::new(r_in * v0.cos(), 0.0, r_in * v0.sin());
    let p_out = Pnt::new(r_out * v0.cos(), 0.0, r_out * v0.sin());

    let edges = [
        MakeEdge::curve_params(&inner_c, v0, FRAC_PI_2)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, r_in), &Pnt::new(0.0, 0.0, r_out))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&outer_c, v0, FRAC_PI_2)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&p_out, &p_in)?.edge()?.clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax2))));
    let section = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    let solid = MakeRevol::full(section.as_shape(), &oz, true)?
        .shape()
        .clone();
    Ok(ensure_positive_volume(solid))
}
