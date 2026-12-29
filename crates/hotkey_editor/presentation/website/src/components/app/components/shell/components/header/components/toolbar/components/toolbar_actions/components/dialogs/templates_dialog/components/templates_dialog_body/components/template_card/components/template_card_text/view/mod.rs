use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateCardTextView {
    pub name: String,
    pub description: String,
}

impl Layer for TemplateCardTextView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardTextView {}
