use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const LEG: f64 = 10.0;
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
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let ax2 = Ax2::new(Pnt::new(0.0, 0.0, 0.0), ny, Dir::DX)?;
    let circ = Arc::new(Curve::Circle(Circle::new(ax2, THICKNESS)?));

    let edges = [
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, -THICKNESS), &Pnt::new(LEG, 0.0, -THICKNESS))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(LEG, 0.0, -THICKNESS), &Pnt::new(LEG, 0.0, 0.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(LEG, 0.0, 0.0), &Pnt::new(0.0, 0.0, 0.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(0.0, 0.0, LEG))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, LEG), &Pnt::new(-THICKNESS, 0.0, LEG))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(-THICKNESS, 0.0, LEG), &Pnt::new(-THICKNESS, 0.0, 0.0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&circ, PI, 3.0 * FRAC_PI_2)?
            .edge()?
            .clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax2))));
    let section = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let solid = extrude(section.as_shape(), Vec3::new(0.0, WIDTH, 0.0))?;
    Ok(ensure_positive_volume(solid))
}
