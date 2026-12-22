//! A drafted tub with rounded corners, shelled open at its top.
use crate::shared::shell::shelled;
use crate::shared::stock::drafted;
use springrep::edit::Wall;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let b = drafted([20., 15.], 0., 15., -5., true)?;
    shelled(&b, &["box.end"], 2., Wall::Inward, "shell")
}
