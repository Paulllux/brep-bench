include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let mut edges = edges_where(&block, middle_at((10.0, 0.0, 10.0)));
    edges.extend(edges_where(&block, middle_at((10.0, 10.0, 10.0))));
    let block = fillet_edges(&block, &edges, 2.0)?;
    let f1 = nearest_face(&block, Pnt::new(10.0, 2.0 - SQRT_2, 8.0 + SQRT_2))?;
    let f2 = nearest_face(&block, Pnt::new(10.0, 8.0 + SQRT_2, 8.0 + SQRT_2))?;
    delete_faces(&block, &[f1, f2])
}
