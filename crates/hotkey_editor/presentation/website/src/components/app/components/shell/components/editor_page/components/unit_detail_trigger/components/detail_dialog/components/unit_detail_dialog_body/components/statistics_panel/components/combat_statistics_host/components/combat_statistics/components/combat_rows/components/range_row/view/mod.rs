use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::AttackRange;

#[derive(Props, Clone, PartialEq)]
pub struct RangeRowView {
    pub value: AttackRange,
}

impl Layer for RangeRowView {
    type Layer = PresentationLayer;
}

impl View for RangeRowView {}
