use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakePolygon};
use occt_geom::{HSurface, Plane, Surface};
use occt_gp::{gp, Ax3, Pnt, D};
use occt_topo::{Shape, Wire};
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const BEND_RADIUS: f64 = 30.0;
const OUTER: f64 = 18.0;
const INNER: f64 = 14.0;
const TURN: f64 = FRAC_PI_2;

fn square(side: f64) -> Result<Wire, Refusal> {
    let h = side / 2.0;
    let pts = [
        Pnt::new(BEND_RADIUS - h, 0.0, -h),
        Pnt::new(BEND_RADIUS + h, 0.0, -h),
        Pnt::new(BEND_RADIUS + h, 0.0, h),
        Pnt::new(BEND_RADIUS - h, 0.0, h),
    ];
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    // xz plane with Vx = +X, Vy = +Z, N = -Y: outer square is CCW, reversed inner square is CW hole.
    let xz_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, 0.0, 0.0),
        D::NY,
        D::X,
    ))));
    let mut maker = MakeFace::surface_wire(&xz_plane, &square(OUTER)?, true)?;
    maker.add(&square(INNER)?.reversed())?;
    if !maker.is_done() {
        return Err("MakeFace could not make the hollow square".into());
    }
    revolve(maker.face_result()?.as_shape(), gp::OZ, TURN)
}
