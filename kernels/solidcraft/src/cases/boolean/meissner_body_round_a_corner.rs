//! The Meissner body of width 10: the Reuleaux tetrahedron (four balls of radius 10 about A, B, C
//! and D in common) with its three edges at A rounded. Each rounded edge XY: the dihedral wedge about the line XY opposite the edge ZW (a triangle
//! sketched square to XY and padded along it), less the lemon turned about XY (the arc of radius
//! 10 whose centre is 5√3 across XY from its midpoint, closed along XY, revolved a whole turn),
//! is cut from the Reuleaux tetrahedron.
use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::TAU;

/// The Reuleaux tetrahedron's vertices A, B, C, D.
pub fn vertices() -> [Vec3; 4] {
    let s3 = 3f64.sqrt();
    [
        v3(0.0, 0.0, 0.0),
        v3(10.0, 0.0, 0.0),
        v3(5.0, 5.0 * s3, 0.0),
        v3(5.0, 5.0 * s3 / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()),
    ]
}

fn bad(what: &str) -> KernelError {
    KernelError::Invalid(what.into())
}

/// The Reuleaux tetrahedron with the edges `edges` (pairs of vertex indices) rounded as Meissner's.
pub fn meissner(edges: &[(usize, usize)]) -> R<Body> {
    let p = vertices();
    let mut solid = solidcraft_kernel::sphere(p[0], 10.0)?;
    for &c in &p[1..] {
        solid = common(&solid, &solidcraft_kernel::sphere(c, 10.0)?)?;
    }
    for &(i, j) in edges {
        let (x, y) = (p[i], p[j]);
        let others: Vec<Vec3> = (0..4).filter(|&k| k != i && k != j).map(|k| p[k]).collect();
        let (z, w) = (others[0], others[1]);
        let u = (y - x).normalized().ok_or_else(|| bad("edge"))?;
        let mid = (x + y) * 0.5;
        let half = (y - x).len() * 0.5;
        // the directions from the line XY towards Z and W, square to it
        let across = |q: Vec3| (q - x) - u * (q - x).dot(u);
        let zd = across(z).normalized().ok_or_else(|| bad("Z on XY"))?;
        let wd = across(w).normalized().ok_or_else(|| bad("W on XY"))?;
        // the lemon: in the plane through XY towards Z, the arc of radius 10 about the point 5√3
        // below XY's midpoint, from Y over to X, closed along XY, turned about XY
        let h = 5.0 * 3f64.sqrt();
        let start = h.atan2(half);
        let arc = Seg2::Arc { center: v2(0.0, -h), radius: 10.0, start, sweep: std::f64::consts::PI - 2.0 * start };
        let chord = Seg2::Line { a: v2(-half, 0.0), b: v2(half, 0.0) };
        let section = Region2 { outer: Loop2 { segs: vec![chord, arc] }, holes: vec![] };
        let lemon_plane = Plane { origin: mid, x: u, y: zd };
        let lemon = one(solidcraft_kernel::revolve(&lemon_plane, &[section], Vec2::ZERO, Vec2::X, TAU)?)?;
        // the wedge about XY opposite ZW: a triangle in the plane square to XY, padded along XY
        let ny = u.cross(zd);
        let wedge_plane = Plane { origin: mid, x: zd, y: ny };
        let (wx, wy) = (wd.dot(zd), wd.dot(ny));
        let l = 30.0;
        let mut tri = vec![(0.0, 0.0), (-l, 0.0), (-l * wx, -l * wy)];
        if wy < 0.0 {
            tri.reverse();
        }
        let wedge = extrude(&wedge_plane, polygon(&tri), -half - 3.0, half + 3.0)?;
        solid = cut(&solid, &cut(&wedge, &lemon)?)?;
    }
    Ok(solid)
}

pub fn build() -> R<Body> {
    meissner(&[(0, 1), (0, 2), (0, 3)])
}
