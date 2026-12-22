//! A plate with a row of holes and posts, grown.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::offset::grown;
use crate::shared::{at, e};
use springrep::boolean::{difference, union};
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 20.0);
    let thickness = param("thickness", 4.0);
    let bores = param("bores", 1.0) as usize;
    let posts = param("posts", 0.0) as usize;
    let radius = param("radius", 3.0);
    let growth = param("growth", 1.0);
    let pitch = param("pitch", 12.0);
    let rise = param("rise", 2.0);
    let mut plate = between(
        [-length / 2., -width / 2., 0.],
        [length / 2., width / 2., thickness],
        "plate",
    )?;

    let n = bores + posts;
    for k in 0..n {
        let x = (k as f64 - (n - 1) as f64 / 2.) * pitch;
        plate = if k < bores {
            let bore = cylinder(&at([x, 0., -1.]), radius, thickness + 2., "hole").map_err(e)?;
            difference(&plate, &bore)
        } else {
            let post = cylinder(&at([x, 0., thickness]), radius, rise, "post").map_err(e)?;
            union(&plate, &post)
        }
        .map_err(e)?;
    }
    grown(&plate, growth)
}
