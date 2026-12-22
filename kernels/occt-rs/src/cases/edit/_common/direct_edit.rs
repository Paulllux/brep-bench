use crate::helpers::*;
use crate::Refusal;
use occt_bnd::{brep_bnd_lib, BndBox};
use occt_bop::{Builder as BopBuilder, BuilderSolid};
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_classify::brep_class::FaceClassifier;
use occt_classify::brep_class3d::SolidClassifier;
use occt_geom::{Circle, Curve, GeomCurve, GeomSurface, HSurface, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, Pnt2d, Vec3};
use occt_offset::{brep_offset, OffsetStatus};
use occt_shapeanalysis::shape_analysis::get_face_uv_bounds;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Explorer, Face, Orientation, Shape, ShapeEnum, State};
use std::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};
use std::sync::Arc;

const TOL: f64 = 1e-6;

fn unwrap_surface(surf: &Surface) -> &Surface {
    match surf {
        Surface::RectangularTrimmed(rt) => unwrap_surface(rt.basis_surface().as_ref()),
        other => other,
    }
}

fn ensure_positive_solid(shape: Shape) -> Shape {
    if let Ok(gp) = occt_gprop::volume_properties(&shape, false, false) {
        if gp.mass() < 0.0 {
            return shape.reversed();
        }
    }
    shape
}

fn wrap_periodic(mut val: f64, lo: f64, hi: f64, period: f64) -> f64 {
    while val < lo - 1e-4 {
        val += period;
    }
    while val > hi + 1e-4 {
        val -= period;
    }
    val
}

fn project_analytic(surf: &Surface, p: Pnt, u1: f64, u2: f64, v1: f64, v2: f64) -> Option<(f64, f64)> {
    match unwrap_surface(surf) {
        Surface::Plane(pl) => {
            let ax = pl.position();
            let v = Vec3::from_points(ax.location(), &p);
            let u = v.dot(&Vec3::from_dir(ax.x_direction()));
            let w = v.dot(&Vec3::from_dir(ax.y_direction()));
            Some((u, w))
        }
        Surface::Cylinder(cyl) => {
            let ax = cyl.position();
            let v = Vec3::from_points(ax.location(), &p);
            let x = v.dot(&Vec3::from_dir(ax.x_direction()));
            let y = v.dot(&Vec3::from_dir(ax.y_direction()));
            let z = v.dot(&Vec3::from_dir(ax.direction()));
            let u = wrap_periodic(y.atan2(x).rem_euclid(TAU), u1, u2, TAU);
            Some((u, z))
        }
        Surface::Cone(cone) => {
            let ax = cone.position();
            let v = Vec3::from_points(ax.location(), &p);
            let x = v.dot(&Vec3::from_dir(ax.x_direction()));
            let y = v.dot(&Vec3::from_dir(ax.y_direction()));
            let z = v.dot(&Vec3::from_dir(ax.direction()));
            let r = x.hypot(y);
            let a = cone.semi_angle();
            let u = wrap_periodic(y.atan2(x).rem_euclid(TAU), u1, u2, TAU);
            let vp = (r - cone.ref_radius()) * a.sin() + z * a.cos();
            Some((u, vp))
        }
        Surface::Sphere(sph) => {
            let ax = sph.position();
            let v = Vec3::from_points(ax.location(), &p);
            let x = v.dot(&Vec3::from_dir(ax.x_direction()));
            let y = v.dot(&Vec3::from_dir(ax.y_direction()));
            let z = v.dot(&Vec3::from_dir(ax.direction()));
            let r_xy = x.hypot(y);
            let u = wrap_periodic(y.atan2(x).rem_euclid(TAU), u1, u2, TAU);
            let vp = z.atan2(r_xy).clamp(v1, v2);
            Some((u, vp))
        }
        Surface::Torus(tor) => {
            let ax = tor.position();
            let v = Vec3::from_points(ax.location(), &p);
            let x = v.dot(&Vec3::from_dir(ax.x_direction()));
            let y = v.dot(&Vec3::from_dir(ax.y_direction()));
            let z = v.dot(&Vec3::from_dir(ax.direction()));
            let r_xy = x.hypot(y);
            let u = wrap_periodic(y.atan2(x).rem_euclid(TAU), u1, u2, TAU);
            let vp = wrap_periodic(z.atan2(r_xy - tor.major_radius()).rem_euclid(TAU), v1, v2, TAU);
            Some((u, vp))
        }
        _ => None,
    }
}

