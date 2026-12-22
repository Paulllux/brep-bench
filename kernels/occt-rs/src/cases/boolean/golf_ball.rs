use crate::helpers::{cut, sphere};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 10.0;
const DIMPLE_RADIUS: f64 = 1.2;
const DIMPLE_CENTRE: f64 = 10.6;

fn unit(p: [f64; 3]) -> [f64; 3] {
    let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    [p[0] / n, p[1] / n, p[2] / n]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn directions() -> Vec<[f64; 3]> {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let mut vertices = Vec::with_capacity(12);
    for a in [-1.0, 1.0] {
        for b in [-phi, phi] {
            vertices.push([0.0, a, b]);
            vertices.push([a, b, 0.0]);
            vertices.push([b, 0.0, a]);
        }
    }
    let is_edge = |i: usize, j: usize| (dist(vertices[i], vertices[j]) - 2.0).abs() < 1e-9;

    let mut out = Vec::with_capacity(62);
    for &v in &vertices {
        out.push(unit(v));
    }
    for i in 0..12 {
        for j in (i + 1)..12 {
            if is_edge(i, j) {
                out.push(unit([
                    vertices[i][0] + vertices[j][0],
                    vertices[i][1] + vertices[j][1],
                    vertices[i][2] + vertices[j][2],
                ]));
            }
        }
    }
    for i in 0..12 {
        for j in (i + 1)..12 {
            if !is_edge(i, j) {
                continue;
            }
            for k in (j + 1)..12 {
                if is_edge(j, k) && is_edge(i, k) {
                    out.push(unit([
                        vertices[i][0] + vertices[j][0] + vertices[k][0],
                        vertices[i][1] + vertices[j][1] + vertices[k][1],
                        vertices[i][2] + vertices[j][2] + vertices[k][2],
                    ]));
                }
            }
        }
    }
    out
}

pub fn build() -> Result<Shape, Refusal> {
    let mut ball = sphere(Pnt::new(0.0, 0.0, 0.0), RADIUS)?;
    let dimples = directions();
    debug_assert_eq!(dimples.len(), 62);
    for d in dimples {
        let center = Pnt::new(
            DIMPLE_CENTRE * d[0],
            DIMPLE_CENTRE * d[1],
            DIMPLE_CENTRE * d[2],
        );
        let cutter = sphere(center, DIMPLE_RADIUS)?;
        ball = cut(&ball, &cutter)?;
    }
    Ok(ball)
}
