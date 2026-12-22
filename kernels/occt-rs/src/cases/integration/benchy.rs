use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakePolygon, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepbuilder2::find_surface::make_face_wire;
use occt_brepfill::api::ThruSections;
use occt_brepfill::brep_fill;
use occt_geom::{BSplineSurface, Circle, Curve, GeomSurface, HCurve, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3, D};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell, Wire};
use std::f64::consts::TAU;
use std::sync::Arc;

const Z: [f64; 6] = [0.0, 3.31, 9.86, 20.0, 26.67, 30.0];
const NET: [[f64; 12]; 12] = [
    [-25.0, 6.5, -26.58, 8.2, -29.7, 11.55, -30.07, 13.11, -30.02, 13.7, -30.0, 14.0],
    [-16.67, 7.0, -18.03, 8.92, -20.73, 12.71, -19.33, 13.99, -19.33, 14.22, -19.33, 14.33],
    [-6.95, 7.58, -9.03, 9.65, -13.14, 13.72, -9.06, 14.83, -9.1, 14.71, -9.12, 14.65],
    [1.7, 8.1, 1.04, 10.53, -0.27, 15.33, 4.9, 15.97, 4.78, 15.38, 4.72, 15.09],
    [3.27, 7.91, 3.01, 10.4, 2.47, 15.32, 7.73, 15.81, 7.59, 15.16, 7.52, 14.84],
    [6.12, 7.14, 6.78, 9.59, 8.06, 14.43, 13.32, 14.65, 13.12, 13.96, 13.02, 13.62],
    [7.4, 6.57, 8.58, 8.92, 10.9, 13.55, 16.07, 13.65, 15.85, 12.99, 15.74, 12.65],
    [9.71, 5.17, 11.9, 7.09, 16.24, 10.9, 21.18, 10.88, 20.96, 10.32, 20.85, 10.04],
    [10.74, 4.32, 13.42, 5.94, 18.74, 9.14, 23.54, 9.1, 23.35, 8.63, 23.25, 8.4],
    [12.56, 2.38, 16.08, 3.24, 23.04, 4.96, 27.63, 4.93, 27.57, 4.69, 27.54, 4.56],
    [13.35, 1.27, 17.21, 1.7, 24.84, 2.54, 29.35, 2.55, 29.4, 2.43, 29.43, 2.37],
    [14.0, 0.0, 18.1, 0.0, 26.21, 0.0, 30.68, 0.0, 30.89, 0.0, 31.0, 0.0],
];
const U_KNOTS: [f64; 6] = [0.0, 0.5052, 0.6289, 0.7526, 0.8763, 1.0];
const U_MULTS: [i32; 6] = [4, 2, 2, 2, 2, 4];
const V_KNOTS: [f64; 4] = [0.0, 0.3389, 0.6699, 1.0];
const V_MULTS: [i32; 4] = [4, 1, 1, 4];

const BOW: [(f64, f64); 4] = [(27.77, 0.0), (26.11, 3.67), (21.05, 7.66), (13.93, 11.69)];
const AFT: [(f64, f64); 3] = [(-17.78, 10.26), (-25.8, 9.39), (-27.06, 4.77)];
const DECK: [(f64, f64); 6] = [
    (-40.0, 8.5),
    (5.95, 8.5),
    (10.12, 14.46),
    (40.0, 23.42),
    (40.0, 60.0),
    (-40.0, 60.0),
];
const SHEER: (f64, f64, f64) = (-23.0812, 113.7248, 103.0821);
const STERN: f64 = -29.1765;

const S15: f64 = 0.02618;
const C15: f64 = 0.99966;
const S45: f64 = 0.07846;
const C45: f64 = 0.99692;
const S55: f64 = 0.09585;
const C55: f64 = 0.99540;
const S5: f64 = 0.08716;
const C5: f64 = 0.99619;

