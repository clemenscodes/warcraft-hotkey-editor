use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct TemplateCardNameView {
    pub name: String,
}

impl Layer for TemplateCardNameView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardNameView {}
