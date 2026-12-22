use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BSplineCurve, Curve, Ellipse, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt};
use occt_prim::revol::MakeRevol;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder, Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const EQUATOR: f64 = 3.0;
const POLE: f64 = 6.0;
const THICKNESS: f64 = 1.0;

fn ensure_positive_volume(shape: Shape) -> Shape {
    if let Ok(vp) = occt_gprop::volume_properties(&shape, false, false) {
        if vp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

fn only_shell(shape: &Shape) -> Result<Shell, Refusal> {
    let mut ex = Explorer::find(shape, ShapeEnum::Shell);
    if !ex.more() {
        return Err("no shell".into());
    }
    let found = Shell::from_shape_unchecked(ex.current().clone());
    ex.next();
    if ex.more() {
        return Err("more than one shell".into());
    }
    Ok(found)
}

fn inner_pt_and_deriv(a: f64, c: f64, d: f64, t: f64) -> (Pnt, (f64, f64)) {
    let (st, ct) = t.sin_cos();
    let s = (a * a * st * st + c * c * ct * ct).sqrt();
    let r = a * ct - d * c * ct / s;
    let z = c * st - d * a * st / s;
    let scale = 1.0 - d * a * c / (s * s * s);
    (Pnt::new(r, 0.0, z), (scale * (-a * st), scale * (c * ct)))
}

fn inner_meridian_bspline(a: f64, c: f64, d: f64, n_segs: usize) -> Result<BSplineCurve, Refusal> {
    let t0 = -FRAC_PI_2;
    let t1 = FRAC_PI_2;
    let dt = (t1 - t0) / (n_segs as f64);
    let mut poles = Vec::with_capacity(3 * n_segs + 1);
    for i in 0..n_segs {
        let ta = t0 + (i as f64) * dt;
        let tb = t0 + ((i + 1) as f64) * dt;
        let (pa, da) = inner_pt_and_deriv(a, c, d, ta);
        let (pb, db) = inner_pt_and_deriv(a, c, d, tb);
        poles.push(pa);
        poles.push(Pnt::new(
            pa.x() + (dt / 3.0) * da.0,
            0.0,
            pa.z() + (dt / 3.0) * da.1,
        ));
        poles.push(Pnt::new(
            pb.x() - (dt / 3.0) * db.0,
            0.0,
            pb.z() - (dt / 3.0) * db.1,
        ));
    }
    poles.push(Pnt::new(0.0, 0.0, c - d));
    poles[0] = Pnt::new(0.0, 0.0, -(c - d));

    let knots: Vec<f64> = (0..=n_segs).map(|i| i as f64).collect();
    let mut mults = vec![3i32; n_segs + 1];
    mults[0] = 4;
    mults[n_segs] = 4;
    Ok(BSplineCurve::new(poles, knots, mults, 3, false)?)
}

pub fn build() -> Result<Shape, Refusal> {
    let oz = Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ);

    // Outer prolate spheroid: major radius along +Z, minor along +X (DY x DZ = +DX)
    let outer_frame = Ax2::new(Pnt::new(0.0, 0.0, 0.0), Dir::DY, Dir::DZ)?;
    let outer_pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&outer_frame))));
    let el = Arc::new(Curve::Ellipse(Ellipse::new(outer_frame, POLE, EQUATOR)?));
    let outer_arc = MakeEdge::curve_params(&el, 0.0, PI)?.edge()?.clone();
    let outer_axis = MakeEdge::from_points(&Pnt::new(0.0, 0.0, -POLE), &Pnt::new(0.0, 0.0, POLE))?
        .edge()?
        .clone();
    let outer_wire = MakeWire::from_edges(&[outer_arc, outer_axis])?
        .wire()?
        .clone();
    let outer_face = MakeFace::surface_wire(&outer_pl, &outer_wire, true)?
        .face_result()?
        .clone();
    let outer_solid = ensure_positive_volume(
        MakeRevol::full(outer_face.as_shape(), &oz, true)?
            .shape()
            .clone(),
    );

    // Inner parallel body (exact meridian offset revolved about Z)
    let ny = Dir::new(0.0, -1.0, 0.0)?;
    let inner_pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        ny,
        Dir::DX,
    )?)));
    let inner_bs = Arc::new(Curve::BSpline(inner_meridian_bspline(
        EQUATOR, POLE, THICKNESS, 64,
    )?));
    let inner_arc = MakeEdge::curve(&inner_bs)?.edge()?.clone();
    let inner_axis = MakeEdge::from_points(
        &Pnt::new(0.0, 0.0, POLE - THICKNESS),
        &Pnt::new(0.0, 0.0, -(POLE - THICKNESS)),
    )?
    .edge()?
    .clone();
    let inner_wire = MakeWire::from_edges(&[inner_arc, inner_axis])?
        .wire()?
        .clone();
    let inner_face = MakeFace::surface_wire(&inner_pl, &inner_wire, true)?
        .face_result()?
        .clone();
    let inner_solid = ensure_positive_volume(
        MakeRevol::full(inner_face.as_shape(), &oz, true)?
            .shape()
            .clone(),
    );

    let outer = only_shell(&outer_solid)?;
    let inner = only_shell(&inner_solid)?.reversed();
    let result = Builder.make_solid();
    Builder.add(result.as_shape(), outer.as_shape())?;
    Builder.add(result.as_shape(), inner.as_shape())?;
    Ok(result.into_shape())
}
