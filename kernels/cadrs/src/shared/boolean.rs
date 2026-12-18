//! What the cadrs implementations of the boolean cases share, the Meissner bodies
//! (`boolean/meissner-body-*`, `offset/meissner-body-grown`) among them.
use crate::bench::{arc, ball, common, cut, extrude_symmetric, p2, p3, revolve, union_each, P3, V3};
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, Curve2, DefaultKernel, Loop, Plane, Profile};

/// The chain of `boolean/chain-of-three-balls`: balls of radius 5, 4 and 3 about the origin,
/// (7, 0, 0) and (10, 4, 0) (cadrs's sphere primitive), the first two united, then the third
/// with that.
pub fn chain_of_three_balls(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let first = ball(k, p3(0.0, 0.0, 0.0), 5.0)?;
    let middle = ball(k, p3(7.0, 0.0, 0.0), 4.0)?;
    let last = ball(k, p3(10.0, 4.0, 0.0), 3.0)?;
    union_each(k, first, &[middle, last])
}

/// The Reuleaux tetrahedron's vertices.
pub fn vertices() -> [P3; 4] {
    let r3 = 3f64.sqrt();
    [
        P3::new(0.0, 0.0, 0.0),
        P3::new(10.0, 0.0, 0.0),
        P3::new(5.0, 5.0 * r3, 0.0),
        P3::new(5.0, 5.0 * r3 / 3.0, 10.0 * (2.0f64 / 3.0).sqrt()),
    ]
}

/// The Reuleaux tetrahedron: four balls of radius 10, their common part.
pub fn reuleaux(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let v = vertices();
    let mut solid = ball(k, v[0], 10.0)?;
    for &c in &v[1..] {
        let b = ball(k, c, 10.0)?;
        solid = common(k, solid, b)?;
    }
    Ok(solid)
}

/// The unit vector square to the line through `x` along `e`, toward `p`.
fn toward(x: P3, e: V3, p: P3) -> V3 {
    let d = p - x;
    (d - e * d.dot(&e)).normalize()
}

/// The lemon on the edge from `x` to `y` (`z` the vertex its sketch plane is turned toward).
pub fn lemon(k: &mut DefaultKernel, x: P3, y: P3, z: P3) -> Result<BodyId, Refusal> {
    let e = (y - x).normalize();
    let s: f64 = 10.0;
    let h = 5.0 * 3f64.sqrt();
    // Sketch x along XY, sketch y toward Z: X at (0, 0), Y at (10, 0), the arc's centre below.
    let plane = Plane::new(x, e, e.cross(&toward(x, e, z)));
    let half = (s / 2.0 / s).asin().to_degrees(); // 30°: the arc spans 60° about its centre
    let segment = Loop::new(vec![
        arc(p2(s / 2.0, -h), s, 90.0 - half, 2.0 * half),
        Curve2::line(p2(0.0, 0.0), p2(s, 0.0)),
    ]);
    revolve(k, &Profile::of(plane, vec![segment]), Axis::new(x, e), None)
}

/// The wedge about the line XY opposite the edge ZW: beyond plane XYZ from W and beyond plane
/// XYW from Z, as a rhombus 30 on a side extruded 40 both ways from XY's midpoint.
pub fn wedge(k: &mut DefaultKernel, x: P3, y: P3, z: P3, w: P3) -> Result<BodyId, Refusal> {
    let e = (y - x).normalize();
    let mid = x + (y - x) / 2.0;
    let a = -toward(x, e, z);
    let b = -toward(x, e, w);
    let plane = Plane::new(mid, a, e);
    let yd = plane.y_dir().into_inner();
    let (bx, by) = (b.dot(&a), b.dot(&yd));
    let r = 30.0;
    let rhombus = Loop::polygon(&[[0.0, 0.0], [r, 0.0], [r + r * bx, r * by], [r * bx, r * by]]);
    extrude_symmetric(k, &Profile::of(plane, vec![rhombus]), 40.0)
}

/// What is cut from the tetrahedron at edge XY: its wedge less its lemon.
pub fn bite(k: &mut DefaultKernel, x: P3, y: P3, z: P3, w: P3) -> Result<BodyId, Refusal> {
    let wd = wedge(k, x, y, z, w)?;
    let l = lemon(k, x, y, z)?;
    cut(k, wd, l)
}

/// The Reuleaux tetrahedron with the edges `edges` (pairs of vertex indices) rounded.
pub fn meissner(k: &mut DefaultKernel, edges: &[(usize, usize)]) -> Result<BodyId, Refusal> {
    let v = vertices();
    let mut solid = reuleaux(k)?;
    for &(i, j) in edges {
        let others: Vec<usize> = (0..4).filter(|&n| n != i && n != j).collect();
        let t = bite(k, v[i], v[j], v[others[0]], v[others[1]])?;
        solid = cut(k, solid, t)?;
    }
    Ok(solid)
}
