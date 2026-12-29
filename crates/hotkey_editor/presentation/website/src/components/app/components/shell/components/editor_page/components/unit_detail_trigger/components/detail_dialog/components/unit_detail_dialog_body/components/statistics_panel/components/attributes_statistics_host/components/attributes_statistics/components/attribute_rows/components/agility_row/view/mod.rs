use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct AgilityRowView {
    pub statistic: AttributeStatistic,
    pub priority_state: bool,
}

impl Layer for AgilityRowView {
    type Layer = PresentationLayer;
}

impl View for AgilityRowView {}