fn arc_edge(p1: Pnt, p2: Pnt, p3: Pnt) -> Result<Edge, Refusal> {
    let a = Vec3::from_points(&p1, &p2);
    let b = Vec3::from_points(&p1, &p3);
    let cross = a.crossed(&b);
    let denom = 2.0 * cross.square_magnitude();
    if denom <= 1e-24 {
        return Err("collinear points in arc".into());
    }
    let u = b
        .crossed(&cross)
        .multiplied(a.square_magnitude())
        .added(&cross.crossed(&a).multiplied(b.square_magnitude()))
        .divided(denom);
    let center = p1.translated(&u);
    let r = center.distance(&p1);
    let normal = Dir::from_vec(cross)?;
    let vx = Dir::from_vec(Vec3::from_points(&center, &p1))?;
    let ax2 = Ax2::new(center, normal, vx)?;
    let v3 = Vec3::from_points(&center, &p3);
    let cx = v3.dot(&Vec3::from_dir(ax2.x_direction()));
    let cy = v3.dot(&Vec3::from_dir(ax2.y_direction()));
    let mut ang = cy.atan2(cx);
    if ang <= 0.0 {
        ang += TAU;
    }
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(ax2, r)?));
    Ok(MakeEdge::curve_params(&circ, 0.0, ang)?.edge()?.clone())
}

fn half(a: f64, b: f64, c: f64, d: f64) -> Result<Shape, Refusal> {
    let k = (a * a + b * b + c * c).sqrt();
    let n = Dir::new(a, b, c)?;
    let dk = d / k;
    let axes = Ax2::from_pnt_dir(Pnt::new(a * dk / k, b * dk / k, c * dk / k), n);
    let loc = axes.location();
    let vx = axes.x_direction();
    let vy = axes.y_direction();
    let corner = Pnt::new(
        loc.x() - 200.0 * (vx.x() + vy.x()) - 400.0 * n.x(),
        loc.y() - 200.0 * (vx.y() + vy.y()) - 400.0 * n.y(),
        loc.z() - 200.0 * (vx.z() + vy.z()) - 400.0 * n.z(),
    );
    box_axes(Ax2::new(corner, n, *vx)?, 400.0, 400.0, 400.0)
}

fn convex(planes: &[(f64, f64, f64, f64)]) -> Result<Shape, Refusal> {
    let mut acc = half(planes[0].0, planes[0].1, planes[0].2, planes[0].3)?;
    for &(a, b, c, d) in &planes[1..] {
        let h = half(a, b, c, d)?;
        acc = common(&acc, &h)?;
    }
    Ok(acc)
}

fn cyl(p: (f64, f64, f64), axis: (f64, f64, f64), r: f64, h: f64) -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_dir(Pnt::new(p.0, p.1, p.2), Dir::new(axis.0, axis.1, axis.2)?),
        r,
        h,
    )
}

fn bx(lo: (f64, f64, f64), hi: (f64, f64, f64)) -> Result<Shape, Refusal> {
    box_corners(Pnt::new(lo.0, lo.1, lo.2), Pnt::new(hi.0, hi.1, hi.2))
}

fn ring(half_plan: &[(f64, f64)], z: f64) -> Result<Wire, Refusal> {
    let mut pts = Vec::with_capacity(2 * half_plan.len() - 2);
    for &(x, y) in &half_plan[..half_plan.len() - 1] {
        pts.push(Pnt::new(x, -y, z));
    }
    for &(x, y) in half_plan[1..].iter().rev() {
        pts.push(Pnt::new(x, y, z));
    }
    Ok(MakePolygon::from_points(&pts, true)?.wire()?.clone())
}

fn across(pieces: &[Vec<(f64, f64)>]) -> Result<Shape, Refusal> {
    let mut edges = Vec::with_capacity(pieces.len());
    for piece in pieces {
        let pts: Vec<Pnt> = piece.iter().map(|&(x, z)| Pnt::new(x, -20.0, z)).collect();
        if pts.len() == 2 {
            edges.push(MakeEdge::from_points(&pts[0], &pts[1])?.edge()?.clone());
        } else if pts.len() == 3 {
            edges.push(arc_edge(pts[0], pts[1], pts[2])?);
        } else {
            return Err("across piece must have 2 or 3 points".into());
        }
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_pnt_d_d(
        Pnt::new(0.0, -20.0, 0.0),
        D::NY,
        D::X,
    ))));
    let face = MakeFace::surface_wire(&pl, &wire, true)?
        .face_result()?
        .clone();
    extrude(face.as_shape(), Vec3::new(0.0, 40.0, 0.0))
}

fn hull_side(s: f64) -> Result<BSplineSurface, Refusal> {
    let mut poles = Vec::with_capacity(12 * 6);
    for row in &NET {
        for j in 0..6 {
            poles.push(Pnt::new(row[2 * j], s * row[2 * j + 1], Z[j]));
        }
    }
    Ok(BSplineSurface::new(
        &poles, 6, &U_KNOTS, &V_KNOTS, &U_MULTS, &V_MULTS, 3, 3, false, false,
    )?)
}

