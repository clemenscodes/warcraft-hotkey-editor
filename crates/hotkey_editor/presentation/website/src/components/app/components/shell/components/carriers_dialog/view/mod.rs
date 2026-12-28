use crate::services::carriers::InspectedAbility;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarriersDialogView {
    pub ability: Option<InspectedAbility>,
    pub close_handler: Callback<()>,
}

impl Layer for CarriersDialogView {
    type Layer = PresentationLayer;
}

impl View for CarriersDialogView {}
