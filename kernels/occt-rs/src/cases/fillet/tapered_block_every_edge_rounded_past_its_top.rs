use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn hull(points: &[[f64; 3]]) -> Result<Shape, Refusal> {
    let eps = 1e-9;
    let n = points.len();
    let mut seen: Vec<Vec<usize>> = Vec::new();
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                let mut normal = cross(sub(points[j], points[i]), sub(points[k], points[i]));
                let size = dot(normal, normal).sqrt();
                if size < eps {
                    continue;
                }
                normal = [normal[0] / size, normal[1] / size, normal[2] / size];
                let sides: Vec<f64> = points
                    .iter()
                    .map(|&p| dot(normal, sub(p, points[i])))
                    .collect();
                let max_s = sides.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let min_s = sides.iter().copied().fold(f64::INFINITY, f64::min);
                if max_s > eps && min_s < -eps {
                    continue;
                }
                if max_s > eps {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
                let on: Vec<usize> = (0..n).filter(|&m| sides[m].abs() <= eps).collect();
                if seen.contains(&on) {
                    continue;
                }
                seen.push(on.clone());
                let mut middle = [0.0; 3];
                for &m in &on {
                    middle[0] += points[m][0];
                    middle[1] += points[m][1];
                    middle[2] += points[m][2];
                }
                let inv = 1.0 / (on.len() as f64);
                middle = [middle[0] * inv, middle[1] * inv, middle[2] * inv];
                let u_raw = sub(points[on[0]], middle);
                let u_len = dot(u_raw, u_raw).sqrt();
                let u = [u_raw[0] / u_len, u_raw[1] / u_len, u_raw[2] / u_len];
                let v = cross(normal, u);
                let mut ring = on;
                ring.sort_by(|&a, &b| {
                    let da = sub(points[a], middle);
                    let db = sub(points[b], middle);
                    let ang_a = dot(da, v).atan2(dot(da, u));
                    let ang_b = dot(db, v).atan2(dot(db, u));
                    ang_a.partial_cmp(&ang_b).unwrap()
                });
                let pts: Vec<Pnt> = ring
                    .iter()
                    .map(|&m| Pnt::new(points[m][0], points[m][1], points[m][2]))
                    .collect();
                sewing.add(polygon_face(&pts)?.as_shape())?;
            }
        }
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for hull".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}


pub fn build() -> Result<Shape, Refusal> {
    let half_length = 12.0_f64;
    let half_width = 8.0_f64;
    let height = 20.0_f64;
    let k = height * 15.0_f64.to_radians().tan();
    let mut pts = Vec::with_capacity(8);
    for &(z, a, b) in &[(0.0, half_length, half_width), (height, half_length - k, half_width - k)] {
        for &sx in &[-1.0_f64, 1.0] {
            for &sy in &[-1.0_f64, 1.0] {
                pts.push([sx * a, sy * b, z]);
            }
        }
    }
    let block = hull(&pts)?;
    let edges = all_edges(&block);
    fillet_edges(&block, &edges, 4.0)
}
