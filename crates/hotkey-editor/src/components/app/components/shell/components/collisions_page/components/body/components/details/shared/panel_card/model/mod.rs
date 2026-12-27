use super::view::PanelCardView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PanelCardModel<Body: Render<Output = Element>> {
    pub body: Body,
}

impl<Body: Render<Output = Element>> From<&PanelCardView<Body>> for PanelCardModel<Body> {
    fn from(view: &PanelCardView<Body>) -> Self {
        let PanelCardView { body } = view.clone();
        Self { body }
    }
}

impl<Body: Render<Output = Element>> Layer for PanelCardModel<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Render<Output = Element>> Model for PanelCardModel<Body> {
    type View = PanelCardView<Body>;
}
