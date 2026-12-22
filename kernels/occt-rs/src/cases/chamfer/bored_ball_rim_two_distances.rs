use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::{Curve, Surface};
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Face, Shape};

const TOLERANCE: f64 = 1e-6;

fn edge_through(solid: &Shape, point: Pnt) -> Result<Edge, Refusal> {
    let mut found = Vec::new();
    for edge in all_edges(solid) {
        let (Some(c), _, _) = bt::curve_transformed(&edge)? else {
            continue;
        };
        let mut cur = c.as_ref();
        while let Curve::Trimmed(t) = cur {
            cur = t.basis_curve().as_ref();
        }
        if let Curve::Circle(circ) = cur {
            let loc = circ.location();
            let dir = circ.axis().direction();
            let dx = point.x() - loc.x();
            let dy = point.y() - loc.y();
            let dz = point.z() - loc.z();
            let d_plane = (dx * dir.x() + dy * dir.y() + dz * dir.z()).abs();
            let r_pt = (dx * dx + dy * dy + dz * dz).sqrt();
            if d_plane < TOLERANCE && (r_pt - circ.radius()).abs() < TOLERANCE {
                found.push(edge);
            }
        }
    }
    if found.len() != 1 {
        return Err(Refusal(format!("{} edges through point", found.len())));
    }
    Ok(found.into_iter().next().unwrap())
}

fn faces_of(solid: &Shape, edge: &Edge) -> Vec<Face> {
    all_faces(solid)
        .into_iter()
        .filter(|f| {
            all_edges(f.as_shape())
                .iter()
                .any(|e| e.as_shape().is_same(edge.as_shape()))
        })
        .collect()
}

fn is_ball_about(face: &Face, centre: Pnt) -> Result<bool, Refusal> {
    if let Some(s) = bt::surface_transformed(face)? {
        if let Surface::Sphere(sp) = s.as_ref() {
            return Ok(sp.location().distance(&centre) < TOLERANCE);
        }
    }
    Ok(false)
}

fn chamfered_two_dist(
    solid: &Shape,
    point: Pnt,
    first: impl Fn(&Face) -> Result<bool, Refusal>,
    d_first: f64,
    d_other: f64,
    what: &str,
) -> Result<Shape, Refusal> {
    let edge = edge_through(solid, point)?;
    let mut matched = Vec::new();
    for f in faces_of(solid, &edge) {
        if first(&f)? {
            matched.push(f);
        }
    }
    if matched.len() != 1 {
        return Err(Refusal(format!(
            "{} faces of edge matched for {what}",
            matched.len()
        )));
    }
    let mut chamfer = MakeChamfer::new(solid.clone());
    chamfer.add_two_dist(d_first, d_other, &edge, &matched[0]);
    chamfer.build();
    if !chamfer.is_done() {
        return Err(Refusal(format!("MakeChamfer could not chamfer {what}")));
    }
    Ok(chamfer.shape()?.clone())
}


pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?;
    let bore = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -10.0), gp::DZ), 2.0, 20.0)?;
    let bored = cut(&ball, &bore)?;
    chamfered_two_dist(
        &bored,
        Pnt::new(0.0, -2.0, 21.0_f64.sqrt()),
        |f| Ok(!is_ball_about(f, Pnt::new(0.0, 0.0, 0.0))?),
        2.0,
        1.0,
        "the bored ball's upper rim",
    )
}
