use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HelpTermView {
    #[props(into)]
    pub term: String,
}

impl Layer for HelpTermView {
    type Layer = PresentationLayer;
}

impl View for HelpTermView {}
