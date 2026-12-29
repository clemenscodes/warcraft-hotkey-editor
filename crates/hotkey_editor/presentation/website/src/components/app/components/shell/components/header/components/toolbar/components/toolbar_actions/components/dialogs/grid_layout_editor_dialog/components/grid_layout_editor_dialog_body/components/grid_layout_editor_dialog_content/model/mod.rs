use super::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::GridLayoutEditorDialogContentView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GridLayoutEditorDialogContentModel {
    pub cells: Vec<LayoutTileView>,
    pub toggle_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl From<&GridLayoutEditorDialogContentView> for GridLayoutEditorDialogContentModel {
    fn from(view: &GridLayoutEditorDialogContentView) -> Self {
        let GridLayoutEditorDialogContentView {
            cells,
            toggle_state,
            toggle_handler,
        } = view.clone();
        Self {
            cells,
            toggle_state,
            toggle_handler,
        }
    }
}

impl Layer for GridLayoutEditorDialogContentModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogContentModel {
    type View = GridLayoutEditorDialogContentView;
}
