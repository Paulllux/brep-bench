//! The box from the origin to (`length`, `width`, `height`) shelled inward to a wall `thickness`
//! thick, open at the first `open` of its faces: top, front, right, back, left. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`shell/box-open-top`).
use crate::params::param;
use crate::sketch::{block, faces_through};
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 10.), param("width", 8.), param("height", 6.));
    let open = param("open", 1.).round() as usize;
    let thickness = param("thickness", 1.);
    let body = block([0., 0., 0.], [length, width, height])?;
    // a point in the middle of each face that may be open, in the order they open: the top, the
    // front, the right, the back, the left
    let middles = [
        [length / 2., width / 2., height],
        [length / 2., 0., height / 2.],
        [length, width / 2., height / 2.],
        [length / 2., width, height / 2.],
        [0., width / 2., height / 2.],
    ];
    let openings = faces_through(&body, &middles[..open])?;
    Ok(shelled(&body, &openings, thickness, Side::In, Join::Round)?)
}
