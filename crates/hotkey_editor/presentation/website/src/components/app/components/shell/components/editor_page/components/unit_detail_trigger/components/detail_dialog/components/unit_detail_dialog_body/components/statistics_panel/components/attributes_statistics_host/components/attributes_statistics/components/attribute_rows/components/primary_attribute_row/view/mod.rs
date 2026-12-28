use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttributeStatistic;
use warcraft_core_statistics::Gain;

#[derive(Props, Clone, PartialEq)]
pub struct PrimaryAttributeRowView {
    pub statistic: AttributeStatistic,
    pub growth: Gain,
    pub label: String,
}

impl Layer for PrimaryAttributeRowView {
    type Layer = PresentationLayer;
}

impl View for PrimaryAttributeRowView {}
