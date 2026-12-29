use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictUnitIconView {
    pub source: Option<String>,
    #[props(into)]
    pub alternative: String,
}

impl Layer for ConflictUnitIconView {
    type Layer = PresentationLayer;
}

impl View for ConflictUnitIconView {}
