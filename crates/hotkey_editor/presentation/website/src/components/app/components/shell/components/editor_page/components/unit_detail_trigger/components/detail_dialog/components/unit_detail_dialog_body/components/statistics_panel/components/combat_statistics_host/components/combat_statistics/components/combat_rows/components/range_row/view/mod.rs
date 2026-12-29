use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::attack::AttackRange;

#[derive(Props, Clone, PartialEq)]
pub struct RangeRowView {
    pub value: AttackRange,
}

impl Layer for RangeRowView {
    type Layer = PresentationLayer;
}

impl View for RangeRowView {}
