use super::view::GridLayoutEditorDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GridLayoutEditorDialogModel {
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&GridLayoutEditorDialogView> for GridLayoutEditorDialogModel {
    fn from(view: &GridLayoutEditorDialogView) -> Self {
        let GridLayoutEditorDialogView {
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for GridLayoutEditorDialogModel {
    type Layer = PresentationLayer;
}

impl Model for GridLayoutEditorDialogModel {
    type View = GridLayoutEditorDialogView;
}
