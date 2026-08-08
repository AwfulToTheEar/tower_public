#[derive(Clone, Copy, Eq, PartialEq, Hash, Default, Debug)]
pub struct WFCTileTransform {
    pub mirrored: bool,
    pub rotation: WFCTileRotation,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub enum WFCTileTransformAxis3D {
    #[default]
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Default)]
pub struct WFCTileTransformAxisZ;

#[derive(Clone, Copy, Eq, PartialEq, Hash, Default, Debug)]
pub enum WFCTileRotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}