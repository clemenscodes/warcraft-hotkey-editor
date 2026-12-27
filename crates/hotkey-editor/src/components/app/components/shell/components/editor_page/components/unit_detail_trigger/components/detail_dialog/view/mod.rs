use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct DetailDialogView {
    pub unit_id: ObjectIdentity,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for DetailDialogView {
    type Layer = PresentationLayer;
}

impl View for DetailDialogView {}
