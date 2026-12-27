use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::ResolvedTemplate;

#[derive(Clone, PartialEq)]
pub struct TemplatePagerCardHostView {
    pub name: String,
    pub description: String,
    pub template: ResolvedTemplate,
    pub on_apply: EventHandler<()>,
}

impl Layer for TemplatePagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for TemplatePagerCardHostView {}