fn face_distance(f: &Face, p: Pnt) -> f64 {
    let Ok(Some(surf)) = bt::surface_transformed(f) else {
        return f64::INFINITY;
    };
    let (u1, u2, v1, v2) = get_face_uv_bounds(f);
    if !u1.is_finite() || !u2.is_finite() || !v1.is_finite() || !v2.is_finite() {
        return f64::INFINITY;
    }
    let mut fc = FaceClassifier::new();
    let mut best_in = f64::INFINITY;

    if let Some((u, v)) = project_analytic(surf.as_ref(), p, u1, u2, v1, v2) {
        if u >= u1 - 1e-3 && u <= u2 + 1e-3 && v >= v1 - 1e-3 && v <= v2 + 1e-3 {
            if fc.perform(f, &Pnt2d::new(u, v), 1e-4, false, 1e-4).is_ok()
                && matches!(fc.state(), State::In | State::On)
            {
                if let Ok(q) = surf.d0(u, v) {
                    best_in = best_in.min(q.distance(&p));
                }
            }
        }
    }
    if best_in < 1e-5 {
        return best_in;
    }

    // Grid + Gauss-Newton refinement for B-spline / general faces.
    let mut best_uv_in: Option<(f64, f64, f64)> = None;
    let mut best_uv_any: Option<(f64, f64, f64)> = None;
    let n = 8usize;
    for i in 0..=n {
        let u = u1 + (u2 - u1) * (i as f64) / (n as f64);
        for j in 0..=n {
            let v = v1 + (v2 - v1) * (j as f64) / (n as f64);
            if let Ok(q) = surf.d0(u, v) {
                let d = q.distance(&p);
                if best_uv_any.is_none_or(|b| d < b.2) {
                    best_uv_any = Some((u, v, d));
                }
                if fc.perform(f, &Pnt2d::new(u, v), 1e-4, false, 1e-4).is_ok()
                    && matches!(fc.state(), State::In | State::On)
                    && best_uv_in.is_none_or(|b| d < b.2)
                {
                    best_uv_in = Some((u, v, d));
                }
            }
        }
    }

    let refine = |mut u: f64, mut v: f64| -> (f64, f64, f64) {
        let mut best_d = surf.d0(u, v).map(|q| q.distance(&p)).unwrap_or(f64::INFINITY);
        for _ in 0..8 {
            let Ok(d1) = surf.d1(u, v) else { break };
            let r = Vec3::from_points(&p, &d1.p);
            let a11 = d1.d1u.dot(&d1.d1u) + 1e-12;
            let a12 = d1.d1u.dot(&d1.d1v);
            let a22 = d1.d1v.dot(&d1.d1v) + 1e-12;
            let b1 = -d1.d1u.dot(&r);
            let b2 = -d1.d1v.dot(&r);
            let det = a11 * a22 - a12 * a12;
            if det.abs() < 1e-20 {
                break;
            }
            let du = (a22 * b1 - a12 * b2) / det;
            let dv = (a11 * b2 - a12 * b1) / det;
            let nu = (u + du).clamp(u1, u2);
            let nv = (v + dv).clamp(v1, v2);
            if let Ok(nq) = surf.d0(nu, nv) {
                let nd = nq.distance(&p);
                if nd < best_d {
                    u = nu;
                    v = nv;
                    best_d = nd;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        (u, v, best_d)
    };

    if let Some((u0, v0, _)) = best_uv_in {
        let (u, v, d) = refine(u0, v0);
        if fc.perform(f, &Pnt2d::new(u, v), 1e-4, false, 1e-4).is_ok()
            && matches!(fc.state(), State::In | State::On)
        {
            best_in = best_in.min(d);
        } else {
            best_in = best_in.min(best_uv_in.unwrap().2);
        }
    }
    if let Some((u0, v0, _)) = best_uv_any {
        let (u, v, d) = refine(u0, v0);
        if fc.perform(f, &Pnt2d::new(u, v), 1e-4, false, 1e-4).is_ok()
            && matches!(fc.state(), State::In | State::On)
        {
            best_in = best_in.min(d);
        } else if !best_in.is_finite() {
            best_in = d + 1e-3;
        }
    }

    // Also check edges of the face for exact boundary distances.
    let mut exp_e = Explorer::find(f.as_shape(), ShapeEnum::Edge);
    while exp_e.more() {
        if let Ok(e) = Edge::try_from(exp_e.current().clone()) {
            if let Ok((Some(c), t0, t1)) = bt::curve_transformed(&e) {
                for k in 0..=4 {
                    let t = t0 + (t1 - t0) * (k as f64) / 4.0;
                    if let Ok(q) = c.value(t) {
                        best_in = best_in.min(q.distance(&p));
                    }
                }
            }
        }
        exp_e.next();
    }

    best_in
}

fn nearest_face(solid: &Shape, p: Pnt) -> Result<Face, Refusal> {
    let mut best: Option<(f64, Face)> = None;
    for f in all_faces(solid) {
        let d = face_distance(&f, p);
        if best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, f));
        }
    }
    best.map(|(_, f)| f)
        .ok_or_else(|| Refusal("no faces in solid".into()))
}

