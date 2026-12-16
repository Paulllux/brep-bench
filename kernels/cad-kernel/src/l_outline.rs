//! The L outline two cases share: the hexagon with corners (0, 0), (60, 0), (60, 20), (20, 20),
//! (20, 40) and (0, 40), two arms 20 wide, every corner rounded to radius 5, the inside one at
//! (20, 20) among them; and the points that pick its rim's twelve edges.
use cad_kernel::build::Profile;
use cad_kernel::corners::round;
use cad_kernel::geom::V;
use cad_kernel::planar::{Region, Seg};
use cad_kernel::recipe::region_profile;
use std::f64::consts::FRAC_1_SQRT_2;

/// The corners' radius.
pub const CORNER: f64 = 5.;

const HEXAGON: [[f64; 2]; 6] = [[0., 0.], [60., 0.], [60., 20.], [20., 20.], [20., 40.], [0., 40.]];

/// The outline in the plane z = 0, facing +z: the hexagon drawn in the plan, each side tagged
/// apart (1 to 6), and every corner between two sides rounded by `corners::round`, which rolls the
/// ball inside the material at the five convex corners and outside it at the concave one. Each
/// edge of the profile is named for its step, the rounds `round` alike.
pub fn outline() -> Result<Profile, String> {
    let sides = (0..6).map(|k| Seg::Line { a: HEXAGON[k], b: HEXAGON[(k + 1) % 6] }).collect();
    let tags: [u32; 6] = [1, 2, 3, 4, 5, 6];
    let plan = Region::plain(vec![sides]).tagged(&|_, k| tags[k]);
    let plan = round(&plan, &tags, &tags, CORNER, 7)?;
    let mut k = 0;
    let mut profile = region_profile(&plan, [0.; 3], [1., 0., 0.], [0., 1., 0.], &|t| format!("step {t}"));
    // every edge a name of its own: a roll or a flat reads faces of one name as pieces of one face
    for names in &mut profile.names {
        for name in names {
            *name = format!("{name} {k}");
            k += 1;
        }
    }
    Ok(profile)
}

/// A point on each of the rim's twelve edges at height `z`, in order round the outline from the
/// side along y = 0: each straight side's middle, and each round halfway round it.
pub fn rim(z: f64) -> Vec<V> {
    let r = CORNER;
    let d = r * FRAC_1_SQRT_2;
    // each round's centre, and the way from it to the round's middle
    let round = |c: [f64; 2], w: [f64; 2]| [c[0] + d * w[0], c[1] + d * w[1], z];
    vec![
        [30., 0., z], round([55., 5.], [1., -1.]),
        [60., 10., z], round([55., 15.], [1., 1.]),
        [40., 20., z], round([25., 25.], [-1., -1.]),
        [20., 30., z], round([15., 35.], [1., 1.]),
        [10., 40., z], round([5., 35.], [-1., 1.]),
        [0., 20., z], round([5., 5.], [-1., -1.]),
    ]
}