fn hull() -> Result<Shape, Refusal> {
    let port = hull_side(1.0)?;
    let starboard = hull_side(-1.0)?;
    let port_s: HSurface = Arc::new(Surface::BSpline(port.clone()));
    let star_s: HSurface = Arc::new(Surface::BSpline(starboard.clone()));

    let edge_of = |c: Curve| -> Result<Edge, Refusal> {
        let hc: HCurve = Arc::new(c);
        Ok(MakeEdge::curve(&hc)?.edge()?.clone())
    };

    let mut sewing = Sewing::new(1e-5, true, true, true, false);
    sewing.add(MakeFace::surface(&port_s, 1e-7)?.face_result()?.as_shape())?;
    sewing.add(MakeFace::surface(&star_s, 1e-7)?.face_result()?.as_shape())?;

    let stern_face = brep_fill::face(&edge_of(port.u_iso(0.0)?)?, &edge_of(starboard.u_iso(0.0)?)?)?;
    sewing.add(stern_face.as_shape())?;

    for &v in &[0.0, 1.0] {
        let e1 = edge_of(port.v_iso(v)?)?;
        let e2 = edge_of(starboard.v_iso(v)?)?;
        let e3 = MakeEdge::from_points(&port.value(0.0, v)?, &starboard.value(0.0, v)?)?
            .edge()?
            .clone();
        let cap_wire = MakeWire::from_edges(&[e1, e2, e3])?.wire()?.clone();
        let (_, cap_face) = make_face_wire(&cap_wire, true)?;
        let cap_face = cap_face.ok_or_else(|| Refusal("hull cap plane not found".into()))?;
        sewing.add(cap_face.as_shape())?;
    }
    sewing.perform()?;

    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing made no shell of the hull's faces".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let (cx, cz, r) = SHEER;
    let sheer_pt = |x: f64| (x, cz - (r * r - (x - cx) * (x - cx)).sqrt());
    let sheer = vec![sheer_pt(4.16), sheer_pt(-12.0), sheer_pt(STERN)];
    let side = across(&[
        vec![(STERN, -1.0), (32.0, -1.0)],
        vec![(32.0, -1.0), (32.0, 27.89)],
        vec![(32.0, 27.89), (10.22, 21.36)],
        vec![(10.22, 21.36), sheer[0]],
        sheer.clone(),
        vec![sheer[2], (STERN, -1.0)],
    ])?;

    let mut well_86 = BOW.to_vec();
    well_86.extend_from_slice(&[
        (7.41, 10.59),
        (3.97, 10.91),
        (0.97, 11.08),
        (-1.92, 10.89),
        (-8.54, 10.18),
        (-17.78, 10.26),
        (-23.57, 8.58),
        (-26.17, 4.62),
        (-27.04, 0.0),
    ]);
    let mut well_105 = BOW.to_vec();
    well_105.extend_from_slice(&[
        (7.41, 10.59),
        (4.37, 12.02),
        (1.07, 12.2),
        (-2.11, 11.97),
        (-9.38, 11.18),
    ]);
    well_105.extend_from_slice(&AFT);
    well_105.push((-27.6, 0.0));

    let mut well_12 = BOW.to_vec();
    well_12.extend_from_slice(&[
        (8.22, 11.74),
        (4.57, 12.56),
        (1.11, 12.72),
        (-2.2, 12.45),
        (-9.38, 11.18),
    ]);
    well_12.extend_from_slice(&AFT);
    well_12.push((-28.04, 0.0));

    let mut well_28 = BOW.to_vec();
    well_28.extend_from_slice(&[
        (9.54, 13.63),
        (4.57, 12.56),
        (1.11, 12.72),
        (-2.2, 12.45),
        (-9.38, 11.18),
    ]);
    well_28.extend_from_slice(&AFT);
    well_28.push((-28.04, 0.0));

    let mut well = ThruSections::new(true, true, 1e-6);
    for (z, plan) in [
        (8.6, &well_86),
        (10.5, &well_105),
        (12.0, &well_12),
        (28.0, &well_28),
    ] {
        well.add_wire(&ring(plan, z)?);
    }
    well.build()?;
    if !well.is_done() {
        return Err("ThruSections could not loft the deck well".into());
    }

    let deck_pieces: Vec<Vec<(f64, f64)>> = (0..DECK.len())
        .map(|i| vec![DECK[i], DECK[(i + 1) % DECK.len()]])
        .collect();
    let deck = across(&deck_pieces)?;

    let hull_trimmed = common(&hull()?, &side)?;
    let well_trimmed = common(well.shape(), &deck)?;
    let mut boat = cut(&hull_trimmed, &well_trimmed)?;

    let walls = [
        (C15, 0.0, S15, -4.7751),
        (0.05545, -0.99812, 0.02618, -5.1525),
        (0.05545, 0.99812, 0.02618, -5.1525),
        (0.0, 0.0, -1.0, -36.614),
    ];
    let room: Vec<(f64, f64, f64, f64)> = walls
        .iter()
        .map(|&(a, b, c, d)| (-a, -b, -c, -d))
        .collect();

    let house_outer = convex(&[
        (-C15, 0.0, -S15, 6.7751),
        (C45, 0.0, -S45, 10.2992),
        (0.0, 0.0, -1.0, -8.0),
        (-0.05545, 0.99812, -0.02618, 7.1525),
        (-0.05545, -0.99812, -0.02618, 7.1525),
        (0.0, 0.0, 1.0, 36.614),
    ])?;
    let mut room1 = room.clone();
    room1.push((C45, 0.0, -S45, 5.8069));
    room1.push((0.0, 0.0, -1.0, -8.5));
    let mut room2 = room;
    room2.push((C45, 0.0, -S45, 8.2992));
    room2.push((0.0, 0.0, -1.0, -20.5));
    let house = cut(&cut(&house_outer, &convex(&room1)?)?, &convex(&room2)?)?;

    let roof = convex(&[
        (-S55, 0.0, C55, 38.7973),
        (C55, 0.0, S55, 17.7101),
        (-C55, 0.0, -S55, 5.2885),
        (-0.05745, 0.99833, -0.00553, 8.8967),
        (-0.05745, -0.99833, -0.00553, 8.8967),
        (S55, 0.0, -C55, -35.7973),
    ])?;

    let cargo = convex(&[
        (-C5, 0.0, -S5, 16.7295),
        (0.0, C5, -S5, 4.7752),
        (0.0, -C5, -S5, 4.7752),
        (0.0, 0.0, 1.0, 15.5),
        (0.0, 0.0, -1.0, -8.0),
        (1.0, 0.0, 0.0, -6.0),
    ])?;

    let rod = common(
        &cyl((-29.939, 0.0, 22.073), (0.28046, 0.0, -0.95987), 1.75, 20.0)?,
        &convex(&[(0.0, 0.0, 1.0, 12.87), (0.0, 0.0, -1.0, -8.0)])?,
    )?;

    let up = (0.0, 0.0, 1.0);
    for add in [
        house,
        roof,
        cargo,
        rod,
        cyl((-4.0, 0.0, 36.0), up, 3.0, 9.3)?,
        cyl((-4.0, 0.0, 45.3), up, 3.5, 2.7)?,
    ] {
        boat = fuse(&boat, &add)?;
    }

    let mut cuts = vec![
        bx((-15.998, -3.998, 6.5), (-8.995, 3.998, 16.0))?,
        cyl((-4.0, 0.0, 37.0), up, 1.5, 12.0)?,
        bx((9.0, -5.25, 24.611), (16.0, 5.25, 34.112))?,
        cyl((-10.0, 0.0, 27.1755), (C15, 0.0, S15), 4.5, 6.0)?,
        cyl((-24.8065, 0.0, 4.508), (-0.28046, 0.0, 0.95987), 1.0, 10.0)?,
        cyl((-26.5, 0.0, 1.6), (1.0, 0.0, 0.0), 1.0, 6.5)?,
    ];
    for &s in &[1.0, -1.0] {
        cuts.push(convex(&[
            (-0.99812, -0.0561 * s, -0.02475, 1.3166),
            (0.99538, 0.0532 * s, -0.07997, 4.7812),
            (0.0, 0.0, -1.0, -8.5),
            (0.0, 0.0, 1.0, 27.52),
            (0.0, -s, 0.0, -2.0),
            (0.0, s, 0.0, 9.5),
        ])?);
        cuts.push(cyl(
            (2.392, 2.0057 * s, 27.5982),
            (-0.05545, s, -0.02618),
            4.5,
            8.0,
        )?);
        cuts.push(cyl(
            (20.6648, 1.0843 * s, 21.4209),
            (0.70711, 0.6984 * s, -0.11062),
            2.0,
            12.0,
        )?);
    }
    for c in &cuts {
        boat = cut(&boat, c)?;
    }
    Ok(boat)
}
