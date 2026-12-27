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

impl AppView {
    pub fn default_view() -> Self {
        Self::Editor
    }

    pub fn from_query_params(view_param: Option<&str>, kind_param: Option<&str>) -> Self {
        let view_value = view_param.unwrap_or("editor");
        match view_value {
            "collisions" => {
                let kind = CollisionKind::from_query_param(kind_param);
                Self::Collisions { kind }
            }
            "resolve" => Self::Resolve,
            _ => Self::Editor,
        }
    }

    pub fn view_param(&self) -> &'static str {
        match self {
            Self::Editor => "editor",
            Self::Collisions { .. } => "collisions",
            Self::Resolve => "resolve",
        }
    }

    pub fn kind_param(&self) -> Option<&'static str> {
        match self {
            Self::Collisions { kind } => Some(kind.kind_param()),
            Self::Editor | Self::Resolve => None,
        }
    }
}

impl CollisionKind {
    pub(crate) fn from_query_param(kind_param: Option<&str>) -> Self {
        match kind_param.unwrap_or("positions") {
            "hotkeys" => Self::Hotkeys,
            "unit-positions" => Self::UnitPositions,
            _ => Self::Positions,
        }
    }

    pub(crate) fn kind_param(self) -> &'static str {
        match self {
            Self::Positions => "positions",
            Self::UnitPositions => "unit-positions",
            Self::Hotkeys => "hotkeys",
        }
    }
}

#[cfg(test)]
mod app_view_tests {
    use super::*;

    #[test]
    fn default_query_yields_editor() {
        let view = AppView::from_query_params(None, None);
        assert_eq!(view, AppView::Editor);
    }

    #[test]
    fn collisions_with_positions_kind_parses_correctly() {
        let view = AppView::from_query_params(Some("collisions"), Some("positions"));
        let expectation = AppView::Collisions {
            kind: CollisionKind::Positions,
        };
        assert_eq!(view, expectation);
    }

    #[test]
    fn collisions_with_hotkeys_kind_parses_correctly() {
        let view = AppView::from_query_params(Some("collisions"), Some("hotkeys"));
        let expectation = AppView::Collisions {
            kind: CollisionKind::Hotkeys,
        };
        assert_eq!(view, expectation);
    }

    #[test]
    fn collisions_without_kind_defaults_to_positions() {
        let view = AppView::from_query_params(Some("collisions"), None);
        let expectation = AppView::Collisions {
            kind: CollisionKind::Positions,
        };
        assert_eq!(view, expectation);
    }

    #[test]
    fn resolve_parses_correctly() {
        let view = AppView::from_query_params(Some("resolve"), None);
        assert_eq!(view, AppView::Resolve);
    }

    #[test]
    fn unknown_view_falls_back_to_editor() {
        let view = AppView::from_query_params(Some("nonsense"), None);
        assert_eq!(view, AppView::Editor);
    }

    #[test]
    fn unknown_kind_falls_back_to_positions() {
        let view = AppView::from_query_params(Some("collisions"), Some("nonsense"));
        let expectation = AppView::Collisions {
            kind: CollisionKind::Positions,
        };
        assert_eq!(view, expectation);
    }

    #[test]
    fn view_param_round_trips() {
        let editor = AppView::Editor;
        let collisions_positions = AppView::Collisions {
            kind: CollisionKind::Positions,
        };
        let collisions_hotkeys = AppView::Collisions {
            kind: CollisionKind::Hotkeys,
        };
        let expectation = AppView::Resolve;
        assert_eq!(editor.view_param(), "editor");
        assert_eq!(collisions_positions.view_param(), "collisions");
        assert_eq!(collisions_hotkeys.view_param(), "collisions");
        assert_eq!(expectation.view_param(), "resolve");
        assert_eq!(editor.kind_param(), None);
        assert_eq!(collisions_positions.kind_param(), Some("positions"));
        assert_eq!(collisions_hotkeys.kind_param(), Some("hotkeys"));
        assert_eq!(expectation.kind_param(), None);
    }
}
