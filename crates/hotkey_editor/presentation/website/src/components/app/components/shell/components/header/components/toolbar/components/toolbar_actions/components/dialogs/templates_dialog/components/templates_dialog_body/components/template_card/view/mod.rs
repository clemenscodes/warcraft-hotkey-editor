use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::template::TemplatePreview;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateCardView {
    pub name: String,
    pub description: String,
    pub template: TemplatePreview,
    pub adoption_handler: EventHandler<()>,
}

impl Layer for TemplateCardView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardView {}
