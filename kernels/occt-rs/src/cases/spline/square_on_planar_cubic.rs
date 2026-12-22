use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakePolygon, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{BezierCurve, Curve, GeomCurve, HCurve};
use occt_gp::{Dir, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const CONTROL: [(f64, f64, f64); 4] = [
    (0.0, 0.0, 0.0),
    (16.0, 12.0, 0.0),
    (18.0, 26.0, 0.0),
    (12.0, 34.0, 0.0),
];
const HALF: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles: Vec<Pnt> = CONTROL.iter().map(|&(x, y, z)| Pnt::new(x, y, z)).collect();
    let bezier = BezierCurve::new(poles)?;
    let d1 = bezier.d1(bezier.first_parameter())?;
    let curve: HCurve = Arc::new(Curve::Bezier(bezier));
    let path_edge = MakeEdge::curve(&curve)?.edge()?.clone();
    let spine = MakeWire::from_edges(&[path_edge])?.wire()?.clone();

    let up = Vec3::new(0.0, 0.0, 1.0);
    let across = up.crossed(&d1.d1).normalized()?;
    let corners: Vec<Pnt> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .map(|(a, b)| {
            d1.p.translated(
                &across
                    .multiplied(a * HALF)
                    .added(&up.multiplied(b * HALF)),
            )
        })
        .collect();
    let poly_wire = MakePolygon::from_points(&corners, true)?.wire()?.clone();

    let mut pipe = MakePipeShell::new(&spine);
    pipe.set_mode_binormal(&Dir::DZ)?;
    pipe.add(poly_wire.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the square along the curve".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept bar did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
