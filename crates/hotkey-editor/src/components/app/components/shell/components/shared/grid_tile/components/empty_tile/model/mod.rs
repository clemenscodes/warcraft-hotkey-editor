use super::super::super::GridTileState;
use super::view::EmptyTileView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyTileModel {
    pub state: GridTileState,
    pub is_drag_over: bool,
}

impl From<&EmptyTileView> for EmptyTileModel {
    fn from(view: &EmptyTileView) -> Self {
        let EmptyTileView {
            state,
            is_drag_over,
        } = view.clone();
        Self {
            state,
            is_drag_over,
        }
    }
}

impl Layer for EmptyTileModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyTileModel {
    type View = EmptyTileView;
}
