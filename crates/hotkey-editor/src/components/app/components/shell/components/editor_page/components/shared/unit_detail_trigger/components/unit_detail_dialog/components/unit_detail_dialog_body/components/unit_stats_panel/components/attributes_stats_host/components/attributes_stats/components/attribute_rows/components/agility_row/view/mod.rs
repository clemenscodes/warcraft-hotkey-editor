use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct AgilityRowView {
    pub statistic: AttributeStatistic,
    pub is_primary: bool,
}

impl Layer for AgilityRowView {
    type Layer = PresentationLayer;
}

impl View for AgilityRowView {}
