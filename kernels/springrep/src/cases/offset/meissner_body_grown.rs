//! A Meissner body grown by 1.
use crate::shared::offset::grown;
use crate::shared::reuleaux::meissner;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    grown(&meissner(&[(0, 1), (0, 2), (0, 3)])?, 1.)
}
