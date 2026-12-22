use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::Shape;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const MAJOR_RADIUS: f64 = 6.0;
const MINOR_RADIUS: f64 = 2.0;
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
    let r_in = MINOR_RADIUS;
    let r_out = MINOR_RADIUS + THICKNESS;
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let ax2 = Ax2::new(Pnt::new(MAJOR_RADIUS, 0.0, 0.0), ny, Dir::DX)?;
    let inner_c = Arc::new(Curve::Circle(Circle::new(ax2, r_in)?));
    let outer_c = Arc::new(Curve::Circle(Circle::new(ax2, r_out)?));

    let edges = [
        MakeEdge::curve_params(&inner_c, FRAC_PI_2, 3.0 * FRAC_PI_2)?
            .edge()?
            .clone(),
        MakeEdge::from_points(
            &Pnt::new(MAJOR_RADIUS, 0.0, -r_in),
            &Pnt::new(MAJOR_RADIUS, 0.0, -r_out),
        )?
        .edge()?
        .clone(),
        MakeEdge::curve_params(&outer_c, FRAC_PI_2, 3.0 * FRAC_PI_2)?
            .edge()?
            .clone(),
        MakeEdge::from_points(
            &Pnt::new(MAJOR_RADIUS, 0.0, r_out),
            &Pnt::new(MAJOR_RADIUS, 0.0, r_in),
        )?
        .edge()?
        .clone(),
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
