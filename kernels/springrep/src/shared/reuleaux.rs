//! Four balls of radius ten at the vertices of a regular tetrahedron.
use super::{
    boolean::ball,
    e,
    shell::{arc, line},
};
use springrep::boolean::{difference, intersection};
use springrep::math::{Frame, Vec3};
use springrep::profile::Profile;
use springrep::sweep::revolve;
use springrep::topo::Brep;

fn corners() -> [Vec3; 4] {
    let s = 3f64.sqrt();
    [
        Vec3::ZERO,
        Vec3::X * 10.,
        Vec3::new(5., 5. * s, 0.),
        Vec3::new(5., 5. * s / 3., 10. * (2f64 / 3.).sqrt()),
    ]
}

pub fn tetrahedron() -> Result<Brep, String> {
    let [a, b, c, d] = corners();
    let mut body = ball(a.to_array(), 10., "a")?;
    for (v, name) in [(b, "b"), (c, "c"), (d, "d")] {
        body = intersection(&body, &ball(v.to_array(), 10., name)?).map_err(e)?;
    }
    Ok(body)
}

pub fn meissner(edges: &[(usize, usize)]) -> Result<Brep, String> {
    let vertices = corners();
    let mut body = tetrahedron()?;
    for &(i, j) in edges {
        let mid = (vertices[i] + vertices[j]) * 0.5;
        let axis = (vertices[j] - vertices[i]) / 10.;
        // The two radial directions opposite the remaining corners bound the wedge.
        let mut rays = (0..4)
            .filter(|&k| k != i && k != j)
            .map(|k| mid - vertices[k]);
        let u = rays.next().unwrap();
        let v = rays.next().unwrap();
        let start = if u.cross(v).dot(axis) > 0. { u } else { v };
        let plane = Frame::new(mid, start.cross(axis), start).map_err(e)?;
        // Revolve the material OUTSIDE the lemon only through this wedge. The
        // arc from the second pole to the first is centered 5√3 behind the axis.
        let half = std::f64::consts::FRAC_PI_6;
        let profile = Profile::outline(vec![
            line([0., -5.], [15., -5.], "bottom"),
            line([15., -5.], [15., 5.], "outer"),
            line([15., 5.], [0., 5.], "top"),
            arc([-5. * 3f64.sqrt(), 0.], 10., half, -2. * half, "lemon"),
        ]);
        let wedge = revolve(&profile, &plane, mid, axis, (1f64 / 3.).acos(), "wedge").map_err(e)?;
        body = difference(&body, &wedge).map_err(e)?;
    }
    Ok(body)
}
