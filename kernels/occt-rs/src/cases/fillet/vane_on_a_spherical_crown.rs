use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{gp, Ax2, Dir, Pnt, Vec3};
use occt_topo::{Edge, Shape};
use std::f64::consts::PI;
use std::sync::Arc;

const RADIUS: f64 = 100.0;
const RIM: f64 = 3.0;
const SPHERE: f64 = 800.0;
const HALF: f64 = 2.0;
const END_A: f64 = 22.0;
const END_B: f64 = 88.0;
const BOTTOM: f64 = 1.0;
const TOP: f64 = 31.0;
const ROUND: f64 = 2.0;
const TOLERANCE: f64 = 1e-6;

fn seg(a: Pnt, b: Pnt) -> Result<Edge, Refusal> {
    Ok(MakeEdge::from_points(&a, &b)?.edge()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let centre = RIM - (SPHERE * SPHERE - RADIUS * RADIUS).sqrt();
    let peak = centre + SPHERE;

    // Disc half-section in xz plane: normal -Y, x-dir +X => y-dir = +Z.
    let crown_ax = Ax2::new(Pnt::new(0.0, 0.0, centre), Dir::new(0.0, -1.0, 0.0)?, gp::DX)?;
    let crown_circ = Arc::new(Curve::Circle(Circle::new(crown_ax, SPHERE)?));
    let t_rim = (RIM - centre).atan2(RADIUS);
    let crown_arc = MakeEdge::curve_params(&crown_circ, t_rim, 0.5 * PI)?.edge()?.clone();
    let disc_wire = MakeWire::from_edges(&[
        seg(Pnt::new(0.0, 0.0, 0.0), Pnt::new(RADIUS, 0.0, 0.0))?,
        seg(Pnt::new(RADIUS, 0.0, 0.0), Pnt::new(RADIUS, 0.0, RIM))?,
        crown_arc,
        seg(Pnt::new(0.0, 0.0, peak), Pnt::new(0.0, 0.0, 0.0))?,
    ])?
    .wire()?
    .clone();
    let xz_plane = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DY)));
    let disc_face = MakeFace::surface_wire(&xz_plane, &disc_wire, true)?.face_result()?.clone();
    let disc = revolve(disc_face.as_shape(), gp::OZ, 2.0 * PI)?;

    // Obround vane at z = BOTTOM extruded to TOP
    let c_right = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_dir(Pnt::new(END_B, 0.0, BOTTOM), gp::DZ),
        HALF,
    )?));
    let c_left = Arc::new(Curve::Circle(Circle::new(
        Ax2::from_pnt_dir(Pnt::new(END_A, 0.0, BOTTOM), gp::DZ),
        HALF,
    )?));
    let foot_wire = MakeWire::from_edges(&[
        seg(Pnt::new(END_A, -HALF, BOTTOM), Pnt::new(END_B, -HALF, BOTTOM))?,
        MakeEdge::curve_params(&c_right, -0.5 * PI, 0.5 * PI)?.edge()?.clone(),
        seg(Pnt::new(END_B, HALF, BOTTOM), Pnt::new(END_A, HALF, BOTTOM))?,
        MakeEdge::curve_params(&c_left, 0.5 * PI, 1.5 * PI)?.edge()?.clone(),
    ])?
    .wire()?
    .clone();
    let xy_plane = Arc::new(Surface::Plane(Plane::from_pnt_dir(
        Pnt::new(0.0, 0.0, BOTTOM),
        gp::DZ,
    )));
    let foot_face = MakeFace::surface_wire(&xy_plane, &foot_wire, true)?.face_result()?.clone();
    let vane = extrude(foot_face.as_shape(), Vec3::new(0.0, 0.0, TOP - BOTTOM))?;

    let body = fuse(&disc, &vane)?;
    let sphere_center = Pnt::new(0.0, 0.0, centre);
    let picked: Vec<_> = all_edges(&body)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                let on_sphere = (sphere_center.distance(&p) - SPHERE).abs() < TOLERANCE;
                let along = p.x().clamp(END_A, END_B);
                let on_vane = (((p.x() - along).powi(2) + p.y().powi(2)).sqrt() - HALF).abs() < TOLERANCE;
                on_sphere && on_vane
            })
        })
        .collect();
    if picked.is_empty() {
        return Err("no edges found where vane meets crown".into());
    }
    fillet_edges(&body, &picked, ROUND)
}
