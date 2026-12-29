use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::Gain;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct RegularAttributeRowView {
    pub statistic: AttributeStatistic,
    pub growth: Gain,
    pub label: String,
}

impl Layer for RegularAttributeRowView {
    type Layer = PresentationLayer;
}

impl View for RegularAttributeRowView {}
