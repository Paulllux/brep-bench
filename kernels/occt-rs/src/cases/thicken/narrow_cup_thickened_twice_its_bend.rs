use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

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
    let bend_ax = Ax2::new(Pnt::new(3.0, 0.0, 2.0), ny, Dir::DX)?;
    let bend_c = Arc::new(Curve::Circle(Circle::new(bend_ax, 2.0)?));

    let edges = [
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(3.0, 0.0, 0.0))?
            .edge()?
            .clone(),
        MakeEdge::curve_params(&bend_c, 3.0 * FRAC_PI_2, TAU)?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(5.0, 0.0, 2.0), &Pnt::new(5.0, 0.0, 10.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(5.0, 0.0, 10.0), &Pnt::new(1.0, 0.0, 10.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(1.0, 0.0, 10.0), &Pnt::new(1.0, 0.0, 4.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(1.0, 0.0, 4.0), &Pnt::new(0.0, 0.0, 4.0))?
            .edge()?
            .clone(),
        MakeEdge::from_points(&Pnt::new(0.0, 0.0, 4.0), &Pnt::new(0.0, 0.0, 0.0))?
            .edge()?
            .clone(),
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&bend_ax))));
    let section = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);
    let solid = MakeRevol::full(section.as_shape(), &oz, true)?
        .shape()
        .clone();
    Ok(ensure_positive_volume(solid))
}
