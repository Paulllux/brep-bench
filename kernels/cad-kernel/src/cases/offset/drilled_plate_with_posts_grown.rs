//! The plate `length` × `width` × `thickness` from (−length/2, −width/2, 0), with a row of
//! `bores` + `posts` round features of radius `radius` along y = 0, `pitch` apart and centered on
//! the plate's center: the first `bores` holes drilled through along z, the others posts standing
//! `rise` high on the plate's top; the whole grown by `growth`: every point within `growth` of it.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`offset/drilled-plate-grown`).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width) = (param("length", 20.), param("width", 20.));
    let thickness = param("thickness", 4.);
    let bores = param("bores", 1.).round() as usize;
    let posts = param("posts", 0.).round() as usize;
    let (radius, pitch, rise) = (param("radius", 3.), param("pitch", 12.), param("rise", 2.));
    let up = [0., 0., 1.];
    let mut part = block([-length / 2., -width / 2., 0.], [length / 2., width / 2., thickness])?;
    for k in 0..bores + posts {
        // where the k-th feature's axis stands along x: the row centered on the plate's center
        let x = (k as f64 - ((bores + posts) as f64 - 1.) / 2.) * pitch;
        part = if k < bores {
            // a hole: the drill runs 1 past both faces of the plate
            let drill = prism(&disc([x, 0., -1.], up, radius), 0., thickness + 2.)?;
            combined(&part, &drill, Op::Cut, 0.)?
        } else {
            // a post: a cylinder standing on the plate's top, united with it
            let post = prism(&disc([x, 0., thickness], up, radius), 0., rise)?;
            combined(&part, &post, Op::Union, 0.)?
        };
    }
    Ok(grown(&part, param("growth", 1.), Join::Round)?)
}
