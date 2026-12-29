use super::super::super::GridTileState;
use super::model::EmptyTileModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct EmptyTilePresentation {
    pub drop_target_activity: bool,
    pub blocked_target_activity: bool,
    pub highlight_activity: bool,
    pub drag_hover: bool,
}

impl From<EmptyTileModel> for EmptyTilePresentation {
    fn from(props: EmptyTileModel) -> Self {
        let drop_target_activity = matches!(props.state, GridTileState::DropTarget);
        let blocked_target_activity = matches!(props.state, GridTileState::BlockedDropTarget);
        let highlight_activity = matches!(props.state, GridTileState::HighlightState);
        let drag_hover = props.drag_hover;
        Self {
            drop_target_activity,
            blocked_target_activity,
            highlight_activity,
            drag_hover,
        }
    }
}

impl Layer for EmptyTilePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for EmptyTilePresentation {
    type Model = EmptyTileModel;
}
