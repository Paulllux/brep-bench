//! An edge rounded into an end slanted at a compound angle.
use crate::shared::e;
use crate::shared::stock::slanted_end;
use springrep::blend::fillet;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    fillet(&slanted_end()?, &[("box.v_min", "box.end")], 3., "blend").map_err(e)
}
