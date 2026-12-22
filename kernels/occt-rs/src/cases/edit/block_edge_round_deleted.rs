include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let edges = edges_where(&block, middle_at((20.0, 5.0, 10.0)));
    let block = fillet_edges(&block, &edges, 2.0)?;
    let round = nearest_face(&block, Pnt::new(18.0 + SQRT_2, 5.0, 8.0 + SQRT_2))?;
    delete_faces(&block, &[round])
}
