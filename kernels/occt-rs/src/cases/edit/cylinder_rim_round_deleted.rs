include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let solid = cyl_z((0.0, 0.0, 0.0), 6.0, 10.0)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 10.0), 6.0));
    let solid = fillet_edges(&solid, &edges, 2.0)?;
    let round = nearest_face(&solid, Pnt::new(0.0, -(4.0 + SQRT_2), 8.0 + SQRT_2))?;
    delete_faces(&solid, &[round])
}
