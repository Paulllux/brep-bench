include!("_common/direct_edit.rs");

pub fn build() -> Result<Shape, Refusal> {
    let solid = frustum_z((0.0, 0.0, 0.0), 6.0, 3.0, 6.0)?;
    let edges = edges_where(&solid, on_circle((0.0, 0.0, 6.0), 3.0));
    let solid = fillet_edges(&solid, &edges, 1.0)?;
    let round = nearest_face(&solid, Pnt::new(0.0, -2.9076971233692386, 5.850650808352039))?;
    delete_faces(&solid, &[round])
}
