use avian3d::parry::glamx::{IVec2, IVec3};
use enum_iterator::Sequence;

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor3DCross {
    Top,
    Bottom,
    Left,
    Right,
    Front,
    Back,
}

impl Into<IVec3> for WFCConstraintNeighbor3DCross {
    fn into(self) -> IVec3 {
        match self {
            WFCConstraintNeighbor3DCross::Top => IVec3::Y,
            WFCConstraintNeighbor3DCross::Bottom => -IVec3::Y,
            WFCConstraintNeighbor3DCross::Left => -IVec3::X,
            WFCConstraintNeighbor3DCross::Right => IVec3::X,
            WFCConstraintNeighbor3DCross::Front => IVec3::Z,
            WFCConstraintNeighbor3DCross::Back => -IVec3::Z,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub struct WFCConstraintNeighbor3DCube(
    pub(crate) WFCConstraintNeighbor3DCubeX,
    pub(crate) WFCConstraintNeighbor3DCubeY,
    pub(crate) WFCConstraintNeighbor3DCubeZ,
);

impl Into<IVec3> for WFCConstraintNeighbor3DCube {
    fn into(self) -> IVec3 {
        IVec3::new(self.0.into(), self.1.into(), self.2.into())
    }
}

impl WFCConstraintNeighbor3DCube {
    pub(crate) const CENTER: Self = Self(
        WFCConstraintNeighbor3DCubeX::Center,
        WFCConstraintNeighbor3DCubeY::Center,
        WFCConstraintNeighbor3DCubeZ::Center,
    );

    pub fn new(
        x: WFCConstraintNeighbor3DCubeX,
        y: WFCConstraintNeighbor3DCubeY,
        z: WFCConstraintNeighbor3DCubeZ,
    ) -> Self {
        let new = Self(x, y, z);

        if new == Self::CENTER {
            panic!("Center is not a neighbor");
        }

        new
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor3DCubeX {
    Left,
    Center,
    Right,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeX {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeX::Left => -1,
            WFCConstraintNeighbor3DCubeX::Center => 0,
            WFCConstraintNeighbor3DCubeX::Right => 1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor3DCubeY {
    Top,
    Center,
    Bottom,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeY {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeY::Top => 1,
            WFCConstraintNeighbor3DCubeY::Center => 0,
            WFCConstraintNeighbor3DCubeY::Bottom => -1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor3DCubeZ {
    Front,
    Center,
    Back,
}

impl Into<i32> for WFCConstraintNeighbor3DCubeZ {
    fn into(self) -> i32 {
        match self {
            WFCConstraintNeighbor3DCubeZ::Front => -1,
            WFCConstraintNeighbor3DCubeZ::Center => 0,
            WFCConstraintNeighbor3DCubeZ::Back => 1,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor2DCross {
    Top,
    Bottom,
    Left,
    Right,
}

impl Into<IVec2> for WFCConstraintNeighbor2DCross {
    fn into(self) -> IVec2 {
        match self {
            WFCConstraintNeighbor2DCross::Top => IVec2::Y,
            WFCConstraintNeighbor2DCross::Bottom => -IVec2::Y,
            WFCConstraintNeighbor2DCross::Left => -IVec2::X,
            WFCConstraintNeighbor2DCross::Right => IVec2::X,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Hash, Debug, Sequence)]
pub enum WFCConstraintNeighbor2DSquare {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Into<IVec2> for WFCConstraintNeighbor2DSquare {
    fn into(self) -> IVec2 {
        match self {
            WFCConstraintNeighbor2DSquare::Top => IVec2::Y,
            WFCConstraintNeighbor2DSquare::Bottom => -IVec2::Y,
            WFCConstraintNeighbor2DSquare::Left => -IVec2::X,
            WFCConstraintNeighbor2DSquare::Right => IVec2::X,
            WFCConstraintNeighbor2DSquare::TopLeft => IVec2::Y - IVec2::X,
            WFCConstraintNeighbor2DSquare::TopRight => IVec2::Y + IVec2::X,
            WFCConstraintNeighbor2DSquare::BottomLeft => -IVec2::Y - IVec2::X,
            WFCConstraintNeighbor2DSquare::BottomRight => -IVec2::Y + IVec2::X,
        }
    }
}
