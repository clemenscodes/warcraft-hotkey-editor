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

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn every_kind_is_parsed_from_its_parameter() {
        let kinds = [
            CollisionKind::Positions,
            CollisionKind::UnitPositions,
            CollisionKind::Hotkeys,
        ];

        let parameters = kinds.map(CollisionKind::kind_parameter);

        assert_eq!(parameters, ["positions", "unit-positions", "hotkeys"]);
        let results = parameters.map(|text| CollisionKind::parse_query_parameter(Some(text)));
        assert_eq!(results, kinds);
    }

    #[wasm_bindgen_test]
    fn a_missing_or_unknown_kind_shows_the_positions() {
        let parameters = [None, Some(""), Some("nonsense")];

        let kinds = parameters.map(CollisionKind::parse_query_parameter);

        assert_eq!(kinds, [CollisionKind::Positions; 3]);
    }
}
