//! Unite the two dies, each turned from its own quintic meridian.
use crate::shared::{
    e,
    shell::{line, turned_whole},
};
use springrep::{
    boolean::union,
    math::Vec2,
    profile::{NamedSegment, Segment},
    topo::Brep,
};

fn die(sign: f64) -> Result<Brep, String> {
    // Bernstein coefficients with t running from +1 to -1 along the top.
    let ctrl = [
        (24., 10.),
        (24., -2.),
        (20., -2.),
        (20., 2.),
        (16., 2.),
        (16., -10.),
    ]
    .map(|(r, z)| Vec2::new(r / 5., 2. + sign * z / 15.));
    turned_whole(
        vec![
            line([3.2, 0.], [4.8, 0.], "base"),
            line([4.8, 0.], [4.8, ctrl[0].y], "outer"),
            NamedSegment::new(
                Segment::Bezier {
                    ctrl: ctrl.to_vec(),
                    weights: vec![1.; 6],
                },
                "top",
            ),
            line([3.2, ctrl[5].y], [3.2, 0.], "inner"),
        ],
        "die",
    )
}

pub fn build() -> Result<Brep, String> {
    union(&die(-1.)?, &die(1.)?).map_err(e)
}
