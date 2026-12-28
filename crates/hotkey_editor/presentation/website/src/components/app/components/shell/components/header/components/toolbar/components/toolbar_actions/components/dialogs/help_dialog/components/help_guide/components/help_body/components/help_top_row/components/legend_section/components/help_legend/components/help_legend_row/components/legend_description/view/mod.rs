use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct LegendDescriptionView {
    #[props(into)]
    pub description: String,
}

impl Layer for LegendDescriptionView {
    type Layer = PresentationLayer;
}

impl View for LegendDescriptionView {}
