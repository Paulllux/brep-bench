//! The common lens of two equal balls separated by six.
use crate::shared::{Refusal, Solid, common, sphere};

pub fn build() -> Result<Solid, Refusal> {
    let a = sphere([0.0, 0.0, 0.0], 5.0)?;
    let b = sphere([6.0, 0.0, 0.0], 5.0)?;
    common(&a, &b)
}
