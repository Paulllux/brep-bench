use crate::helpers::*;
use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal::from(
        "occt cannot sweep this turn: BRepPrimAPI_MakeRevol takes no solid, and turns \
         the torus's face whole, which returns a solid of volume 0; the groove's wall \
         is the envelope of the turned torus, along a characteristic curve that is \
         none of its circles, which occt has no operation to find",
    ))
}
