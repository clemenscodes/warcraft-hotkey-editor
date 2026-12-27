use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TemplateCardDescriptionView {
    pub description: String,
}

impl Layer for TemplateCardDescriptionView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardDescriptionView {}
