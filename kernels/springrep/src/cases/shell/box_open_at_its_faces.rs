//! A box shelled open at any number of its faces.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::shell::shelled;
use springrep::edit::Wall;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 8.0);
    let height = param("height", 6.0);
    let open = param("open", 1.0) as usize;
    let thickness = param("thickness", 1.0);
    let b = between([0.; 3], [length, width, height], "box")?;
    let names = [
        "box.end",
        "box.v_min",
        "box.u_max",
        "box.v_max",
        "box.u_min",
    ];
    shelled(&b, &names[..open], thickness, Wall::Inward, "shell")
}
