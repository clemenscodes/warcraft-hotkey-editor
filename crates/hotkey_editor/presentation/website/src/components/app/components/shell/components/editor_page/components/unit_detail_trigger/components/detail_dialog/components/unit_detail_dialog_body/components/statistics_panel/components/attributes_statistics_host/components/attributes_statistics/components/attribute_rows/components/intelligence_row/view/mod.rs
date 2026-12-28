use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct IntelligenceRowView {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl Layer for IntelligenceRowView {
    type Layer = PresentationLayer;
}

impl View for IntelligenceRowView {}
