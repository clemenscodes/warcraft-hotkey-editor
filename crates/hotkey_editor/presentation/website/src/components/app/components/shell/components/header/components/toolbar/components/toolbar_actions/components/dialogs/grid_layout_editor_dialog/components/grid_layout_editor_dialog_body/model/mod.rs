use super::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::GridLayoutEditorDialogBodyView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct GridLayoutEditorDialogBodyModel {
    pub cells: Vec<LayoutTileView>,
    pub toggle_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl From<&GridLayoutEditorDialogBodyView> for GridLayoutEditorDialogBodyModel {
    fn from(view: &GridLayoutEditorDialogBodyView) -> Self {
        let GridLayoutEditorDialogBodyView {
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

impl Layer for GridLayoutEditorDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogBodyModel {
    type View = GridLayoutEditorDialogBodyView;
}
