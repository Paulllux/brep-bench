include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let block = drilled(&block, 10.0, 5.0, 3.0, -1.0, 11.0)?;
    let wall = nearest_face(&block, Pnt::new(13.0, 5.0, 5.0))?;
    delete_faces(&block, &[wall])
}
