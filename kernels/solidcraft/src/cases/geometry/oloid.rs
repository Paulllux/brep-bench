//! Refused. The oloid is the convex hull of two circles of radius 10 in square planes, each
//! through the other's centre; its surface is developable, the segments joining the two circles
//! at points whose tangents are coplanar. No layer (solidcraft-kernel, solidcore-ops, solidcore)
//! has a convex hull of curves or bodies, or a developable surface spanned between two curves:
//! the loft and its ruled sections join the sections by their parameters, not by the tangent
//! planes the hull's rulings lie in, and the developables module only lays a developable face
//! flat.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) has a convex hull or a developable \
         surface spanned between two curves (the oloid's rulings join points of the two circles \
         with coplanar tangents); a loft joins its sections by their parameters"
        .into())
}
