//! Shared truck-craft construction and reporting helpers for the brep-bench runner.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};

use truck_craft::modeling::*;
use truck_craft::solid;

/// The concrete truck-craft solid type used by all cases.
pub type Solid = truck_craft::modeling::Solid;

/// A clean refusal: unsupported geometry or a kernel operation that declined.
#[derive(Debug, Clone)]
pub struct Refusal(String);

impl Refusal {
    pub fn new(reason: impl Into<String>) -> Self {
        Refusal(reason.into())
    }

    pub fn unsupported(reason: impl Into<String>) -> Self {
        Refusal(reason.into())
    }

    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refusal {}

pub type R<T> = std::result::Result<T, Refusal>;

/// The signature of every case implementation's `build` function.
pub type BuildFn = fn() -> R<Solid>;

pub fn check_len(name: &str, value: f64) -> R<f64> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(Refusal::new(format!("{name} must be finite and positive")))
    }
}

/// An axis-aligned rectangular block between two opposite corners.
pub fn block(min: [f64; 3], max: [f64; 3]) -> R<Solid> {
    for i in 0..3 {
        if !min[i].is_finite() || !max[i].is_finite() || max[i] <= min[i] {
            return Err(Refusal::new("block bounds must be finite with max > min"));
        }
    }
    let bbox = BoundingBox::from_iter([
        Point3::new(min[0], min[1], min[2]),
        Point3::new(max[0], max[1], max[2]),
    ]);
    Ok(primitive::cuboid(bbox))
}

pub fn block_size(origin: [f64; 3], size: [f64; 3]) -> R<Solid> {
    for side in size {
        check_len("block side", side)?;
    }
    block(
        origin,
        [
            origin[0] + size[0],
            origin[1] + size[1],
            origin[2] + size[2],
        ],
    )
}

fn perpendicular(axis: Vector3) -> Vector3 {
    let candidate = if axis.z.abs() < 0.9 {
        Vector3::unit_z()
    } else {
        Vector3::unit_x()
    };
    axis.cross(candidate).normalize()
}

/// A finite cylinder with one circular end at `origin`, extending along `axis` by `height`.
pub fn cylinder(origin: [f64; 3], axis: [f64; 3], radius: f64, height: f64) -> R<Solid> {
    check_len("cylinder radius", radius)?;
    check_len("cylinder height", height)?;
    let axis = Vector3::new(axis[0], axis[1], axis[2]);
    if axis.magnitude2() == 0.0 || !axis.x.is_finite() || !axis.y.is_finite() || !axis.z.is_finite()
    {
        return Err(Refusal::new("cylinder axis must be finite and nonzero"));
    }
    let axis = axis.normalize();
    let origin = Point3::new(origin[0], origin[1], origin[2]);
    let start = origin + perpendicular(axis) * radius;
    let wire: Wire = primitive::circle(start, origin, axis, 2);
    let face: Face = builder::try_attach_plane(&[wire])
        .map_err(|e| Refusal::new(format!("cylinder base: {e}")))?;
    Ok(builder::extrude(&face, axis * height))
}

/// A cylinder along +Z from z = `z0` to z = `z0 + height`.
pub fn zcyl(cx: f64, cy: f64, z0: f64, radius: f64, height: f64) -> R<Solid> {
    cylinder([cx, cy, z0], [0.0, 0.0, 1.0], radius, height)
}

/// A sphere centred at `origin` of radius `radius`.
pub fn sphere(origin: [f64; 3], radius: f64) -> R<Solid> {
    check_len("sphere radius", radius)?;
    let o = Point3::new(origin[0], origin[1], origin[2]);
    let v = builder::vertex(Point3::new(origin[0], origin[1] + radius, origin[2]));
    let wire: Wire = builder::revolve(
        &v,
        o,
        Vector3::unit_x(),
        builder::SweepAngle::Partial(Rad(std::f64::consts::PI)),
        3,
    );
    let shell: Shell =
        builder::revolve_wire(&wire, o, Vector3::unit_y(), builder::SweepAngle::Closed, 4);
    Ok(Solid::new(vec![shell]))
}

