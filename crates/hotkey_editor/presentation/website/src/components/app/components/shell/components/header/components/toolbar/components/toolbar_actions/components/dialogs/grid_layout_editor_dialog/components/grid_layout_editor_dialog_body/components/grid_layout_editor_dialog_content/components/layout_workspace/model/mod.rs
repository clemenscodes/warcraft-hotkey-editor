use super::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::LayoutWorkspaceView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LayoutWorkspaceModel {
    pub cells: Vec<LayoutTileView>,
    pub check_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl From<&LayoutWorkspaceView> for LayoutWorkspaceModel {
    fn from(view: &LayoutWorkspaceView) -> Self {
        let LayoutWorkspaceView {
            cells,
            check_state,
            toggle_handler,
        } = view.clone();
        Self {
            cells,
            check_state,
            toggle_handler,
        }
    }
}

impl Layer for LayoutWorkspaceModel {
    type Layer = PresentationLayer;
}

impl Model for LayoutWorkspaceModel {
    type View = LayoutWorkspaceView;
}
