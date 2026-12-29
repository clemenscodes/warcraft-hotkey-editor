use dioxus::prelude::{Callback, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct DetailDialogView {
    pub unit_identity: ObjectIdentity,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl Layer for DetailDialogView {
    type Layer = PresentationLayer;
}

impl View for DetailDialogView {}
