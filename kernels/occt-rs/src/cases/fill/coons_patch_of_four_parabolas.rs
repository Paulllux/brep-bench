use crate::helpers::polygon_face;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BezierCurve, Curve, HCurve, HSurface, Plane, Surface};
use occt_geomfill::bezier_curves::GeomFillBezierCurves;
use occt_geomfill::filling::FillingStyle;
use occt_gp::{Dir, Pnt};
use occt_gprop::volume_properties;
use occt_sewing::Sewing;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};
use std::sync::Arc;

fn capped(loops: &[Vec<Pnt>]) -> Result<Shape, Refusal> {
    let curves: Vec<BezierCurve> = loops
        .iter()
        .map(|pts| BezierCurve::new(pts.clone()))
        .collect::<Result<_, _>>()?;
    let patch = GeomFillBezierCurves::from_4(
        &curves[0],
        &curves[1],
        &curves[2],
        &curves[3],
        FillingStyle::StretchStyle,
    )?
    .into_surface()
    .ok_or("GeomFillBezierCurves produced no surface")?;
    let patch_surf: HSurface = Arc::new(Surface::Bezier(patch));
    let mut faces: Vec<Face> = vec![MakeFace::surface(&patch_surf, 1e-9)?.face_result()?.clone()];

    for (pts, curve) in loops.iter().zip(curves.iter()) {
        let start = pts[0];
        let end = *pts.last().ok_or("empty boundary curve")?;
        let end0 = Pnt::new(end.x(), end.y(), 0.0);
        let start0 = Pnt::new(start.x(), start.y(), 0.0);

        let hc: HCurve = Arc::new(Curve::Bezier(curve.clone()));
        let e0 = MakeEdge::curve(&hc)?.edge()?.clone();
        let e1 = MakeEdge::from_points(&end, &end0)?.edge()?.clone();
        let e2 = MakeEdge::from_points(&end0, &start0)?.edge()?.clone();
        let e3 = MakeEdge::from_points(&start0, &start)?.edge()?.clone();
        let wire = MakeWire::from_edges(&[e0, e1, e2, e3])?.wire()?.clone();

        let dx = end.x() - start.x();
        let dy = end.y() - start.y();
        let normal = Dir::new(dy, -dx, 0.0)?;
        let plane: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(start, normal)));
        faces.push(MakeFace::surface_wire(&plane, &wire, true)?.face_result()?.clone());
    }

    faces.push(polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(10.0, 10.0, 0.0),
        Pnt::new(0.0, 10.0, 0.0),
    ])?);

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for f in &faces {
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let mut ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing made no shell of the faces".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    ex.next();
    if ex.more() || !bt::is_closed(shell.as_shape()) {
        return Err("Sewing did not close the faces into one shell".into());
    }
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    let mut shape = solid.into_shape();
    if volume_properties(&shape, false, false)?.mass() < 0.0 {
        shape = shape.reversed();
    }
    Ok(shape)
}

pub fn build() -> Result<Shape, Refusal> {
    let loops = vec![
        vec![
            Pnt::new(0.0, 0.0, 10.0),
            Pnt::new(5.0, 0.0, 14.0),
            Pnt::new(10.0, 0.0, 10.0),
        ],
        vec![
            Pnt::new(10.0, 0.0, 10.0),
            Pnt::new(10.0, 5.0, 6.0),
            Pnt::new(10.0, 10.0, 10.0),
        ],
        vec![
            Pnt::new(10.0, 10.0, 10.0),
            Pnt::new(5.0, 10.0, 6.0),
            Pnt::new(0.0, 10.0, 10.0),
        ],
        vec![
            Pnt::new(0.0, 10.0, 10.0),
            Pnt::new(0.0, 5.0, 14.0),
            Pnt::new(0.0, 0.0, 10.0),
        ],
    ];
    capped(&loops)
}