fn surface_dist_and_normal(surf: &Surface, orient_sign: f64, p: Pnt) -> Option<(f64, Vec3)> {
    match unwrap_surface(surf) {
        Surface::Plane(pl) => {
            let ax = pl.position();
            let n = Vec3::from_dir(ax.x_direction())
                .crossed(&Vec3::from_dir(ax.y_direction()))
                .multiplied(orient_sign);
            let sd = Vec3::from_points(ax.location(), &p).dot(&n);
            Some((sd, n))
        }
        Surface::Cylinder(cyl) => {
            let ax = cyl.position();
            let z_dir = Vec3::from_dir(ax.direction());
            let v = Vec3::from_points(ax.location(), &p);
            let rad = v.subtracted(&z_dir.multiplied(v.dot(&z_dir)));
            let r = rad.magnitude();
            if r < 1e-12 {
                return None;
            }
            let e_r = rad.multiplied(1.0 / r);
            let sgn = orient_sign * if ax.direct() { 1.0 } else { -1.0 };
            Some(((r - cyl.radius()) * sgn, e_r.multiplied(sgn)))
        }
        Surface::Cone(cone) => {
            let ax = cone.position();
            let z_dir = Vec3::from_dir(ax.direction());
            let v = Vec3::from_points(ax.location(), &p);
            let z = v.dot(&z_dir);
            let rad = v.subtracted(&z_dir.multiplied(z));
            let r = rad.magnitude();
            if r < 1e-12 {
                return None;
            }
            let e_r = rad.multiplied(1.0 / r);
            let a = cone.semi_angle();
            let sgn = orient_sign * if ax.direct() { 1.0 } else { -1.0 };
            let n = e_r
                .multiplied(a.cos())
                .subtracted(&z_dir.multiplied(a.sin()))
                .multiplied(sgn);
            let sd = ((r - cone.ref_radius()) * a.cos() - z * a.sin()) * sgn;
            Some((sd, n))
        }
        Surface::Sphere(sph) => {
            let ax = sph.position();
            let v = Vec3::from_points(ax.location(), &p);
            let r = v.magnitude();
            if r < 1e-12 {
                return None;
            }
            let e_r = v.multiplied(1.0 / r);
            let sgn = orient_sign * if ax.direct() { 1.0 } else { -1.0 };
            Some(((r - sph.radius()) * sgn, e_r.multiplied(sgn)))
        }
        Surface::Torus(tor) => {
            let ax = tor.position();
            let z_dir = Vec3::from_dir(ax.direction());
            let v = Vec3::from_points(ax.location(), &p);
            let z = v.dot(&z_dir);
            let rad = v.subtracted(&z_dir.multiplied(z));
            let r = rad.magnitude();
            if r < 1e-12 {
                return None;
            }
            let e_r = rad.multiplied(1.0 / r);
            let tube = e_r
                .multiplied(r - tor.major_radius())
                .added(&z_dir.multiplied(z));
            let tr = tube.magnitude();
            if tr < 1e-12 {
                return None;
            }
            let e_t = tube.multiplied(1.0 / tr);
            let sgn = orient_sign * if ax.direct() { 1.0 } else { -1.0 };
            Some(((tr - tor.minor_radius()) * sgn, e_t.multiplied(sgn)))
        }
        _ => None,
    }
}

