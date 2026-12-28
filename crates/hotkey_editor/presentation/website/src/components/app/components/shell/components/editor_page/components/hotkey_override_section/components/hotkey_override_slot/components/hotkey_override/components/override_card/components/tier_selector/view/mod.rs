use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct TierSelectorView {
    pub visibility: bool,
    pub label: String,
    pub previous_handler: EventHandler<()>,
    pub next_handler: EventHandler<()>,
}

impl Layer for TierSelectorView {
    type Layer = PresentationLayer;
}

impl View for TierSelectorView {}
