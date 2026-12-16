//! Shell the rounded box, join four posts coaxial with its inside corners,
//! then drill each from above to z = 10.
use springrep::blend::fillet;
use springrep::boolean::{difference, union};
use springrep::edit::Wall;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e, shell::shelled};

pub fn build() -> Result<Brep, String> {
    let block = between([-40., -25., 0.], [40., 25., 25.], "box")?;
    let corners = [
        ("box.u_min", "box.v_min"),
        ("box.v_min", "box.u_max"),
        ("box.u_max", "box.v_max"),
        ("box.v_max", "box.u_min"),
    ];
    let rounded = fillet(&block, &corners, 6., "corners").map_err(e)?;
    let mut body = shelled(&rounded, &["box.end"], 2., Wall::Inward, "shell")?;
    let axes = [(-34., -19.), (34., -19.), (34., 19.), (-34., 19.)];
    for (i, (x, y)) in axes.into_iter().enumerate() {
        let post = cylinder(&at([x, y, 2.]), 4., 18., &format!("post{i}")).map_err(e)?;
        body = union(&body, &post).map_err(e)?;
    }
    for (i, (x, y)) in axes.into_iter().enumerate() {
        let drill = cylinder(&at([x, y, 10.]), 1.5, 11., &format!("hole{i}")).map_err(e)?;
        body = difference(&body, &drill).map_err(e)?;
    }
    Ok(body)
}
