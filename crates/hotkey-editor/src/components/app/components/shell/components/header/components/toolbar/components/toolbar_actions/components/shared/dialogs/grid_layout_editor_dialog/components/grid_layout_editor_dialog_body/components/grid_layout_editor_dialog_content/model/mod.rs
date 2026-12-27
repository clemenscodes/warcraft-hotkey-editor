use super::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::GridLayoutEditorDialogContentView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorDialogContentModel {
    pub cells: Vec<LayoutTileView>,
    pub toggle_checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&GridLayoutEditorDialogContentView> for GridLayoutEditorDialogContentModel {
    fn from(view: &GridLayoutEditorDialogContentView) -> Self {
        let GridLayoutEditorDialogContentView {
            cells,
            toggle_checked,
            on_toggle,
        } = view.clone();
        Self {
            cells,
            toggle_checked,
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
