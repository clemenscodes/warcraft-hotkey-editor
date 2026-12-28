use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::template::TemplatePreview;

#[derive(Props, Clone, PartialEq)]
pub struct TemplatePagerCardHostView {
    pub name: String,
    pub description: String,
    pub template: TemplatePreview,
    pub adoption_handler: EventHandler<()>,
}

impl Layer for TemplatePagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for TemplatePagerCardHostView {}
