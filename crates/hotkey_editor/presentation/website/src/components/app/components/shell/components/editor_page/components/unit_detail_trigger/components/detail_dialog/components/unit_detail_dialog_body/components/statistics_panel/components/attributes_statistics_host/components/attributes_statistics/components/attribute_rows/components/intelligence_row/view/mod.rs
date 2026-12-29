use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct IntelligenceRowView {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl Layer for IntelligenceRowView {
    type Layer = PresentationLayer;
}

impl View for IntelligenceRowView {}