/// A torus about the Z axis through `center`, with centre-circle radius `major` and tube radius `minor`.
pub fn torus(center: [f64; 3], major: f64, minor: f64) -> R<Solid> {
    check_len("torus major radius", major)?;
    check_len("torus minor radius", minor)?;
    if major < minor {
        return Err(Refusal::new(
            "torus major radius must not be less than minor radius",
        ));
    }
    let c = Point3::new(center[0], center[1], center[2]);
    let v = builder::vertex(Point3::new(center[0] + major, center[1], center[2] + minor));
    let wire: Wire = builder::revolve(
        &v,
        Point3::new(center[0] + major, center[1], center[2]),
        Vector3::unit_y(),
        builder::SweepAngle::Closed,
        2,
    );
    let shell: Shell =
        builder::revolve_wire(&wire, c, Vector3::unit_z(), builder::SweepAngle::Closed, 4);
    Ok(Solid::new(vec![shell]))
}

/// A cone frustum on the Z axis from `z0` (radius `r0`) to `z0 + height` (radius `r1`).
pub fn cone_frustum_z(cx: f64, cy: f64, z0: f64, r0: f64, r1: f64, height: f64) -> R<Solid> {
    if !r0.is_finite() || !r1.is_finite() || r0 < 0.0 || r1 < 0.0 || (r0 == 0.0 && r1 == 0.0) {
        return Err(Refusal::new("invalid cone radii"));
    }
    check_len("cone height", height)?;
    let p = |x: f64, z: f64| Point3::new(cx + x, cy, z0 + z);
    let a = builder::vertex(p(r0, 0.0));
    let b = builder::vertex(p(r1, height));
    let c = builder::vertex(p(0.0, height));
    let d = builder::vertex(p(0.0, 0.0));
    let wire: Wire = Wire::from(vec![
        builder::line(&a, &b),
        builder::line(&b, &c),
        builder::line(&c, &d),
        builder::line(&d, &a),
    ]);
    let shell: Shell = builder::revolve_wire(
        &wire,
        Point3::new(cx, cy, z0),
        Vector3::unit_z(),
        builder::SweepAngle::Closed,
        4,
    );
    let mut solid = Solid::new(vec![shell]);
    solid.not();
    Ok(solid)
}

/// A solid extruded from one or more closed planar wires in the XY plane.
pub fn extrude_wires(wires: &[Vec<[f64; 2]>], dir: [f64; 3]) -> R<Solid> {
    if wires.is_empty() {
        return Err(Refusal::new("extrusion needs at least one profile"));
    }
    let mut topo_wires: Vec<Wire> = Vec::new();
    for points in wires {
        if points.len() < 3 {
            return Err(Refusal::new("profile needs at least three points"));
        }
        if !points.iter().all(|p| p[0].is_finite() && p[1].is_finite()) {
            return Err(Refusal::new("profile point is not finite"));
        }
        let verts: Vec<Vertex> = points
            .iter()
            .map(|p| builder::vertex(Point3::new(p[0], p[1], 0.0)))
            .collect();
        let edges: Vec<Edge> = (0..verts.len())
            .map(|i| builder::line(&verts[i], &verts[(i + 1) % verts.len()]))
            .collect();
        topo_wires.push(Wire::from(edges));
    }
    let vec = Vector3::new(dir[0], dir[1], dir[2]);
    if vec.magnitude2() == 0.0 || !vec.x.is_finite() || !vec.y.is_finite() || !vec.z.is_finite() {
        return Err(Refusal::new(
            "extrusion direction must be finite and nonzero",
        ));
    }
    profile::solid_from_planar_profile(topo_wires, vec)
        .map_err(|e| Refusal::new(format!("extrusion failed: {e}")))
}

pub fn extrude_polygon(points: &[[f64; 2]], height: f64) -> R<Solid> {
    check_len("extrusion height", height)?;
    extrude_wires(&[points.to_vec()], [0.0, 0.0, height])
}

