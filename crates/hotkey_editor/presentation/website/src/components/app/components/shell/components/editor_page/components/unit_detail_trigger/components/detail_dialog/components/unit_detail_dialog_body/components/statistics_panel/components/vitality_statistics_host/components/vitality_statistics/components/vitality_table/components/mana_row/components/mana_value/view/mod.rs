use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::Mana;

#[derive(Props, Clone, PartialEq)]
pub struct ManaValueView {
    pub value: Mana,
}

impl Layer for ManaValueView {
    type Layer = PresentationLayer;
}

impl View for ManaValueView {}