fn surfaces_coincident(a: &Surface, sa: f64, b: &Surface, sb: f64) -> bool {
    match (unwrap_surface(a), unwrap_surface(b)) {
        (Surface::Plane(p1), Surface::Plane(p2)) => {
            let n1 = Vec3::from_dir(p1.position().x_direction())
                .crossed(&Vec3::from_dir(p1.position().y_direction()))
                .multiplied(sa);
            let n2 = Vec3::from_dir(p2.position().x_direction())
                .crossed(&Vec3::from_dir(p2.position().y_direction()))
                .multiplied(sb);
            n1.dot(&n2) > 1.0 - 1e-6
                && Vec3::from_points(p1.location(), p2.location()).dot(&n1).abs() < 1e-5
        }
        (Surface::Cylinder(c1), Surface::Cylinder(c2)) => {
            let d1 = Vec3::from_dir(c1.position().direction());
            let d2 = Vec3::from_dir(c2.position().direction());
            let s1 = sa * if c1.position().direct() { 1.0 } else { -1.0 };
            let s2 = sb * if c2.position().direct() { 1.0 } else { -1.0 };
            if (c1.radius() - c2.radius()).abs() > 1e-5 || (s1 - s2).abs() > 1e-5 {
                return false;
            }
            if d1.dot(&d2).abs() < 1.0 - 1e-6 {
                return false;
            }
            let dv = Vec3::from_points(c1.location(), c2.location());
            dv.subtracted(&d1.multiplied(dv.dot(&d1))).magnitude() < 1e-5
        }
        (Surface::Cone(c1), Surface::Cone(c2)) => {
            let a1 = c1.semi_angle();
            let a2 = c2.semi_angle();
            if (a1.abs() - a2.abs()).abs() > 1e-5 || a1.sin().abs() < 1e-9 {
                return false;
            }
            let d1 = Vec3::from_dir(c1.position().direction());
            let d2 = Vec3::from_dir(c2.position().direction());
            let apex1 = c1
                .location()
                .translated(&d1.multiplied(-c1.ref_radius() / a1.tan()));
            let apex2 = c2
                .location()
                .translated(&d2.multiplied(-c2.ref_radius() / a2.tan()));
            let exp1 = if a1 >= 0.0 { d1 } else { d1.multiplied(-1.0) };
            let exp2 = if a2 >= 0.0 { d2 } else { d2.multiplied(-1.0) };
            let s1 = sa * if c1.position().direct() { 1.0 } else { -1.0 };
            let s2 = sb * if c2.position().direct() { 1.0 } else { -1.0 };
            apex1.distance(&apex2) < 1e-4 && exp1.dot(&exp2) > 1.0 - 1e-6 && (s1 - s2).abs() < 1e-5
        }
        (Surface::Sphere(s1), Surface::Sphere(s2)) => {
            let sg1 = sa * if s1.position().direct() { 1.0 } else { -1.0 };
            let sg2 = sb * if s2.position().direct() { 1.0 } else { -1.0 };
            s1.location().distance(s2.location()) < 1e-5
                && (s1.radius() - s2.radius()).abs() < 1e-5
                && (sg1 - sg2).abs() < 1e-5
        }
        (Surface::Torus(t1), Surface::Torus(t2)) => {
            let d1 = Vec3::from_dir(t1.position().direction());
            let d2 = Vec3::from_dir(t2.position().direction());
            let sg1 = sa * if t1.position().direct() { 1.0 } else { -1.0 };
            let sg2 = sb * if t2.position().direct() { 1.0 } else { -1.0 };
            t1.location().distance(t2.location()) < 1e-5
                && d1.dot(&d2).abs() > 1.0 - 1e-6
                && (t1.major_radius() - t2.major_radius()).abs() < 1e-5
                && (t1.minor_radius() - t2.minor_radius()).abs() < 1e-5
                && (sg1 - sg2).abs() < 1e-5
        }
        _ => false,
    }
}

