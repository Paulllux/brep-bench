use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

const FLOOR: f64 = 10.0;
const BEND_RADIUS: f64 = 2.0;
const WALL: f64 = 10.0;
const WIDTH: f64 = 8.0;
const THICKNESS: f64 = 1.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

pub fn build() -> Result<Shape, Refusal> {
    let r = BEND_RADIUS;
    let ro = r + THICKNESS;
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let bend_ax = Ax2::new(Pnt::new(0.0, 0.0, r), ny, Dir::DX)?;
    let inner_c = Arc::new(Curve::Circle(Circle::new(bend_ax, r)?));
    let outer_c = Arc::new(Curve::Circle(Circle::new(bend_ax, ro)?));

    let edges = [
        MakeEdge::from_points(&Pnt::new(-FLOOR, 0.0, 0.0), &Pnt::new(0.0, 0.0, 0.0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&inner_c, 3.0 * FRAC_PI_2, TAU)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(r, 0.0, r), &Pnt::new(r, 0.0, r + WALL))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(r, 0.0, r + WALL), &Pnt::new(ro, 0.0, r + WALL))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(ro, 0.0, r + WALL), &Pnt::new(ro, 0.0, r))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&outer_c, 3.0 * FRAC_PI_2, TAU)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, -THICKNESS), &Pnt::new(-FLOOR, 0.0, -THICKNESS))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(-FLOOR, 0.0, -THICKNESS), &Pnt::new(-FLOOR, 0.0, 0.0))?
            .edge()?
            .clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&bend_ax))));
    let section = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let solid = extrude(section.as_shape(), Vec3::new(0.0, WIDTH, 0.0))?;
    Ok(ensure_positive_volume(solid))
}
