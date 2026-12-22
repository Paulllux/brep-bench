include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let plate = cyl_z((0.0, 0.0, -4.0), 8.0, 4.0)?;
    let boss = cyl_z((0.0, 0.0, 0.0), 3.0, 8.0)?;
    let solid = fuse(&plate, &boss)?;
    let side = nearest_face(&solid, Pnt::new(0.0, -3.0, 4.0))?;
    let top = nearest_face(&solid, Pnt::new(0.0, 0.0, 8.0))?;
    delete_faces(&solid, &[side, top])
}