fn make_enlarged_face(surf: &HSurface, bbox: &BndBox, pad: f64, tol: f64) -> Option<Face> {
    let (xmin, ymin, zmin, xmax, ymax, zmax) = bbox.get().ok()?;
    let diag = ((xmax - xmin).powi(2) + (ymax - ymin).powi(2) + (zmax - zmin).powi(2)).sqrt();
    let span = diag + pad * 2.0 + 10.0;
    let center = Pnt::new(0.5 * (xmin + xmax), 0.5 * (ymin + ymax), 0.5 * (zmin + zmax));

    match unwrap_surface(surf.as_ref()) {
        Surface::Plane(pl) => {
            let ax = pl.position();
            let v = Vec3::from_points(ax.location(), &center);
            let uc = v.dot(&Vec3::from_dir(ax.x_direction()));
            let vc = v.dot(&Vec3::from_dir(ax.y_direction()));
            MakeFace::surface_bounds(surf, uc - span, uc + span, vc - span, vc + span, tol)
                .ok()?
                .face_result()
                .ok()
                .cloned()
        }
        Surface::Cylinder(cyl) => {
            let ax = cyl.position();
            let v = Vec3::from_points(ax.location(), &center);
            let vc = v.dot(&Vec3::from_dir(ax.direction()));
            MakeFace::surface_bounds(surf, 0.0, TAU, vc - span, vc + span, tol)
                .ok()?
                .face_result()
                .ok()
                .cloned()
        }
        Surface::Cone(cone) => {
            let ax = cone.position();
            let a = cone.semi_angle();
            let v = Vec3::from_points(ax.location(), &center);
            let vc = v.dot(&Vec3::from_dir(ax.direction())) / a.cos();
            let mut v0 = vc - span;
            let mut v1 = vc + span;
            if a.sin().abs() > 1e-9 {
                let v_apex = -cone.ref_radius() / a.sin();
                if a.sin() > 0.0 {
                    v0 = v0.max(v_apex);
                } else {
                    v1 = v1.min(v_apex);
                }
            }
            MakeFace::surface_bounds(surf, 0.0, TAU, v0, v1, tol)
                .ok()?
                .face_result()
                .ok()
                .cloned()
        }
        Surface::Sphere(_) => {
            MakeFace::surface_bounds(surf, 0.0, TAU, -FRAC_PI_2, FRAC_PI_2, tol)
                .ok()?
                .face_result()
                .ok()
                .cloned()
        }
        Surface::Torus(_) => MakeFace::surface_bounds(surf, 0.0, TAU, 0.0, TAU, tol)
            .ok()?
            .face_result()
            .ok()
            .cloned(),
        _ => None,
    }
}

fn cell_face_interior_point_and_normal(
    _cell: &Shape,
    cell_clf: &mut SolidClassifier,
    cell_diag: f64,
    f: &Face,
) -> Option<(Pnt, Vec3)> {
    let surf = bt::surface_transformed(f).ok().flatten()?;
    let (u1, u2, v1, v2) = get_face_uv_bounds(f);
    if !u1.is_finite() || !u2.is_finite() || !v1.is_finite() || !v2.is_finite() {
        return None;
    }
    let mut fc = FaceClassifier::new();
    let mut picked: Option<(f64, f64)> = None;
    let um = 0.5 * (u1 + u2);
    let vm = 0.5 * (v1 + v2);
    if fc.perform(f, &Pnt2d::new(um, vm), 1e-5, false, 1e-5).is_ok()
        && fc.state() == State::In
    {
        picked = Some((um, vm));
    }
    if picked.is_none() {
        'grid: for i in 1..=7 {
            let u = u1 + (u2 - u1) * (i as f64) / 8.0;
            for j in 1..=7 {
                let v = v1 + (v2 - v1) * (j as f64) / 8.0;
                if fc.perform(f, &Pnt2d::new(u, v), 1e-5, false, 1e-5).is_ok()
                    && fc.state() == State::In
                {
                    picked = Some((u, v));
                    break 'grid;
                }
            }
        }
    }
    let (u, v) = picked.unwrap_or((um, vm));
    let d1 = surf.d1(u, v).ok()?;
    let mut n = d1.d1u.crossed(&d1.d1v);
    n.normalize().ok()?;
    if f.orientation() == Orientation::Reversed {
        n.reverse();
    }
    let eps = (cell_diag * 2e-3).clamp(1e-4, 0.05);
    let p_out = d1.p.translated(&n.multiplied(eps));
    let p_in = d1.p.translated(&n.multiplied(-eps));
    if cell_clf.perform(&p_out, 1e-5).is_ok()
        && cell_clf.state() == State::In
        && cell_clf.perform(&p_in, 1e-5).is_ok()
        && cell_clf.state() == State::Out
    {
        n.reverse();
    }
    Some((d1.p, n))
}

