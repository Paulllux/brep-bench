use crate::helpers::{cylinder, extrude, fuse};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, Vec3, D};
use occt_topo::{Edge, Shape};
use std::f64::consts::TAU;
use std::sync::Arc;

const LOBE_X: f64 = 30.0;
const LOBE_RADIUS: f64 = 10.0;
const WAIST: f64 = 4.0;
const BLEND: f64 = 6.0;
const THICKNESS: f64 = 10.0;
const BOSS_TOP: f64 = 30.0;

fn p2(x: f64, y: f64) -> Pnt {
    Pnt::new(x, y, 0.0)
}

fn line_edge(a: (f64, f64), b: (f64, f64)) -> Result<Edge, Refusal> {
    Ok(MakeEdge::from_points(&p2(a.0, a.1), &p2(b.0, b.1))?.edge()?.clone())
}

fn arc_ccw(center: (f64, f64), radius: f64, a: (f64, f64), b: (f64, f64)) -> Result<Edge, Refusal> {
    let ax = Ax2::from_pnt_d_d(p2(center.0, center.1), D::Z, D::X);
    let c: HCurve = Arc::new(Curve::Circle(Circle::new(ax, radius)?));
    let u1 = (a.1 - center.1).atan2(a.0 - center.0);
    let mut u2 = (b.1 - center.1).atan2(b.0 - center.0);
    if u2 <= u1 {
        u2 += TAU;
    }
    Ok(MakeEdge::curve_params(&c, u1, u2)?.edge()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let reach = LOBE_RADIUS + BLEND;
    let lift = WAIST + BLEND;
    let bx = LOBE_X - (reach * reach - lift * lift).sqrt();
    let k = LOBE_RADIUS / reach;
    let tx = LOBE_X + k * (bx - LOBE_X);
    let ty = k * lift;

    let edges = [
        line_edge((-bx, -WAIST), (bx, -WAIST))?,
        arc_ccw((bx, -lift), BLEND, (tx, -ty), (bx, -WAIST))?,
        arc_ccw((LOBE_X, 0.0), LOBE_RADIUS, (tx, -ty), (tx, ty))?,
        arc_ccw((bx, lift), BLEND, (bx, WAIST), (tx, ty))?,
        line_edge((bx, WAIST), (-bx, WAIST))?,
        arc_ccw((-bx, lift), BLEND, (-tx, ty), (-bx, WAIST))?,
        arc_ccw((-LOBE_X, 0.0), LOBE_RADIUS, (-tx, ty), (-tx, -ty))?,
        arc_ccw((-bx, -lift), BLEND, (-bx, -WAIST), (-tx, -ty))?,
    ];

    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_d(D::Z))));
    let outline = MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone();
    let plate = extrude(outline.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;
    let boss = cylinder(
        Ax2::from_pnt_dir(Pnt::new(LOBE_X, 0.0, 0.0), gp::DZ),
        LOBE_RADIUS,
        BOSS_TOP,
    )?;
    fuse(&plate, &boss)
}