pub fn translated(solid: &Solid, by: [f64; 3]) -> Solid {
    builder::translated(solid, Vector3::new(by[0], by[1], by[2]))
}

pub fn rotated(solid: &Solid, origin: [f64; 3], axis: [f64; 3], radians: f64) -> R<Solid> {
    let axis = Vector3::new(axis[0], axis[1], axis[2]);
    if axis.magnitude2() == 0.0 || !axis.x.is_finite() || !axis.y.is_finite() || !axis.z.is_finite()
    {
        return Err(Refusal::new("rotation axis must be finite and nonzero"));
    }
    Ok(builder::rotated(
        solid,
        Point3::new(origin[0], origin[1], origin[2]),
        axis.normalize(),
        Rad(radians),
    ))
}

fn boolean_tol(a: &Solid, b: &Solid) -> f64 {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in a.vertex_iter().chain(b.vertex_iter()).map(|v| v.point()) {
        min[0] = min[0].min(p.x);
        min[1] = min[1].min(p.y);
        min[2] = min[2].min(p.z);
        max[0] = max[0].max(p.x);
        max[1] = max[1].max(p.y);
        max[2] = max[2].max(p.z);
    }
    let diag =
        ((max[0] - min[0]).powi(2) + (max[1] - min[1]).powi(2) + (max[2] - min[2]).powi(2)).sqrt();
    (1e-5 * diag).clamp(1e-6, 0.05)
}

pub fn union(a: &Solid, b: &Solid) -> R<Solid> {
    solid::or(a, b, boolean_tol(a, b)).map_err(|e| Refusal::new(format!("boolean union: {e}")))
}

pub fn cut(a: &Solid, b: &Solid) -> R<Solid> {
    solid::difference(a, b, boolean_tol(a, b))
        .map_err(|e| Refusal::new(format!("boolean difference: {e}")))
}

pub fn common(a: &Solid, b: &Solid) -> R<Solid> {
    solid::and(a, b, boolean_tol(a, b))
        .map_err(|e| Refusal::new(format!("boolean intersection: {e}")))
}

pub fn scale(solid: &Solid, origin: [f64; 3], factors: [f64; 3]) -> Solid {
    builder::scaled(
        solid,
        Point3::new(origin[0], origin[1], origin[2]),
        Vector3::new(factors[0], factors[1], factors[2]),
    )
}

/// A rational quadratic Bezier edge from `start` to `end` with control point `control`
/// and interior weight `control_weight`.
pub fn conic_edge(
    start: &Vertex,
    end: &Vertex,
    control: Point3,
    control_weight: f64,
) -> Edge {
    let p0 = start.point();
    let p2 = end.point();
    let points = vec![
        Vector4::new(p0.x, p0.y, p0.z, 1.0),
        Vector4::new(
            control.x * control_weight,
            control.y * control_weight,
            control.z * control_weight,
            control_weight,
        ),
        Vector4::new(p2.x, p2.y, p2.z, 1.0),
    ];
    let curve = NurbsCurve::new(BsplineCurve::new(KnotVector::bezier_knot(2), points));
    Edge::new(start, end, Curve::NurbsCurve(curve))
}

/// Revolves a closed planar profile wire in the xz plane about the z axis.
pub fn revolve_xz_wire(wire: &Wire, division: usize) -> R<Solid> {
    if let Ok(face) = builder::try_attach_plane(&[wire.clone()]) {
        let solid: Solid = builder::revolve(
            &face,
            Point3::new(0.0, 0.0, 0.0),
            Vector3::unit_z(),
            builder::SweepAngle::Closed,
            division,
        );
        return Ok(solid);
    }
    let shell: Shell = builder::revolve_wire(
        wire,
        Point3::new(0.0, 0.0, 0.0),
        Vector3::unit_z(),
        builder::SweepAngle::Closed,
        division,
    );
    let mut solid = Solid::try_new(vec![shell])
        .map_err(|error| Refusal::new(format!("revolved profile shell invalid: {error}")))?;
    solid.not();
    Ok(solid)
}

