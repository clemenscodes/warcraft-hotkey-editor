use super::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::LayoutWorkspaceView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LayoutWorkspaceModel {
    pub cells: Vec<LayoutTileView>,
    pub checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&LayoutWorkspaceView> for LayoutWorkspaceModel {
    fn from(view: &LayoutWorkspaceView) -> Self {
        let LayoutWorkspaceView {
            cells,
            checked,
            on_toggle,
        } = view.clone();
        Self {
            cells,
            checked,
            on_toggle,
        }
    }
}

impl Layer for LayoutWorkspaceModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutWorkspaceModel {
    type View = LayoutWorkspaceView;
}
