use super::super::super::GridTileState;
use super::view::EmptyTileView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyTileModel {
    pub state: GridTileState,
    pub drag_hover: bool,
}

impl From<&EmptyTileView> for EmptyTileModel {
    fn from(view: &EmptyTileView) -> Self {
        let EmptyTileView { state, drag_hover } = view.clone();
        Self { state, drag_hover }
    }
}

impl Layer for EmptyTileModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyTileModel {
    type View = EmptyTileView;
}