fn select_and_fuse_cells(
    orig_solid: &Shape,
    split_faces: Vec<Shape>,
    targets: &[(HSurface, f64, f64)], // (surface, orient_sign, shift)
) -> Result<Shape, Refusal> {
    let mut oriented_faces: Vec<Shape> = Vec::with_capacity(split_faces.len() * 2);
    for f in split_faces {
        oriented_faces.push(f.oriented(Orientation::Forward));
        oriented_faces.push(f.oriented(Orientation::Reversed));
    }
    let mut bs = BuilderSolid::new();
    bs.set_shapes(oriented_faces);
    bs.set_avoid_internal_shapes(true);
    bs.perform();
    if bs.has_errors() || bs.areas().is_empty() {
        return Err("BuilderSolid could not close the edited solid".into());
    }

    let mut orig_clf =
        SolidClassifier::new(orig_solid).map_err(|e| Refusal(e.to_string()))?;
    let mut kept_cells: Vec<Shape> = Vec::new();

    for cell in bs.areas() {
        let Ok(gp) = occt_gprop::volume_properties(cell, false, false) else {
            continue;
        };
        // Negative-volume solids from BuilderSolid are unmatched exterior hole-shells
        // (the unbounded complement of the arrangement), NOT bounded atomic cells.
        if gp.mass() <= 1e-9 {
            continue;
        }
        let cell_pos = cell.clone();
        let mut cbb = BndBox::new();
        let _ = brep_bnd_lib::add(&cell_pos, &mut cbb, false);
        let cell_diag = cbb
            .get()
            .map(|(x0, y0, z0, x1, y1, z1)| {
                ((x1 - x0).powi(2) + (y1 - y0).powi(2) + (z1 - z0).powi(2)).sqrt()
            })
            .unwrap_or(1.0);
        let Ok(mut cell_clf) = SolidClassifier::new(&cell_pos) else {
            continue;
        };

        let mut accept = true;
        for cf in all_faces(&cell_pos) {
            let Some((q, n_cf)) =
                cell_face_interior_point_and_normal(&cell_pos, &mut cell_clf, cell_diag, &cf)
            else {
                continue;
            };
            let mut best_match: Option<(f64, f64, f64)> = None; // (|sd|, dot, shift)
            for (tsurf, tsign, tshift) in targets {
                if let Some((sd, n_t)) = surface_dist_and_normal(tsurf.as_ref(), *tsign, q) {
                    let dot = n_cf.dot(&n_t);
                    if sd.abs() < 1e-2 && dot.abs() > 0.95 {
                        if best_match.is_none_or(|b| sd.abs() < b.0) {
                            best_match = Some((sd.abs(), dot, *tshift));
                        }
                    }
                }
            }
            if let Some((_, dot, shift)) = best_match {
                if dot < 0.0 {
                    // Cell is on the air side of this target surface: allowed ONLY if the
                    // surface did not move inward and this face is an internal partition
                    // strictly inside the original solid.
                    if shift < -1e-9 {
                        accept = false;
                        break;
                    }
                    let inside_orig = orig_clf.perform(&q, 1e-4).is_ok()
                        && orig_clf.state() == State::In;
                    if !inside_orig {
                        accept = false;
                        break;
                    }
                }
            }
        }
        if accept {
            kept_cells.push(cell_pos);
        }
    }

    if kept_cells.is_empty() {
        return Err("direct edit left no valid solid cell".into());
    }
    let mut combined = kept_cells.remove(0);
    let need_unify = !kept_cells.is_empty();
    for c in kept_cells {
        combined = fuse(&combined, &c)?;
    }
    if need_unify {
        if let Ok(u) = unify(&combined) {
            combined = u;
        }
    }
    Ok(ensure_positive_solid(combined))
}

