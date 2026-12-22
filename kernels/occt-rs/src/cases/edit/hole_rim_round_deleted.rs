include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let solid = drilled(&block, 10.0, 5.0, 2.0, -1.0, 11.0)?;
    let rim = edges_where(&solid, on_circle((10.0, 5.0, 10.0), 2.0));
    let solid = fillet_edges(&solid, &rim, 1.0)?;
    let s = SQRT_2 / 2.0;
    let round = nearest_face(&solid, Pnt::new(10.0, 5.0 - (3.0 - s), 9.0 + s))?;
    delete_faces(&solid, &[round])
}
