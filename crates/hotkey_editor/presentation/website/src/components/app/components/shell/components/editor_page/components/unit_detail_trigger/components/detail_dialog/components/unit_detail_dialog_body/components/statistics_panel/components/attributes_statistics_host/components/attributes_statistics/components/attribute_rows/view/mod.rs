use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::hero::AttributeStatistic;

#[derive(Props, Clone, PartialEq)]
pub struct AttributeRowsView {
    pub strength: AttributeStatistic,
    pub strength_priority: bool,
    pub agility: AttributeStatistic,
    pub agility_priority: bool,
    pub intelligence: AttributeStatistic,
    pub intelligence_priority: bool,
}

impl Layer for AttributeRowsView {
    type Layer = PresentationLayer;
}

impl View for AttributeRowsView {}
