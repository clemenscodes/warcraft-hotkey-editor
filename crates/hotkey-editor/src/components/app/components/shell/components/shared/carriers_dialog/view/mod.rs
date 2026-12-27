use crate::services::carriers::InspectedAbility;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct CarriersDialogView {
    pub ability: Option<InspectedAbility>,
    pub on_close: Callback<()>,
}

impl Layer for CarriersDialogView {
    type Layer = PresentationLayer;
}

impl View for CarriersDialogView {}
