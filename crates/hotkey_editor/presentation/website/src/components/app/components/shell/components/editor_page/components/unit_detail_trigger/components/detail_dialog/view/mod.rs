use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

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
