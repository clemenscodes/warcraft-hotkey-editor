use super::view::GridLayoutEditorDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridLayoutEditorDialogModel {
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&GridLayoutEditorDialogView> for GridLayoutEditorDialogModel {
    fn from(view: &GridLayoutEditorDialogView) -> Self {
        let GridLayoutEditorDialogView {
            open,
            on_open_change,
        } = view.clone();
        Self {
            open,
            on_open_change,
        }
    }
}

impl Layer for GridLayoutEditorDialogModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogModel {
    type View = GridLayoutEditorDialogView;
}
