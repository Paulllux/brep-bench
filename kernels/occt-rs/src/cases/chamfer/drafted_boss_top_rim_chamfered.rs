use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_geom::{Circle, ConicalSurface, Curve, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt};
use occt_sewing::Sewing;
use occt_topo::{Edge, Explorer, Face, Shape, ShapeEnum, Shell};
use std::f64::consts::PI;
use std::sync::Arc;

fn rounded_rect_face(cx: f64, cy: f64, r: f64, z: f64) -> Result<Face, Refusal> {
    let p = |x: f64, y: f64| Pnt::new(x, y, z);
    let line = |a: Pnt, b: Pnt| -> Result<Edge, Refusal> {
        Ok(MakeEdge::from_points(&a, &b)?.edge()?.clone())
    };
    let arc = |x: f64, y: f64, a0: f64, a1: f64| -> Result<Edge, Refusal> {
        let c = Arc::new(Curve::Circle(Circle::new(
            Ax2::from_pnt_dir(Pnt::new(x, y, z), gp::DZ),
            r,
        )?));
        Ok(MakeEdge::curve_params(&c, a0, a1)?.edge()?.clone())
    };
    let edges = [
        line(p(-cx, -(cy + r)), p(cx, -(cy + r)))?,
        arc(cx, -cy, -0.5 * PI, 0.0)?,
        line(p(cx + r, -cy), p(cx + r, cy))?,
        arc(cx, cy, 0.0, 0.5 * PI)?,
        line(p(cx, cy + r), p(-cx, cy + r))?,
        arc(-cx, cy, 0.5 * PI, PI)?,
        line(p(-(cx + r), cy), p(-(cx + r), -cy))?,
        arc(-cx, -cy, PI, 1.5 * PI)?,
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, z), gp::DZ)));
    Ok(MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone())
}

fn drafted_rounded_box(
    xh: f64,
    yh: f64,
    z0: f64,
    z1: f64,
    r0: f64,
    draft_deg: f64,
) -> Result<Shape, Refusal> {
    // Positive draft_deg narrows as z rises; negative widens as z rises.
    let cx = xh - r0;
    let cy = yh - r0;
    let semi_angle = -draft_deg.to_radians();
    let dz = z1 - z0;
    let r1 = r0 + dz * semi_angle.tan();
    let v_max = dz / semi_angle.cos();

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    // Bottom and top caps
    sewing.add(rounded_rect_face(cx, cy, r0, z0)?.as_shape())?;
    sewing.add(rounded_rect_face(cx, cy, r1, z1)?.as_shape())?;
    // 4 planar trapezoidal side faces
    let sides = [
        [
            Pnt::new(-cx, -(cy + r0), z0),
            Pnt::new(cx, -(cy + r0), z0),
            Pnt::new(cx, -(cy + r1), z1),
            Pnt::new(-cx, -(cy + r1), z1),
        ],
        [
            Pnt::new(cx + r0, -cy, z0),
            Pnt::new(cx + r0, cy, z0),
            Pnt::new(cx + r1, cy, z1),
            Pnt::new(cx + r1, -cy, z1),
        ],
        [
            Pnt::new(cx, cy + r0, z0),
            Pnt::new(-cx, cy + r0, z0),
            Pnt::new(-cx, cy + r1, z1),
            Pnt::new(cx, cy + r1, z1),
        ],
        [
            Pnt::new(-(cx + r0), cy, z0),
            Pnt::new(-(cx + r0), -cy, z0),
            Pnt::new(-(cx + r1), -cy, z1),
            Pnt::new(-(cx + r1), cy, z1),
        ],
    ];
    for pts in &sides {
        sewing.add(polygon_face(pts)?.as_shape())?;
    }
    // 4 exact quarter-cone corner faces
    let corners = [
        (cx, -cy, 1.5 * PI, 2.0 * PI),
        (cx, cy, 0.0, 0.5 * PI),
        (-cx, cy, 0.5 * PI, PI),
        (-cx, -cy, PI, 1.5 * PI),
    ];
    for &(kx, ky, u0, u1) in &corners {
        let ax3 = Ax3::from_ax2(&Ax2::new(Pnt::new(kx, ky, z0), gp::DZ, gp::DX)?);
        let cone_surf = Arc::new(Surface::Cone(ConicalSurface::new(ax3, semi_angle, r0)?));
        let face = MakeFace::surface_bounds(&cone_surf, u0, u1, 0.0, v_max, 1e-7)?
            .face_result()?
            .clone();
        sewing.add(face.as_shape())?;
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for drafted rounded box".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}

fn boss() -> Result<Shape, Refusal> {
    let stem = drafted_rounded_box(15.0, 10.0, 5.0, 17.0, 5.0, 5.0)?;
    let plate = box_corners(Pnt::new(-30.0, -25.0, 0.0), Pnt::new(30.0, 25.0, 5.0))?;
    let fused = fuse(&plate, &stem)?;
    unify(&fused)
}


pub fn build() -> Result<Shape, Refusal> {
    let solid = boss()?;
    let top: Vec<_> = all_edges(&solid)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|p| (p.z() - 17.0).abs() < 1e-6))
        .collect();
    chamfer_edges(&solid, &top, 1.5)
}
