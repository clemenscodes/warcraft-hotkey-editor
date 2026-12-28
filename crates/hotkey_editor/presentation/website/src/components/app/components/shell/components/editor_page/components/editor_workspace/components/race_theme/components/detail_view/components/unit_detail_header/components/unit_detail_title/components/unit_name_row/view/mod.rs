use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitNameRowView {
    pub unit_name: String,
    pub has_hero_attributes: bool,
}

impl Layer for UnitNameRowView {
    type Layer = PresentationLayer;
}

impl View for UnitNameRowView {}
