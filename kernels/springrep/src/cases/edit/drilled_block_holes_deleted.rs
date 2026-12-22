//! A block drilled by a row of holes, some of them deleted.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::edit::delete_named;
use crate::shared::{at, e};
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let count = param("count", 1.0) as usize;
    let deleted = param("deleted", 1.0) as usize;
    let radius = param("radius", 3.0);
    let pitch = param("pitch", 8.0);
    let mut b = between([0.; 3], [length, width, height], "box")?;

    let mut walls = Vec::new();
    for k in 0..count {
        let x = length / 2. + (k as f64 - (count - 1) as f64 / 2.) * pitch;
        let drill = cylinder(
            &at([x, width / 2., -1.]),
            radius,
            height + 2.,
            &format!("hole{k}"),
        )
        .map_err(e)?;
        b = difference(&b, &drill).map_err(e)?;
        if k < deleted {
            walls.push(format!("hole{k}.side"));
        }
    }
    delete_named(&b, &walls.iter().map(String::as_str).collect::<Vec<_>>())
}
