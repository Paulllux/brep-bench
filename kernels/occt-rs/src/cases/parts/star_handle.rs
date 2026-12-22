use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::ThruSections;
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::{Shape, Wire};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::sync::Arc;

const TIP_DISTANCE: f64 = 33.1;
const TIP_RADIUS: f64 = 4.0;
const FILLET_DISTANCE: f64 = 15.9;
const FILLET_RADIUS: f64 = 3.0;
const HEIGHT: f64 = 12.0;
const DRAFT_DEG: f64 = 2.0;

fn rot((x, z): (f64, f64), rad: f64) -> (f64, f64) {
    let (s, c) = rad.sin_cos();
    (c * x - s * z, s * x + c * z)
}

fn mirror((x, z): (f64, f64)) -> (f64, f64) {
    (x, -z)
}

fn xz((x, z): (f64, f64), y: f64) -> Pnt {
    Pnt::new(x, y, z)
}

/// Exact star outline in the plane `y = h`, offset inward by `d = h * tan(2 deg)`.
/// Tip circle radii shrink by `d` and fillet circle radii grow by `d`, keeping
/// `r_tip + r_fillet = 7` constant so every straight side translates parallel to
/// itself with constant length and every arc keeps its center and angular span.
fn section_wire(y: f64) -> Result<Wire, Refusal> {
    let d = y * DRAFT_DEG.to_radians().tan();
    let r_tip = TIP_RADIUS - d;
    let r_fil = FILLET_RADIUS + d;

    let cf0 = (FILLET_DISTANCE * FRAC_1_SQRT_2, FILLET_DISTANCE * FRAC_1_SQRT_2);
    let dx = cf0.0 - TIP_DISTANCE;
    let dz = cf0.1;
    let dist = (dx * dx + dz * dz).sqrt();
    let theta = dz.atan2(dx) - ((TIP_RADIUS + FILLET_RADIUS) / dist).acos();

    let (sin_t, cos_t) = theta.sin_cos();
    let on_tip = (TIP_DISTANCE + r_tip * cos_t, r_tip * sin_t);
    let on_fillet = (cf0.0 - r_fil * cos_t, cf0.1 - r_fil * sin_t);

    let tip_norm = Dir::new(0.0, -1.0, 0.0)?;
    let fil_norm = Dir::DY;

    let mut edges = Vec::with_capacity(16);
    for arm in 0..4 {
        let a = (arm as f64) * FRAC_PI_2;
        let fillet_before = rot(mirror(on_fillet), a);
        let tip_before = rot(mirror(on_tip), a);
        let tip_after = rot(on_tip, a);
        let fillet_after = rot(on_fillet, a);

        // Straight side out to the tip.
        edges.push(
            MakeEdge::from_points(&xz(fillet_before, y), &xz(tip_before, y))?
                .edge()?
                .clone(),
        );

        // Convex tip arc: normal -Y, X = +X => Y = +Z, u runs CCW in (x, z) from a - theta to a + theta.
        let tip_center = rot((TIP_DISTANCE, 0.0), a);
        let tip_ax = Ax2::new(xz(tip_center, y), tip_norm, Dir::DX)?;
        let tip_circle = Arc::new(Curve::Circle(Circle::new(tip_ax, r_tip)?));
        edges.push(
            MakeEdge::curve_params(&tip_circle, a - theta, a + theta)?
                .edge()?
                .clone(),
        );

        // Straight side back to the fillet.
        edges.push(
            MakeEdge::from_points(&xz(tip_after, y), &xz(fillet_after, y))?
                .edge()?
                .clone(),
        );

        // Concave fillet arc: normal +Y, X = +X => Y = -Z, u runs from pi - theta - a to pi/2 + theta - a.
        let fil_center = rot(cf0, a);
        let fil_ax = Ax2::new(xz(fil_center, y), fil_norm, Dir::DX)?;
        let fil_circle = Arc::new(Curve::Circle(Circle::new(fil_ax, r_fil)?));
        edges.push(
            MakeEdge::curve_params(&fil_circle, PI - theta - a, FRAC_PI_2 + theta - a)?
                .edge()?
                .clone(),
        );
    }

    Ok(MakeWire::from_edges(&edges)?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let w_bot = section_wire(0.0)?;
    let w_top = section_wire(HEIGHT)?;

    // Ruled loft between the two parallel offset sections produces exact planes for the
    // 8 straight sides, exact cones for the 8 circular arcs, and planar end caps at y = 0, 12.
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the drafted star handle".into());
    }
    Ok(loft.shape().clone())
}
