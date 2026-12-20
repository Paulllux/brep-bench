//! A plate from (0, 0, 0) to (400, 400, 2) drilled through by a 100 × 100 grid of holes of radius
//! 1.5 centred at (2 + 4i, 2 + 4j): every drill a cylinder from z = −1 to 3, all ten thousand cut
//! from the plate in one Boolean of many tools.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

/// Holes along each side.
const N: usize = 100;
/// The holes' pitch, and their radius.
const PITCH: f64 = 4.;
const RADIUS: f64 = 1.5;

pub fn build() -> Result<Brep, String> {
    let side = PITCH * N as f64;
    let plate = block([0., 0., 0.], [side, side, 2.])?;
    let mut drills = (0..N * N).map(|k| {
        let (i, j) = ((k / N) as f64, (k % N) as f64);
        let centre = [PITCH / 2. + PITCH * i, PITCH / 2. + PITCH * j, -1.];
        prism(&disc(centre, [0., 0., 1.], RADIUS), 0., 4.).map_err(String::from)
    }).collect::<Result<Vec<Brep>, String>>()?;
    // the drills, which meet nowhere, made one tool by taking their faces together (`joined`, no
    // Boolean), two by two so no copy is made of thousands of faces for each drill added
    while drills.len() > 1 {
        let mut pairs = drills.into_iter();
        let mut next = Vec::new();
        while let Some(a) = pairs.next() {
            next.push(match pairs.next() {
                Some(b) => a.joined(&b),
                None => a,
            });
        }
        drills = next;
    }
    Ok(combined(&plate, &drills[0], Op::Cut, 0.)?)
}
