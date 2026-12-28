use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttributeStatistic;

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
