use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::{Shape, Wire};
use std::sync::Arc;

const HALF_SIDE: f64 = 10.0;
const HOLES: [(f64, f64); 2] = [(-5.0, 0.0), (5.0, 0.0)];
const HOLE_RADIUS: f64 = 3.0;
const EACH_SIDE: f64 = 1.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

pub fn build() -> Result<Shape, Refusal> {
    let z0 = -EACH_SIDE;
    let outer = polygon_wire(&[
        Pnt::new(-HALF_SIDE, -HALF_SIDE, z0),
        Pnt::new(HALF_SIDE, -HALF_SIDE, z0),
        Pnt::new(HALF_SIDE, HALF_SIDE, z0),
        Pnt::new(-HALF_SIDE, HALF_SIDE, z0),
    ])?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, z0),
        Dir::DZ,
        Dir::DX,
    )?)));
    let mut mf = MakeFace::surface_wire(&pl, &outer, true)?;
    for (hx, hy) in HOLES {
        let c = Arc::new(Curve::Circle(Circle::new(
            Ax2::new(Pnt::new(hx, hy, z0), Dir::DZ, Dir::DX)?,
            HOLE_RADIUS,
        )?));
        let e = MakeEdge::curve(&c)?.edge()?.clone();
        let w = MakeWire::from_edges(&[e])?.wire()?.clone();
        let hole_rev = Wire::from_shape_unchecked(w.as_shape().reversed());
        mf.add(&hole_rev)?;
    }
    let face = mf.face_result()?.clone();
    let solid = extrude(face.as_shape(), Vec3::new(0.0, 0.0, 2.0 * EACH_SIDE))?;
    Ok(ensure_positive_volume(solid))
}
