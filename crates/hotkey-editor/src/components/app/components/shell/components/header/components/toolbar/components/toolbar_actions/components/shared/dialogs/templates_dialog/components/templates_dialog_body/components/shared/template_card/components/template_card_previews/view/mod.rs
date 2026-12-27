use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::ResolvedTemplate;

#[derive(Clone, PartialEq)]
pub struct TemplateCardPreviewsView {
    pub resolved: ResolvedTemplate,
    pub onscroll: EventHandler<ScrollEvent>,
}

impl Layer for TemplateCardPreviewsView {
    type Layer = PresentationLayer;
}

impl View for TemplateCardPreviewsView {}
