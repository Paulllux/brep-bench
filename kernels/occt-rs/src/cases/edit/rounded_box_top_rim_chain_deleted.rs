include!("_common/direct_edit.rs");

fn delete_top_rim_preserving_tangents(solid: &Shape, to_delete: &[Face]) -> Result<Shape, Refusal> {
    let solid = ensure_positive_solid(solid.clone());
    let mut bbox = BndBox::new();
    let _ = brep_bnd_lib::add(&solid, &mut bbox, false);

    // Collect edges belonging to the deleted top-rim chain so untouched faces stay exact
    // and vertical walls/corner cylinders extend ONLY upward past the top plane (keeping
    // their tangential vertical seams exact).
    let mut del_edges: Vec<Edge> = Vec::new();
    for df in to_delete {
        let mut exp = Explorer::find(df.as_shape(), ShapeEnum::Edge);
        while exp.more() {
            if let Ok(e) = Edge::try_from(exp.current().clone()) {
                del_edges.push(e);
            }
            exp.next();
        }
    }

    let touches_deleted = |f: &Face| -> bool {
        let mut exp = Explorer::find(f.as_shape(), ShapeEnum::Edge);
        while exp.more() {
            let cur = exp.current();
            if del_edges.iter().any(|de| de.as_shape().is_same(cur)) {
                return true;
            }
            exp.next();
        }
        false
    };

    let mut targets: Vec<(HSurface, f64, f64)> = Vec::new();
    let mut gf = BopBuilder::new();
    for f in all_faces(&solid) {
        if to_delete.iter().any(|d| d.as_shape().is_same(f.as_shape())) {
            continue;
        }
        let Some(surf) = bt::surface_transformed(&f)? else {
            continue;
        };
        let orient_sign = if f.orientation() == Orientation::Reversed {
            -1.0
        } else {
            1.0
        };
        targets.push((surf.clone(), orient_sign, 0.0));

        if !touches_deleted(&f) {
            // Untouched bottom plane: pass as-is.
            gf.add_argument(f.as_shape().clone());
            continue;
        }

        let (u1, u2, v1, v2) = get_face_uv_bounds(&f);
        let built_face = match unwrap_surface(surf.as_ref()) {
            Surface::Plane(pl) => {
                let n = Vec3::from_dir(pl.position().direction());
                if n.z().abs() > 0.9 {
                    // Horizontal top plane: enlarge fully across the box footprint.
                    make_enlarged_face(&surf, &bbox, 2.0, TOL)
                } else {
                    // Vertical side plane tangent to corner cylinders: extend ONLY upward (+z).
                    let ux = Vec3::from_dir(pl.position().x_direction());
                    let vy = Vec3::from_dir(pl.position().y_direction());
                    let (mut eu1, mut eu2, mut ev1, mut ev2) = (u1, u2, v1, v2);
                    if ux.z().abs() > 0.9 {
                        if ux.z() > 0.0 {
                            eu2 += 3.0;
                        } else {
                            eu1 -= 3.0;
                        }
                        MakeFace::surface_bounds(&surf, eu1, eu2, ev1, ev2, TOL)
                            .ok()
                            .and_then(|mf| mf.face_result().ok().cloned())
                    } else if vy.z().abs() > 0.9 {
                        if vy.z() > 0.0 {
                            ev2 += 3.0;
                        } else {
                            ev1 -= 3.0;
                        }
                        MakeFace::surface_bounds(&surf, eu1, eu2, ev1, ev2, TOL)
                            .ok()
                            .and_then(|mf| mf.face_result().ok().cloned())
                    } else {
                        make_enlarged_face(&surf, &bbox, 2.0, TOL)
                    }
                }
            }
            Surface::Cylinder(cyl) => {
                // Vertical quarter-cylinder: preserve exact [u1, u2] and extend ONLY upward (+z).
                let az = Vec3::from_dir(cyl.position().direction());
                let (ev1, ev2) = if az.z() > 0.0 {
                    (v1, v2 + 3.0)
                } else {
                    (v1 - 3.0, v2)
                };
                MakeFace::surface_bounds(&surf, u1, u2, ev1, ev2, TOL)
                    .ok()
                    .and_then(|mf| mf.face_result().ok().cloned())
            }
            _ => make_enlarged_face(&surf, &bbox, 2.0, TOL),
        };
        let Some(ef) = built_face else {
            return Err("could not extend kept face of rounded box".into());
        };
        gf.add_argument(ef.as_shape().clone());
    }

    gf.perform();
    if gf.has_errors() || gf.shape().is_null() {
        return Err("BOP General Fuse failed on rounded box top rim deletion".into());
    }
    let mut split_faces: Vec<Shape> = Vec::new();
    let mut exp = Explorer::find(gf.shape(), ShapeEnum::Face);
    while exp.more() {
        split_faces.push(exp.current().clone());
        exp.next();
    }
    select_and_fuse_cells(&solid, split_faces, &targets)
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 12.0, 8.0))?;
    let upright = edges_where(&solid, |m| (m.z() - 4.0).abs() < 1e-5);
    let solid = fillet_edges(&solid, &upright, 3.0)?;
    let top_rim = edges_where(&solid, |m| (m.z() - 8.0).abs() < 1e-5);
    let solid = fillet_edges(&solid, &top_rim, 1.0)?;

    let q = 0.5_f64.sqrt();
    let (s, a) = (q, 1.0 - q);
    let corner = |cx: f64, cy: f64, dx: f64, dy: f64| {
        Pnt::new(cx + dx * (2.0 + s), cy + dy * (2.0 + s), 7.0 + s)
    };
    let points = [
        Pnt::new(10.0, a, 7.0 + s),
        Pnt::new(10.0, 12.0 - a, 7.0 + s),
        Pnt::new(a, 6.0, 7.0 + s),
        Pnt::new(20.0 - a, 6.0, 7.0 + s),
        corner(3.0, 3.0, -q, -q),
        corner(17.0, 3.0, q, -q),
        corner(17.0, 9.0, q, q),
        corner(3.0, 9.0, -q, q),
    ];
    let mut chain = Vec::new();
    for p in points {
        let f = nearest_face(&solid, p)?;
        if !chain.iter().any(|g: &Face| g.as_shape().is_same(f.as_shape())) {
            chain.push(f);
        }
    }
    delete_top_rim_preserving_tangents(&solid, &chain)
}
