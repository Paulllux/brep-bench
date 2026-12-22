use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(
        "OCCT has no convex hull of curves or solids, and no developable surface spanned \
         between two curves: BRepOffsetAPI_ThruSections, ruled or not, joins the circles \
         point for point by parameter, which is not the oloid's surface"
            .into(),
    )
}
