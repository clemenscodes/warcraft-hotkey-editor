use super::view::DetailDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct DetailDialogModel {
    pub unit_identity: ObjectIdentity,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&DetailDialogView> for DetailDialogModel {
    fn from(view: &DetailDialogView) -> Self {
        let DetailDialogView {
            unit_identity,
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            unit_identity,
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for DetailDialogModel {
    type Layer = PresentationLayer;
}

impl Model for DetailDialogModel {
    type View = DetailDialogView;
}
