//! The two choices of edges for Meissner rounding share the same lemon tools.
use super::{boolean::cut, p};
use crate::{cases::boolean::reuleaux_tetrahedron, Refusal};
use brep_kernel::{make_arc, make_line, revolve_profile_brep, BrepSolid, NurbsCurve, Vec3};
use std::f64::consts::FRAC_PI_6;

const SIDE: f64 = 10.0;
/// Each row gives the edge XY to round and its opposite edge ZW.
pub const CORNER: [[usize; 4]; 3] = [[0, 1, 2, 3], [0, 2, 1, 3], [0, 3, 1, 2]];

fn corners() -> [Vec3; 4] {
    [
        p(0.0, 0.0, 0.0),
        p(SIDE, 0.0, 0.0),
        p(5.0, 5.0 * 3.0_f64.sqrt(), 0.0),
        p(5.0, 5.0 / 3.0_f64.sqrt(), SIDE * (2.0_f64 / 3.0).sqrt()),
    ]
}

fn turn() -> f64 {
    (1.0_f64 / 3.0).acos()
}

// At the midpoint of XY the outward rays of the wedge point away from Z and W.
// The axis is oriented to turn the first ray onto the second.
fn wedge_axis(x: Vec3, y: Vec3, z: Vec3, w: Vec3) -> Result<Vec3, String> {
    let mid = x.add(y).scale(0.5);
    mid.sub(z).cross(mid.sub(w)).normalized()
}

// A radius-10 circle centred at Z spans 60 degrees from X to Y.
fn meridian(x: Vec3, y: Vec3, z: Vec3) -> Result<NurbsCurve, String> {
    make_arc(
        z,
        x.add(y).scale(0.5).sub(z),
        y.sub(x),
        SIDE,
        -FRAC_PI_6,
        FRAC_PI_6,
    )
}

pub fn rounded(edges: [[usize; 4]; 3]) -> Result<BrepSolid, Refusal> {
    let points = corners();
    let mut body = reuleaux_tetrahedron::build()?;
    for edge in edges {
        let [x, y, z, w] = edge.map(|i| points[i]);
        let mid = x.add(y).scale(0.5);
        let out = mid.sub(z).normalized()?;
        let axis = wedge_axis(x, y, z, w)?;
        // Both end balls confine the solid to the slab between X and Y,
        // strictly inside the outer cylinder of radius 2s. Revolving the
        // region between the arc and that cylinder gives wedge minus lemon.
        let a = x.add(out.scale(2.0 * SIDE));
        let b = y.add(out.scale(2.0 * SIDE));
        let profile = [
            meridian(x, y, z)?,
            make_line(y, b)?,
            make_line(b, a)?,
            make_line(a, x)?,
        ];
        let tool = revolve_profile_brep(&profile, mid, axis, turn())?;
        body = cut(&body, &tool)?;
    }
    Ok(body)
}

/// Surface description of the *input* to the offset. Across from each
/// centre the bounding arcs are the three edges joining the other vertices.
pub fn corner_input() -> Result<BrepSolid, Refusal> {
    use brep_kernel::{
        face_from_surface, face_from_surface_trimmed, make_revolution, make_sphere_surface_framed,
        solid_from_sheets,
    };

    let points = corners();
    let [a, b, c, d] = points;
    let centre = a.add(b).add(c).add(d).scale(0.25);
    let mut faces = Vec::new();
    for [k, i, j, l] in [[0, 1, 2, 3], [1, 0, 2, 3], [2, 0, 1, 3], [3, 0, 1, 2]] {
        let z = points[k];
        let inside = centre.sub(z);
        // Rotate the sphere chart so the triangle fits inside one
        // octant, away from the seam, poles and internal knot lines.
        // The three unit directions from Z have pairwise dot 1/2.
        // Subtracting a sixth of their sum makes them orthogonal.
        let axis = |i: usize| points[i].sub(z).sub(inside.scale(2.0 / 3.0));
        let sphere = make_sphere_surface_framed(z, SIDE, axis(i), Some(axis(j).scale(-1.0)))?;
        let edge = |i: usize, j: usize, l: usize| -> Result<NurbsCurve, String> {
            let [x, y, w] = [points[i], points[j], points[l]];
            if i == 0 || j == 0 {
                // A lemon meets this sphere on its great-circle meridian.
                return meridian(x, y, z);
            }
            // The two radius-s spheres centred at Z and W meet in the
            // circle of radius s sqrt(3)/2 in their midplane.
            let mid = z.add(w).scale(0.5);
            let u = x.sub(mid).normalized()?;
            let t = u.cross(y.sub(mid)).cross(u);
            make_arc(mid, u, t, SIDE * 3.0_f64.sqrt() / 2.0, 0.0, turn())
        };
        let arcs = vec![edge(i, j, l)?, edge(j, l, i)?, edge(l, i, j)?];
        faces.push(face_from_surface_trimmed(&sphere, &[arcs])?);
    }
    for indices in CORNER {
        let [x, y, z, w] = indices.map(|i| points[i]);
        let axis = wedge_axis(x, y, z, w)?;
        let mut arc = meridian(x, y, z)?;
        if axis.dot(y.sub(x)) < 0.0 {
            arc = arc.reversed()?;
        }
        faces.push(face_from_surface(&make_revolution(x, axis, &arc, turn())?)?);
    }
    Ok(solid_from_sheets(&faces, 1e-7)?)
}
