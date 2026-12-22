use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "MakeChamfer has no chamfer whose distance varies along its edge,          and the chamfer here, ruled between a spiral of Archimedes and a helix,          is no surface OCCT can make exactly"
            .into(),
    ))
}
