use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::ArmorFigure as Armor;

#[derive(Clone, PartialEq)]
pub struct ArmorRowView {
    pub value: Armor,
}

impl Layer for ArmorRowView {
    type Layer = PresentationLayer;
}

impl View for ArmorRowView {}
