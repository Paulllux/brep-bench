include!("_common/direct_edit.rs");

fn delete_top_round_keeping_base_round(solid: &Shape, top_round: &Face) -> Result<Shape, Refusal> {
    let solid = ensure_positive_solid(solid.clone());
    let mut bbox = BndBox::new();
    let _ = brep_bnd_lib::add(&solid, &mut bbox, false);

    let mut del_edges: Vec<Edge> = Vec::new();
    let mut exp_de = Explorer::find(top_round.as_shape(), ShapeEnum::Edge);
    while exp_de.more() {
        if let Ok(e) = Edge::try_from(exp_de.current().clone()) {
            del_edges.push(e);
        }
        exp_de.next();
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
        if f.as_shape().is_same(top_round.as_shape()) {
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
            // Untouched base plane and untouched bottom rim round: keep exact.
            gf.add_argument(f.as_shape().clone());
            continue;
        }

        let built_face = match unwrap_surface(surf.as_ref()) {
            Surface::Cone(cone) => {
                // Extend ONLY the top end of the cone past z = 6 while keeping its bottom
                // tangency circle with the kept bottom round untouched.
                let (u1, _u2, v1, v2) = get_face_uv_bounds(&f);
                let p1 = surf.d0(u1, v1)?;
                let p2 = surf.d0(u1, v2)?;
                let a = cone.semi_angle();
                let v_apex = if a.sin().abs() > 1e-9 {
                    Some(-cone.ref_radius() / a.sin())
                } else {
                    None
                };
                let (mut ev1, mut ev2) = (v1, v2);
                if p2.z() >= p1.z() {
                    ev2 += 4.0;
                    if let Some(va) = v_apex {
                        if a.sin() < 0.0 {
                            ev2 = ev2.min(va);
                        }
                    }
                } else {
                    ev1 -= 4.0;
                    if let Some(va) = v_apex {
                        if a.sin() > 0.0 {
                            ev1 = ev1.max(va);
                        }
                    }
                }
                MakeFace::surface_bounds(&surf, 0.0, TAU, ev1, ev2, TOL)
                    .ok()
                    .and_then(|mf| mf.face_result().ok().cloned())
            }
            _ => make_enlarged_face(&surf, &bbox, 2.0, TOL),
        };
        let Some(ef) = built_face else {
            return Err("could not extend kept face of rounded frustum".into());
        };
        gf.add_argument(ef.as_shape().clone());
    }

    gf.perform();
    if gf.has_errors() || gf.shape().is_null() {
        return Err("BOP General Fuse failed on rounded frustum top round deletion".into());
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
    let solid = frustum_z((0.0, 0.0, 0.0), 6.0, 3.0, 6.0)?;
    let mut rims = edges_where(&solid, on_circle((0.0, 0.0, 6.0), 3.0));
    rims.extend(edges_where(&solid, on_circle((0.0, 0.0, 0.0), 6.0)));
    let solid = fillet_edges(&solid, &rims, 1.5)?;
    let top_round = nearest_face(&solid, Pnt::new(0.0, -2.861545685053858, 5.77597621252806))?;
    delete_top_round_keeping_base_round(&solid, &top_round)
}
