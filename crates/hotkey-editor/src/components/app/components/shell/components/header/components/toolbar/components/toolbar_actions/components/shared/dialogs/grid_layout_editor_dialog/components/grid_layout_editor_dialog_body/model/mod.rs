use super::components::grid_layout_editor_dialog_content::components::layout_workspace::components::layout_grid::components::layout_tile::LayoutTileView;
use super::view::GridLayoutEditorDialogBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorDialogBodyModel {
    pub cells: Vec<LayoutTileView>,
    pub toggle_checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&GridLayoutEditorDialogBodyView> for GridLayoutEditorDialogBodyModel {
    fn from(view: &GridLayoutEditorDialogBodyView) -> Self {
        let GridLayoutEditorDialogBodyView {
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

impl Layer for GridLayoutEditorDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogBodyModel {
    type View = GridLayoutEditorDialogBodyView;
}

impl ddd::Layered for GridLayoutEditorDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for GridLayoutEditorDialogBodyModel {
    type View = GridLayoutEditorDialogBodyView;
}
