use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::Evasion;

#[derive(Props, Clone, PartialEq)]
pub struct EvasionRowView {
    pub value: Evasion,
}

impl Layer for EvasionRowView {
    type Layer = PresentationLayer;
}

impl View for EvasionRowView {}
