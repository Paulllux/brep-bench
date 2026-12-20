//! The Reuleaux tetrahedron of side 10 and the Meissner bodies made from it: the tetrahedron's
//! corners, the solid common to the four balls of radius 10 about them, and that solid with three
//! of its edges rounded, each by its lemon within its wedge.
use crate::sketch::polygon;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{hull, prism, revolve, sphere, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{add, cross, distance, dot, scale, sub, unit};

/// The tetrahedron's side, and each ball's radius: the bodies' width.
pub const SIDE: f64 = 10.;

/// The regular tetrahedron's corners A, B, C and D.
pub fn corners() -> [V; 4] {
    let (s, r3) = (SIDE, 3f64.sqrt());
    let top = s * (2f64 / 3.).sqrt();
    [[0., 0., 0.], [s, 0., 0.], [s / 2., s * r3 / 2., 0.], [s / 2., s * r3 / 6., top]]
}

/// The Reuleaux tetrahedron: each ball taken in common with what the ones before it left.
pub fn reuleaux() -> Result<Brep, String> {
    let c = corners();
    let mut body = sphere(c[0], [0., 0., 1.], SIDE)?;
    for &p in &c[1..] {
        body = combined(&body, &sphere(p, [0., 0., 1.], SIDE)?, Op::Common, 0.)?;
    }
    Ok(body)
}

/// The Reuleaux tetrahedron with the edges joining the corners `edges` names rounded: within each
/// edge's wedge the solid is cut away, and the lemon's piece there put back.
pub fn meissner(edges: &[[usize; 2]]) -> Result<Brep, String> {
    let c = corners();
    let mut body = reuleaux()?;
    // every wedge cut away first, then the lemons' pieces put back: a lemon put back before the
    // next wedge is cut would leave that cut to cross it where it nearly touches the next lemon
    let mut lemons = Vec::new();
    for &[i, j] in edges {
        let (x, y) = (c[i], c[j]);
        let [z, w] = across([i, j]).map(|k| c[k]);
        let wedge = wedge(x, y, z, w)?;
        lemons.push(combined(&lemon_of(x, y, z, SIDE)?, &wedge, Op::Common, 0.)?);
        body = combined(&body, &wedge, Op::Cut, 0.)?;
    }
    for lemon in &lemons {
        body = combined(&body, lemon, Op::Union, 0.)?;
    }
    Ok(body)
}

/// The lemon of radius `r` about the line XY, about the circle through Z about it (radius 5√3): the
/// region between the line and the arc of radius `r` about the circle's point on Z's side, bulging
/// away from it, turned about the line — the points within `r` of every point of the circle. Of
/// radius 10, it runs from X to Y.
fn lemon_of(x: V, y: V, z: V, r: f64) -> Result<Brep, String> {
    let along = unit(sub(y, x));
    let mid = scale(add(x, y), 0.5);
    // toward Z, square to XY: the arc's centre lies there, the arc bulges the other way
    let toward = unit(sub(sub(z, mid), scale(along, dot(sub(z, mid), along))));
    let h = (SIDE * SIDE - distance(x, mid).powi(2)).sqrt();
    let centre = add(mid, scale(toward, h));
    // the arc's ends on the line, `reach` either side of the middle
    let reach = (r * r - h * h).sqrt();
    let (a, b) = if r == SIDE { (x, y) }
        else { (sub(mid, scale(along, reach)), add(mid, scale(along, reach))) };
    // the arc from end to end, about the centre, in the plane of XY and Z
    let normal = unit(cross(along, toward));
    let frame = Frame::new(centre, normal, scale(toward, -1.));
    let half = if r == SIDE { (distance(x, mid) / SIDE).asin() } else { (reach / r).asin() };
    let arc = ProfileEdge::Arc { frame, r, span: Some([-half, half]) };
    let section = Profile { origin: a, normal, loops: vec![vec![ProfileEdge::Line { a, b }, arc]],
        names: Vec::new() };
    Ok(revolve(&section, a, along, std::f64::consts::TAU)?)
}

/// The wedge about the line XY opposite the edge ZW, as far out as the tetrahedron reaches: what
/// lies past the plane XYZ from W and past the plane XYW from Z. A prism along XY whose section is
/// the wedge's angle out to 3 sides from the line, from a side before X to a side past Y.
fn wedge(x: V, y: V, z: V, w: V) -> Result<Brep, String> {
    let along = unit(sub(y, x));
    let square = |p: V| unit(sub(sub(p, x), scale(along, dot(sub(p, x), along))));
    // the wedge's two faces run from the line away from W in the plane XYZ, and from Z in XYW
    let (u, v) = (square(z), square(w));
    let far = 3. * SIDE;
    let start = sub(x, scale(along, SIDE));
    let section = polygon(&[start, add(start, scale(u, -far)), add(start, scale(v, -far))]);
    // the prism's sides are planes through the line: those of the faces XYZ and XYW
    let length = 3. * SIDE;
    let up = if dot(section.normal, along) > 0. { [0., length] } else { [-length, 0.] };
    Ok(prism(&section, up[0], up[1])?)
}

/// The six edges, each by its corners, and each corner by the others.
fn edges() -> Vec<[usize; 2]> {
    (0..4).flat_map(|i| (i + 1..4).map(move |j| [i, j])).collect()
}

/// The two corners an edge's arc turns about: the line through them is its axis.
fn across([i, j]: [usize; 2]) -> [usize; 2] {
    let o: Vec<usize> = (0..4).filter(|&k| k != i && k != j).collect();
    [o[0], o[1]]
}

/// The Reuleaux tetrahedron grown by `d`, built from the pieces its boundary is made of: the
/// solid common to the four balls of radius 10 + d, less the wedge each edge's normals sweep and
/// the cone each corner's sweep, each given back as far as `d` from the edge or the corner — a
/// piece of the tube of radius `d` about the edge's arc, and of the ball of radius `d` about the
/// corner.
pub fn reuleaux_grown(d: f64) -> Result<Brep, String> {
    let c = corners();
    let mut body = sphere(c[0], [0., 0., 1.], SIDE + d)?;
    for &p in &c[1..] {
        body = combined(&body, &sphere(p, [0., 0., 1.], SIDE + d)?, Op::Common, 0.)?;
    }
    let mut fills = Vec::new();
    for e in edges() {
        let [z, w] = across(e).map(|k| c[k]);
        let (wedge, tube) = edge_normals(c[e[0]], c[e[1]], z, w, d)?;
        body = combined(&body, &wedge, Op::Cut, 0.)?;
        fills.push(tube);
    }
    for v in 0..4 {
        let others: Vec<V> = (0..4).filter(|&k| k != v).map(|k| c[k]).collect();
        let (cone, ball) = corner_normals(c[v], &others, d)?;
        body = combined(&body, &cone, Op::Cut, 0.)?;
        fills.push(ball);
    }
    for fill in &fills {
        body = combined(&body, fill, Op::Union, 0.)?;
    }
    Ok(body)
}

/// What the normals along the arc XY sweep, the arc turning about the line ZW between the spheres
/// about Z and W: the wedge between the cone from Z and the cone from W through the arc, out past
/// the grown solid, over the arc's turn; and that wedge's part within `d` of the arc, a piece of
/// the tube about it. Each is a section in the plane of the line ZW and X turned about that line
/// from X to Y: a triangle with its corner at X and its sides along the rays from Z and from W
/// through X, and its sector of the circle of radius `d` about X.
fn edge_normals(x: V, y: V, z: V, w: V, d: f64) -> Result<(Brep, Brep), String> {
    let m = scale(add(z, w), 0.5);
    let axis = unit(cross(sub(x, m), sub(y, m)));
    let turn = dot(unit(sub(x, m)), unit(sub(y, m))).clamp(-1., 1.).acos();
    let (from_z, from_w) = (unit(sub(x, z)), unit(sub(x, w)));
    // out past the grown solid, `d` along a normal and at least a tenth of the side: a reach in the
    // side's measure, so a tool stays the body's size whatever its size
    let far = 3. * d.max(SIDE / 10.);
    let wedge = polygon(&[x, add(x, scale(from_z, far)), add(x, scale(from_w, far))]);
    let normal = unit(cross(from_z, from_w));
    let frame = Frame::new(x, normal, from_z);
    let opening = dot(from_z, from_w).clamp(-1., 1.).acos();
    let sector = Profile { origin: x, normal, loops: vec![vec![
        ProfileEdge::Line { a: x, b: add(x, scale(from_z, d)) },
        ProfileEdge::Arc { frame, r: d, span: Some([0., opening]) },
        ProfileEdge::Line { a: add(x, scale(from_w, d)), b: x },
    ]], names: Vec::new() };
    Ok((revolve(&wedge, m, axis, turn)?, revolve(&sector, m, axis, turn)?))
}

/// What the normals at corner `v` sweep: the cone of the rays from `v` away from each of the other
/// three corners (the solid's faces through `v` lie on the spheres about them), out past the grown
/// solid; and its part within `d` of `v`, a piece of the ball about it.
fn corner_normals(v: V, others: &[V], d: f64) -> Result<(Brep, Brep), String> {
    let away: Vec<V> = others.iter().map(|&o| unit(sub(v, o))).collect();
    let far = 4. * d.max(SIDE / 10.);
    let mut tips = vec![v];
    tips.extend(away.iter().map(|&a| add(v, scale(a, far))));
    let cone = hull(&tips)?;
    // the ball's poles off the cone, so none lies in the face kept
    let ball = sphere(v, unit(sub(away[0], away[1])), d)?;
    Ok((cone.clone(), combined(&ball, &cone, Op::Common, 0.)?))
}

/// The Meissner body with the edges `rounded` rounded, grown by `d`, built from the pieces its
/// boundary is made of: the solid common to the four balls of radius 10 + d with those edges
/// rounded by the lemons of radius 10 + d about the same circles (each face moved out by `d`), less
/// the wedge each sharp edge's normals sweep and the cone each corner's sweep, each given back as
/// far as `d` from the edge or the corner. A corner where one rounded edge ends has the normals of
/// its lemon's tip, the cone of half-angle 60° about the edge's line, within the edge's wedge; one
/// where three end, the cone common to their three.
pub fn meissner_grown(rounded: &[[usize; 2]], d: f64) -> Result<Brep, String> {
    let c = corners();
    let is_rounded = |[i, j]: [usize; 2]| rounded.iter().any(|&e| e == [i, j] || e == [j, i]);
    let mut body = sphere(c[0], [0., 0., 1.], SIDE + d)?;
    for &p in &c[1..] {
        body = combined(&body, &sphere(p, [0., 0., 1.], SIDE + d)?, Op::Common, 0.)?;
    }
    let mut lemons = Vec::new();
    for &[i, j] in rounded {
        let [z, w] = across([i, j]).map(|k| c[k]);
        let wedge = wedge(c[i], c[j], z, w)?;
        lemons.push(combined(&lemon_of(c[i], c[j], z, SIDE + d)?, &wedge, Op::Common, 0.)?);
        body = combined(&body, &wedge, Op::Cut, 0.)?;
    }
    for lemon in &lemons {
        body = combined(&body, lemon, Op::Union, 0.)?;
    }
    let mut fills = Vec::new();
    for e in edges().into_iter().filter(|&e| !is_rounded(e)) {
        let [z, w] = across(e).map(|k| c[k]);
        let (wedge, tube) = edge_normals(c[e[0]], c[e[1]], z, w, d)?;
        body = combined(&body, &wedge, Op::Cut, 0.)?;
        fills.push(tube);
    }
    for v in 0..4 {
        let others: Vec<usize> = (0..4).filter(|&k| k != v).collect();
        let ends: Vec<usize> = others.iter().copied().filter(|&u| is_rounded([v, u])).collect();
        let (cone, ball) = match ends[..] {
            [] => corner_normals(c[v], &others.iter().map(|&k| c[k]).collect::<Vec<_>>(), d)?,
            [u] => {
                let [z, w] = across([v, u]).map(|k| c[k]);
                tip_normals(c[v], c[u], z, w, d)?
            }
            [_, _, _] => tips_normals(c[v], &ends.iter().map(|&k| c[k]).collect::<Vec<_>>(), d)?,
            _ => return Err("a corner where two rounded edges end is not drawn here".into()),
        };
        body = combined(&body, &cone, Op::Cut, 0.)?;
        fills.push(ball);
    }
    for fill in &fills {
        body = combined(&body, fill, Op::Union, 0.)?;
    }
    Ok(body)
}

/// The cone of half-angle 60° with its apex at `v`, about the ray from `v` along `axis` (unit),
/// capped flat `far` along it (a cap of a cone would graze its neighbours), over the turn from the
/// half-plane through `from` (a unit vector square to `axis`) by `turn` about `axis`.
fn cone_of(v: V, axis: V, from: V, turn: f64, far: f64) -> Result<Brep, String> {
    let rim = add(v, add(scale(axis, far), scale(from, far * 3f64.sqrt())));
    let section = polygon(&[v, add(v, scale(axis, far)), rim]);
    Ok(revolve(&section, v, axis, turn)?)
}

/// What the normals at the tip `v` of the lemon about the line from `u` sweep, within the lemon's
/// wedge opposite the edge ZW: the cone of half-angle 60° about the ray from `v` away from `u`,
/// over the wedge's turn; and its part within `d` of `v`, a piece of the ball about it.
fn tip_normals(v: V, u: V, z: V, w: V, d: f64) -> Result<(Brep, Brep), String> {
    let axis = unit(sub(v, u));
    let square = |p: V| unit(sub(sub(p, v), scale(axis, dot(sub(p, v), axis))));
    // the wedge's faces leave the line away from Z and away from W
    let (from, to) = (scale(square(z), -1.), scale(square(w), -1.));
    let turn = dot(from, to).clamp(-1., 1.).acos();
    // the sector from `from` to `to`, turned the way round the axis that runs from one to the other
    let first = if dot(cross(from, to), axis) > 0. { from } else { to };
    let cone = cone_of(v, axis, first, turn, 4. * d.max(SIDE / 10.))?;
    let ball = sphere(v, unit(cross(axis, add(from, to))), d)?;
    Ok((cone.clone(), combined(&ball, &cone, Op::Common, 0.)?))
}

/// What the normals at `v`, the tip of the lemons about the lines to each of `ends`, sweep: the
/// cone common to the three of half-angle 60° about the rays from `v` away from each; and its part
/// within `d` of `v`, a piece of the ball about it.
fn tips_normals(v: V, ends: &[V], d: f64) -> Result<(Brep, Brep), String> {
    let mut cone: Option<Brep> = None;
    let mut middle = [0.; 3];
    let square = |a: V| unit(cross(a, if a[0].abs() < 0.9 { [1., 0., 0.] } else { [0., 1., 0.] }));
    for &u in ends {
        let axis = unit(sub(v, u));
        middle = add(middle, axis);
        let whole = cone_of(v, axis, square(axis), std::f64::consts::TAU, 4. * d.max(SIDE / 10.))?;
        cone = Some(match cone { None => whole, Some(c) => combined(&c, &whole, Op::Common, 0.)? });
    }
    let cone = cone.ok_or("no lemon ends at the corner")?;
    // the ball's poles off the cone
    let ball = sphere(v, square(middle), d)?;
    Ok((cone.clone(), combined(&ball, &cone, Op::Common, 0.)?))
}
