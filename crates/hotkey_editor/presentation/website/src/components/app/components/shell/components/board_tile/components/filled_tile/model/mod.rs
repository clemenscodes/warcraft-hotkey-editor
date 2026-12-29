use super::super::super::GridTileState;
use super::view::FilledTileView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilledTileModel {
    pub state: GridTileState,
    pub icon: Option<String>,
    pub label: String,
    pub drag_source_state: bool,
    pub drag_hover: bool,
}

impl From<&FilledTileView> for FilledTileModel {
    fn from(view: &FilledTileView) -> Self {
        let FilledTileView {
            state,
            icon,
            label,
            drag_source_state,
            drag_hover,
        } = view.clone();
        Self {
            state,
            icon,
            label,
            drag_source_state,
            drag_hover,
        }
    }
}

impl Layer for FilledTileModel {
    type Layer = PresentationLayer;
}

impl Model for FilledTileModel {
    type View = FilledTileView;
}