/// Creates the face id of the first face of `solid` matching `predicate`.
pub fn find_face_id(solid: &Solid, predicate: impl Fn(&Face) -> bool) -> R<FaceId> {
    let shell = solid
        .boundaries()
        .first()
        .ok_or_else(|| Refusal::new("solid has no boundary shell"))?;
    shell
        .face_iter()
        .find(|face| predicate(face))
        .map(|face| face.id())
        .ok_or_else(|| Refusal::new("no face matched the requested selector"))
}

/// Collects all face ids of `solid` matching `predicate`.
pub fn collect_face_ids(solid: &Solid, predicate: impl Fn(&Face) -> bool) -> R<Vec<FaceId>> {
    let shell = solid
        .boundaries()
        .first()
        .ok_or_else(|| Refusal::new("solid has no boundary shell"))?;
    let ids: Vec<_> = shell
        .face_iter()
        .filter(|face| predicate(face))
        .map(|face| face.id())
        .collect();
    if ids.is_empty() {
        return Err(Refusal::new("no face matched the requested selector"));
    }
    Ok(ids)
}

/// Hollows `solid` inward by `thickness`, leaving `open` faces removed.
pub fn shell_open(
    solid: &Solid,
    open: &[FaceId],
    thickness: f64,
) -> R<Solid> {
    truck_craft::shell_solid(solid, open, thickness)
        .map_err(|error| Refusal::new(format!("shell_solid: {error}")))
}

/// Collects the distinct edges of `solid` whose two endpoints satisfy `predicate`.
pub fn selected_edges(
    solid: &Solid,
    predicate: impl Fn(Point3, Point3) -> bool,
) -> R<Vec<Edge>> {
    let mut edges: Vec<Edge> = Vec::new();
    for face in solid.face_iter() {
        for edge in face.edge_iter() {
            let (front, back) = (edge.front().point(), edge.back().point());
            if predicate(front, back) && !edges.iter().any(|known| known.id() == edge.id()) {
                edges.push(edge.clone());
            }
        }
    }
    if edges.is_empty() {
        return Err(Refusal::new("no edge matched the requested fillet selector"));
    }
    Ok(edges)
}

/// Fillets the given edges of `solid` with the supplied options.
pub fn fillet_edges_with_options(
    solid: &Solid,
    edges: &[Edge],
    options: &FilletOptions,
) -> R<Solid> {
    let mut shells = solid.clone().into_boundaries();
    for shell in &mut shells {
        fillet_edges(shell, edges, Some(options))
            .map_err(|error| Refusal::new(format!("fillet_edges: {error}")))?;
    }
    Solid::try_new(shells)
        .map_err(|error| Refusal::new(format!("filleted solid is invalid: {error}")))
}

/// Fillets the edges of `solid` whose two endpoints satisfy `predicate`.
pub fn fillet_selected(
    solid: &Solid,
    radius: f64,
    predicate: impl Fn(Point3, Point3) -> bool,
) -> R<Solid> {
    let edges = selected_edges(solid, predicate)?;
    let options = FilletOptions::constant(radius);
    fillet_edges_with_options(solid, &edges, &options)
}

/// Fillets the edges of `solid` whose endpoints both satisfy `endpoint_predicate`.
pub fn fillet_endpoints(
    solid: &Solid,
    radius: f64,
    endpoint_predicate: impl Fn(Point3) -> bool,
) -> R<Solid> {
    fillet_selected(solid, radius, |front, back| {
        endpoint_predicate(front) && endpoint_predicate(back)
    })
}

/// Builds a solid of revolution from a closed wire in the xz plane using
/// straight segments between `points` (x = radius, y = z).
pub fn revolve_xz_polygon(points: &[[f64; 2]], division: usize) -> R<Solid> {
    if points.len() < 3 {
        return Err(Refusal::new("profile needs at least three points"));
    }
    let vertices: Vec<Vertex> = points
        .iter()
        .map(|p| builder::vertex(Point3::new(p[0], 0.0, p[1])))
        .collect();
    let edges: Vec<Edge> = (0..vertices.len())
        .map(|i| builder::line(&vertices[i], &vertices[(i + 1) % vertices.len()]))
        .collect();
    let wire: Wire = Wire::from(edges);
    revolve_xz_wire(&wire, division)
}

