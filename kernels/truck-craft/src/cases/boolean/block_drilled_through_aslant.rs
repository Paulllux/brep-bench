//! A rectangular block drilled through by a possibly tilted round hole.
use crate::params::param;
use crate::shared::{Refusal, Solid, block_size, cut, cylinder};

pub fn build() -> Result<Solid, Refusal> {
    let length = param("length", 10.0);
    let width = param("width", 10.0);
    let height = param("height", 10.0);
    let tilt = param("tilt", 0.0).to_radians();
    let turn = param("turn", 0.0).to_radians();
    let radius = param("radius", 3.0);
    let x = param("x", 5.0);
    let y = param("y", 5.0);
    let block = block_size([0.0, 0.0, 0.0], [length, width, height])?;
    let axis = [
        tilt.sin() * turn.cos(),
        tilt.sin() * turn.sin(),
        tilt.cos(),
    ];
    let center = [x, y, height / 2.0];
    let half_length = (length + width + height) + 2.0 * radius;
    let start = [
        center[0] - axis[0] * half_length,
        center[1] - axis[1] * half_length,
        center[2] - axis[2] * half_length,
    ];
    let drill = cylinder(start, axis, radius, 2.0 * half_length)?;
    cut(&block, &drill)
}
