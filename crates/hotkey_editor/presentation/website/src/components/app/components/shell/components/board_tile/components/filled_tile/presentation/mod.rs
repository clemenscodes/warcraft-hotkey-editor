use super::super::super::GridTileState;
use super::model::FilledTileModel;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct FilledTilePresentation {
    pub ability_state: bool,
    pub command_activity: bool,
    pub selection: bool,
    pub drag_source_state: bool,
    pub drag_hover: bool,
    pub icon_source: Option<String>,
    pub icon_alternative: String,
}

impl From<FilledTileModel> for FilledTilePresentation {
    fn from(props: FilledTileModel) -> Self {
        let ability_state = matches!(
            props.state,
            GridTileState::Occupancy | GridTileState::Selection
        );
        let command_activity = matches!(props.state, GridTileState::Command);
        let selection = matches!(props.state, GridTileState::Selection);
        let drag_source_state = props.drag_source_state;
        let drag_hover = props.drag_hover;
        let icon_alternative = props.label;
        let icon_source = props.icon;
        Self {
            ability_state,
            command_activity,
            selection,
            drag_source_state,
            drag_hover,
            icon_source,
            icon_alternative,
        }
    }
}

impl Layer for FilledTilePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FilledTilePresentation {
    type Model = FilledTileModel;
}
