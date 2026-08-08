use crate::wfc::tile_transform::WFCTileTransform;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WithWFCType<T: Clone + Eq + PartialEq + Debug>(pub String, pub T);

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct WFCTile<A: Eq + Hash>(pub HashMap<A, WFCTileTransform>);

impl<A: Eq + Hash + Default> Default for WFCTile<A> {
    fn default() -> Self {
        Self(HashMap::from([(A::default(), WFCTileTransform::default())]))
    }
}
