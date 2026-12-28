use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::template::TemplatePreview;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewStripView {
    pub template: TemplatePreview,
    pub scroll_handler: EventHandler<ScrollEvent>,
}

impl Layer for PreviewStripView {
    type Layer = PresentationLayer;
}

impl View for PreviewStripView {}
