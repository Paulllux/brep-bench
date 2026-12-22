//! A box with some of its sides drafted about a level.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::draft::draft_up;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 12.0);
    let height = param("height", 10.0);
    let count = param("count", 4.0) as usize;
    let neutral = param("neutral", 0.0);
    let slope = param("slope", 85.0);
    let b = between([0.; 3], [length, width, height], "box")?;
    if slope == 90. {
        return Ok(b);
    }
    let sides = ["box.v_min", "box.u_max", "box.v_max", "box.u_min"];
    draft_up(&b, &sides[..count], neutral, 90. - slope)
}
