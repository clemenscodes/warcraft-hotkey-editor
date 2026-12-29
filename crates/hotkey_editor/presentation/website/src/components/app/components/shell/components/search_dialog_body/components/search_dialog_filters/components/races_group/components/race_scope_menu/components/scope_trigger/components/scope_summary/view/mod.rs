use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ScopeSummaryView {
    #[props(into)]
    pub summary: String,
}

impl Layer for ScopeSummaryView {
    type Layer = PresentationLayer;
}

impl View for ScopeSummaryView {}
