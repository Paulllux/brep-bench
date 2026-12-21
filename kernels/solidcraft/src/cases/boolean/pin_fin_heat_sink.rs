use crate::solids::*;

pub fn build() -> R<Body> {
    let mut sink = block((0.0, 0.0, 0.0), (60.0, 40.0, 14.0))?;
    // the channels along y clear these spans of x, those along x these spans of y
    let span = |n: usize, end: f64| {
        let inner = (0..n).map(|i| (4.0 * i as f64 + 3.0, 4.0 * i as f64 + 5.0));
        std::iter::once((0.0, 1.0)).chain(inner).chain(std::iter::once((end - 1.0, end)))
    };
    for (x0, x1) in span(14, 60.0) {
        sink = cut(&sink, &block((x0, -1.0, 4.0), (x1, 41.0, 15.0))?)?;
    }
    for (y0, y1) in span(9, 40.0) {
        sink = cut(&sink, &block((-1.0, y0, 4.0), (61.0, y1, 15.0))?)?;
    }
    Ok(sink)
}
