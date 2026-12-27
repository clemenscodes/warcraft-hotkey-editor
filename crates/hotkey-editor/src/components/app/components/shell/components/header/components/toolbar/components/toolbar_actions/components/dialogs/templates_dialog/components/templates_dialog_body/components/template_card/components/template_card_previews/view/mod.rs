use dioxus::prelude::{EventHandler, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::ResolvedTemplate;

#[derive(Clone, PartialEq)]
pub struct TemplateCardPreviewsView {
    pub template: ResolvedTemplate,
    pub onscroll: EventHandler<ScrollEvent>,
}

impl Layer for TemplateCardPreviewsView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardPreviewsView {}
