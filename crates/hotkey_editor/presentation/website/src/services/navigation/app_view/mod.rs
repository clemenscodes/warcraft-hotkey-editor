#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppView {
    Editor,
    Collisions { kind: CollisionKind },
    Resolve,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollisionKind {
    Positions,
    UnitPositions,
    Hotkeys,
}

impl CollisionKind {
    pub(crate) fn parse_query_parameter(kind_parameter: Option<&str>) -> Self {
        match kind_parameter.unwrap_or("positions") {
            "hotkeys" => Self::Hotkeys,
            "unit-positions" => Self::UnitPositions,
            _ => Self::Positions,
        }
    }

    pub(crate) fn kind_parameter(self) -> &'static str {
        match self {
            Self::Positions => "positions",
            Self::UnitPositions => "unit-positions",
            Self::Hotkeys => "hotkeys",
        }
    }
}
