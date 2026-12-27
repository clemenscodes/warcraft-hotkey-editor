use super::super::super::GridTileState;
use super::view::FilledTileView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilledTileModel {
    pub state: GridTileState,
    pub icon: Option<String>,
    pub label: String,
    pub is_dragging_source: bool,
    pub drag_hover: bool,
}

impl From<&FilledTileView> for FilledTileModel {
    fn from(view: &FilledTileView) -> Self {
        let FilledTileView {
            state,
            icon,
            label,
            is_dragging_source,
            drag_hover,
        } = view.clone();
        Self {
            state,
            icon,
            label,
            is_dragging_source,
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