fn edit_faces(
    solid: &Shape,
    to_delete: &[Face],
    moves: &[(Face, f64)],
) -> Result<Shape, Refusal> {
    let solid = ensure_positive_solid(solid.clone());
    let mut bbox = BndBox::new();
    let _ = brep_bnd_lib::add(&solid, &mut bbox, false);
    let max_shift = moves
        .iter()
        .map(|(_, d)| d.abs())
        .fold(0.0_f64, f64::max);

    let orig_faces = all_faces(&solid);
    let mut face_surfs: Vec<Option<(HSurface, f64)>> = Vec::with_capacity(orig_faces.len());
    let mut face_edges: Vec<Vec<Shape>> = Vec::with_capacity(orig_faces.len());
    let mut is_deleted: Vec<bool> = Vec::with_capacity(orig_faces.len());

    for f in &orig_faces {
        is_deleted.push(to_delete.iter().any(|d| d.as_shape().is_same(f.as_shape())));
        let orient_sign = if f.orientation() == Orientation::Reversed {
            -1.0
        } else {
            1.0
        };
        let s = bt::surface_transformed(f)?.map(|surf| (surf, orient_sign));
        face_surfs.push(s);
        let mut es = Vec::new();
        let mut exp = Explorer::find(f.as_shape(), ShapeEnum::Edge);
        while exp.more() {
            es.push(exp.current().clone());
            exp.next();
        }
        face_edges.push(es);
    }

    // Propagate deletion across split seam/sliver faces that share an edge with a deleted
    // face and lie on the exact same coincident oriented analytic surface (e.g. multi-patch
    // torus rounds created by MakeFillet across turned surface seams).
    loop {
        let mut changed = false;
        for i in 0..orig_faces.len() {
            if !is_deleted[i] {
                continue;
            }
            let Some((ref si, sgn_i)) = face_surfs[i] else {
                continue;
            };
            for j in 0..orig_faces.len() {
                if is_deleted[j] {
                    continue;
                }
                let Some((ref sj, sgn_j)) = face_surfs[j] else {
                    continue;
                };
                if !surfaces_coincident(si.as_ref(), sgn_i, sj.as_ref(), sgn_j) {
                    continue;
                }
                let shares_edge = face_edges[i]
                    .iter()
                    .any(|ei| face_edges[j].iter().any(|ej| ei.is_same(ej)));
                if shares_edge {
                    is_deleted[j] = true;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut targets: Vec<(HSurface, f64, f64)> = Vec::new();
    for (fi, f) in orig_faces.iter().enumerate() {
        if is_deleted[fi] {
            continue;
        }
        let Some((surf, orient_sign)) = face_surfs[fi].clone() else {
            continue;
        };
        let shift = moves
            .iter()
            .find(|(mf, _)| mf.as_shape().is_same(f.as_shape()))
            .map(|(_, d)| *d)
            .unwrap_or(0.0);
        let final_surf = if shift.abs() > 1e-12 {
            let (os, st) = brep_offset::surface(&surf, orient_sign * shift, false)?;
            if matches!(st, OffsetStatus::Degenerated | OffsetStatus::Reversed) {
                continue;
            }
            os
        } else {
            surf
        };
        if !targets.iter().any(|(es, esign, _)| {
            surfaces_coincident(es.as_ref(), *esign, final_surf.as_ref(), orient_sign)
        }) {
            targets.push((final_surf, orient_sign, shift));
        }
    }

    if targets.is_empty() {
        return Err("no remaining faces after edit".into());
    }

    // Single closed sphere remaining (e.g., ball_flat_deleted).
    if targets.len() == 1 {
        if let Surface::Sphere(sph) = unwrap_surface(targets[0].0.as_ref()) {
            return sphere(*sph.location(), sph.radius());
        }
    }

    let mut gf = BopBuilder::new();
    for (surf, _, _) in &targets {
        let Some(ef) = make_enlarged_face(surf, &bbox, max_shift, TOL) else {
            return Err("could not enlarge kept surface".into());
        };
        gf.add_argument(ef.as_shape().clone());
    }
    gf.perform();
    if gf.has_errors() || gf.shape().is_null() {
        return Err("BOP General Fuse failed while healing edited solid".into());
    }

    let mut split_faces: Vec<Shape> = Vec::new();
    let mut exp = Explorer::find(gf.shape(), ShapeEnum::Face);
    while exp.more() {
        split_faces.push(exp.current().clone());
        exp.next();
    }
    if split_faces.is_empty() {
        return Err("BOP General Fuse produced no faces".into());
    }
    select_and_fuse_cells(&solid, split_faces, &targets)
}

fn delete_faces(solid: &Shape, to_delete: &[Face]) -> Result<Shape, Refusal> {
    edit_faces(solid, to_delete, &[])
}

fn move_faces(solid: &Shape, moves: &[(Face, f64)]) -> Result<Shape, Refusal> {
    edit_faces(solid, &[], moves)
}

fn cyl_z(base: (f64, f64, f64), r: f64, h: f64) -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_dir(Pnt::new(base.0, base.1, base.2), Dir::DZ),
        r,
        h,
    )
}

fn frustum_z(base: (f64, f64, f64), r1: f64, r2: f64, h: f64) -> Result<Shape, Refusal> {
    cone(
        Ax2::from_pnt_dir(Pnt::new(base.0, base.1, base.2), Dir::DZ),
        r1,
        r2,
        h,
    )
}

fn drilled(solid: &Shape, x: f64, y: f64, r: f64, z0: f64, z1: f64) -> Result<Shape, Refusal> {
    let cutter = cyl_z((x, y, z0), r, z1 - z0)?;
    cut(solid, &cutter)
}

fn edges_where<F: Fn(Pnt) -> bool>(solid: &Shape, pred: F) -> Vec<Edge> {
    all_edges(solid)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(&pred))
        .collect()
}

fn on_circle(center: (f64, f64, f64), radius: f64) -> impl Fn(Pnt) -> bool {
    move |q: Pnt| {
        let from_axis = (q.x() - center.0).hypot(q.y() - center.1);
        (q.z() - center.2).abs() < 1e-5 && (from_axis - radius).abs() < 1e-5
    }
}

fn middle_at(p: (f64, f64, f64)) -> impl Fn(Pnt) -> bool {
    let target = Pnt::new(p.0, p.1, p.2);
    move |m: Pnt| m.distance(&target) < 1e-5
}

#[allow(dead_code)]
enum MeridianSeg {
    Line((f64, f64), (f64, f64)),
    Arc {
        center: (f64, f64),
        radius: f64,
        start: (f64, f64),
        end: (f64, f64),
        ccw: bool,
    },
}

#[allow(dead_code)]
fn meridian_face(segs: &[MeridianSeg]) -> Result<Face, Refusal> {
    let mut edges: Vec<Edge> = Vec::with_capacity(segs.len());
    let dir_neg_y = Dir::new(0.0, -1.0, 0.0)?;
    let dir_pos_y = Dir::new(0.0, 1.0, 0.0)?;
    for seg in segs {
        match *seg {
            MeridianSeg::Line((r0, z0), (r1, z1)) => {
                let me = MakeEdge::from_points(&Pnt::new(r0, 0.0, z0), &Pnt::new(r1, 0.0, z1))?;
                edges.push(me.edge()?.clone());
            }
            MeridianSeg::Arc {
                center: (rc, zc),
                radius,
                start: (r0, z0),
                end: (r1, z1),
                ccw,
            } => {
                let (ax, t0, mut t1) = if ccw {
                    // Normal -Y, X = +X => Y = (-Y) x (+X) = +Z; increasing t is CCW in (r, z).
                    let ax = Ax2::new(Pnt::new(rc, 0.0, zc), dir_neg_y, Dir::DX)?;
                    let a0 = (z0 - zc).atan2(r0 - rc).rem_euclid(TAU);
                    let a1 = (z1 - zc).atan2(r1 - rc).rem_euclid(TAU);
                    (ax, a0, a1)
                } else {
                    // Normal +Y, X = +X => Y = (+Y) x (+X) = -Z; increasing t is CW in (r, z).
                    let ax = Ax2::new(Pnt::new(rc, 0.0, zc), dir_pos_y, Dir::DX)?;
                    let a0 = (-(z0 - zc)).atan2(r0 - rc).rem_euclid(TAU);
                    let a1 = (-(z1 - zc)).atan2(r1 - rc).rem_euclid(TAU);
                    (ax, a0, a1)
                };
                if t1 <= t0 + 1e-12 {
                    t1 += TAU;
                }
                let circ = Arc::new(Curve::Circle(Circle::new(ax, radius)?));
                let me = MakeEdge::curve_params(&circ, t0, t1)?;
                edges.push(me.edge()?.clone());
            }
        }
    }
    let mw = MakeWire::from_edges(&edges)?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        dir_neg_y,
        Dir::DX,
    )?)));
    let mf = MakeFace::surface_wire(&pl, mw.wire()?, true)?;
    Ok(mf.face_result()?.clone())
}

#[allow(dead_code)]
fn revolve_meridian(segs: &[MeridianSeg], angle: f64) -> Result<Shape, Refusal> {
    let f = meridian_face(segs)?;
    let s = revolve(f.as_shape(), Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), angle)?;
    Ok(ensure_positive_solid(s))
}
