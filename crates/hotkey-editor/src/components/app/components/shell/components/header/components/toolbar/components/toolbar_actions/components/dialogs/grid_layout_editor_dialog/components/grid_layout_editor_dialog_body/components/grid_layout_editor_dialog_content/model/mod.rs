use super::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::GridLayoutEditorDialogContentView;
use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorDialogContentModel {
    pub cells: Vec<LayoutTileView>,
    pub toggle_state: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&GridLayoutEditorDialogContentView> for GridLayoutEditorDialogContentModel {
    fn from(view: &GridLayoutEditorDialogContentView) -> Self {
        let GridLayoutEditorDialogContentView {
            cells,
            toggle_state,
            on_toggle,
        } = view.clone();
        Self {
            cells,
            toggle_state,
            on_toggle,
        }
    }
}

impl Layer for GridLayoutEditorDialogContentModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogContentModel {
    type View = GridLayoutEditorDialogContentView;
}