/// Revolves a closed planar profile in the xz plane about the z axis by `radians`.
pub fn revolve_xz_wire_partial(wire: &Wire, radians: f64, division: usize) -> R<Solid> {
    if !radians.is_finite() || radians <= 0.0 || radians > std::f64::consts::TAU + 1.0e-9 {
        return Err(Refusal::new("revolve angle must be in (0, 2pi]"));
    }
    let face: Face = builder::try_attach_plane(&[wire.clone()])
        .map_err(|error| Refusal::new(format!("profile: {error}")))?;
    Ok(builder::revolve(
        &face,
        Point3::new(0.0, 0.0, 0.0),
        Vector3::unit_z(),
        builder::SweepAngle::Partial(Rad(radians)),
        division,
    ))
}

/// Extrudes a closed planar wire in the XY plane along +Z by `height`.
pub fn extrude_xy_wire(wire: &Wire, height: f64) -> R<Solid> {
    check_len("extrusion height", height)?;
    profile::solid_from_planar_profile(
        vec![wire.clone()],
        Vector3::new(0.0, 0.0, height),
    )
    .map_err(|error| Refusal::new(format!("extrusion failed: {error}")))
}

/// Builds a closed polyhedron from planar faces given by vertex indices.
///
/// Each face's vertices are listed anticlockwise seen from outside the solid, and
/// shared edges are reused in opposite directions so the shell is closed.
pub fn solid_from_planar_faces(points: &[[f64; 3]], faces: &[&[usize]]) -> R<Solid> {
    if points.is_empty() || faces.len() < 4 {
        return Err(Refusal::new("a planar solid needs vertices and at least four faces"));
    }
    let vertices: Vec<Vertex> = points
        .iter()
        .map(|p| builder::vertex(Point3::new(p[0], p[1], p[2])))
        .collect();
    let mut edge_map: BTreeMap<(usize, usize), (usize, usize, Edge)> = BTreeMap::new();
    let mut out_faces: Vec<Face> = Vec::with_capacity(faces.len());
    for (face_index, face_vertices) in faces.iter().enumerate() {
        if face_vertices.len() < 3 {
            return Err(Refusal::new(format!("face {face_index} has fewer than three vertices")));
        }
        let mut edges: Vec<Edge> = Vec::with_capacity(face_vertices.len());
        for k in 0..face_vertices.len() {
            let from = face_vertices[k];
            let to = face_vertices[(k + 1) % face_vertices.len()];
            if from >= vertices.len() || to >= vertices.len() || from == to {
                return Err(Refusal::new(format!("face {face_index} has an invalid vertex index")));
            }
            let key = if from < to { (from, to) } else { (to, from) };
            let edge = match edge_map.get(&key) {
                Some((stored_from, stored_to, known)) if *stored_from == from && *stored_to == to => {
                    known.clone()
                }
                Some((stored_from, stored_to, known)) if *stored_from == to && *stored_to == from => {
                    known.inverse()
                }
                Some(_) => {
                    return Err(Refusal::new(format!("face {face_index} reuses an edge inconsistently")));
                }
                None => {
                    let edge: Edge = builder::line(&vertices[from], &vertices[to]);
                    edge_map.insert(key, (from, to, edge.clone()));
                    edge
                }
            };
            edges.push(edge);
        }
        let wire: Wire = Wire::from(edges);
        let face: Face = builder::try_attach_plane(&[wire])
            .map_err(|error| Refusal::new(format!("face {face_index}: {error}")))?;
        out_faces.push(face);
    }
    let shell: Shell = out_faces.into_iter().collect();
    Solid::try_new(vec![shell])
        .map_err(|error| Refusal::new(format!("planar solid is invalid: {error}")))
}
