include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let ring = torus(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 10.0), Dir::DZ), 5.0, 1.5)?;
    let grooved = cut(&cyl_z((0.0, 0.0, 0.0), 5.0, 20.0)?, &ring)?;
    let groove = nearest_face(&grooved, Pnt::new(0.0, -3.5, 10.0))?;
    delete_faces(&grooved, &[groove])
}
