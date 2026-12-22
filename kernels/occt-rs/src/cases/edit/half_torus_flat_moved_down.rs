include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let tor = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), Dir::DZ), 10.0, 4.0)?;
    let above = box_corners(Pnt::new(-20.0, -20.0, 0.0), Pnt::new(20.0, 20.0, 10.0))?;
    let solid = common(&tor, &above)?;
    let flat = nearest_face(&solid, Pnt::new(0.0, -10.0, 0.0))?;
    move_faces(&solid, &[(flat, 2.0)])
}
