use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_combat::DefenseType;

#[derive(Props, Clone, PartialEq)]
pub struct DefenseTypeRowView {
    pub value: DefenseType,
}

impl Layer for DefenseTypeRowView {
    type Layer = PresentationLayer;
}

impl View for DefenseTypeRowView {}
