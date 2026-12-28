#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum TooltipPosition {
    #[default]
    BottomSide,
    TopSide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum TooltipAnchor {
    #[default]
    Center,
    LeftSide,
    RightSide,
}
