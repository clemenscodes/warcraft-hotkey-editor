use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct AttributeRowsView {
    pub strength: AttributeStatistic,
    pub strength_is_primary: bool,
    pub agility: AttributeStatistic,
    pub agility_is_primary: bool,
    pub intelligence: AttributeStatistic,
    pub intelligence_is_primary: bool,
}

impl Layer for AttributeRowsView {
    type Layer = PresentationLayer;
}

impl View for AttributeRowsView {}
