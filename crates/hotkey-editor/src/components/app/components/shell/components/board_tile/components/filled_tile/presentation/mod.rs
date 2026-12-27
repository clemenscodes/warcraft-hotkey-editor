use super::super::super::GridTileState;
use super::model::FilledTileModel;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct FilledTilePresentation {
    pub ability_active: bool,
    pub command_active: bool,
    pub selection: bool,
    pub is_dragging_source: bool,
    pub drag_hover: bool,
    pub icon_source: Option<String>,
    pub icon_alt: String,
    pub label_text: Option<String>,
}

impl From<FilledTileModel> for FilledTilePresentation {
    fn from(props: FilledTileModel) -> Self {
        let ability_active = matches!(props.state, GridTileState::Filled | GridTileState::Selected);
        let command_active = matches!(props.state, GridTileState::Command);
        let selection = matches!(props.state, GridTileState::Selected);
        let is_dragging_source = props.is_dragging_source;
        let drag_hover = props.drag_hover;
        let label = props.label;
        let icon_alt = label.clone();
        let has_icon = props.icon.is_some();
        let label_text = if has_icon { None } else { Some(label) };
        let icon_source = props.icon;
        Self {
            ability_active,
            command_active,
            selection,
            is_dragging_source,
            drag_hover,
            icon_source,
            icon_alt,
            label_text,
        }
    }
}

impl Layer for FilledTilePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for FilledTilePresentation {
    type Model = FilledTileModel;
}
