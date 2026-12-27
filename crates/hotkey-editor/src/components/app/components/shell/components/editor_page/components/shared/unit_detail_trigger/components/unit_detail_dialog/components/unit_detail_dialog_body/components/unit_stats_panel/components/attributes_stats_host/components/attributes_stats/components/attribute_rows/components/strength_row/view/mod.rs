use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::AttributeStatistic;

#[derive(Clone, PartialEq)]
pub struct StrengthRowView {
    pub statistic: AttributeStatistic,
    pub is_primary: bool,
}

impl Layer for StrengthRowView {
    type Layer = PresentationLayer;
}

impl View for StrengthRowView {}
