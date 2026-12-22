include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let profile = polygon_face(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(20.0, 0.0, 0.0),
        Pnt::new(20.0, 5.0, 0.0),
        Pnt::new(5.0, 5.0, 0.0),
        Pnt::new(5.0, 15.0, 0.0),
        Pnt::new(0.0, 15.0, 0.0),
    ])?;
    let block = extrude(profile.as_shape(), Vec3::new(0.0, 0.0, 8.0))?;
    let riser = nearest_face(&block, Pnt::new(5.0, 10.0, 4.0))?;
    let tread = nearest_face(&block, Pnt::new(12.0, 5.0, 4.0))?;
    delete_faces(&block, &[riser, tread])
}
