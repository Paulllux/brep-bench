//! A plate with a through-hole whose two rim rounds meet at the hole's waist.
use crate::shared::{Refusal, Solid, block, cut, fillet_selected, zcyl};
use truck_craft::modeling::Point3;

pub fn build() -> Result<Solid, Refusal> {
    let plate = block([-10.0, -10.0, 0.0], [10.0, 10.0, 2.0])?;
    let drill = zcyl(0.0, 0.0, -1.0, 3.0, 4.0)?;
    let drilled = cut(&plate, &drill)?;
    fillet_selected(&drilled, 1.0, |a, b| {
        let on_rim = |p: Point3| {
            (p.x * p.x + p.y * p.y - 9.0).abs() < 1.0e-4
                && (p.z.abs() < 1.0e-6 || (p.z - 2.0).abs() < 1.0e-6)
        };
        on_rim(a) && on_rim(b) && (a.z - b.z).abs() < 1.0e-6
    })
}
