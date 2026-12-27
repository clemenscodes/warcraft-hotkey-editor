use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct PanelCardView<Body: Render<Output = Element>> {
    pub body: Body,
}

impl<Body: Render<Output = Element>> Layer for PanelCardView<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Render<Output = Element>> View for PanelCardView<Body> {}
