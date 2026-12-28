use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictUnitNameView {
    #[props(into)]
    pub text: String,
}

impl Layer for IslandConflictUnitNameView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictUnitNameView {}
