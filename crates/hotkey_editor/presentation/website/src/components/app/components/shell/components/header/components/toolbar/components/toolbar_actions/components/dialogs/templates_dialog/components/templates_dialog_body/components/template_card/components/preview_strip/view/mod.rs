use dioxus::prelude::{EventHandler, Props, ScrollEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::template::TemplatePreview;

#[derive(Props, Clone, PartialEq)]
pub struct PreviewStripView {
    pub template: TemplatePreview,
    pub scroll_handler: EventHandler<ScrollEvent>,
}

impl Layer for PreviewStripView {
    type Layer = PresentationLayer;
}

impl View for PreviewStripView {}
