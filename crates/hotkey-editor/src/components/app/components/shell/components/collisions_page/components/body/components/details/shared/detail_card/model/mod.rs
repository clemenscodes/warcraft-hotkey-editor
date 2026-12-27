use super::view::DetailCardView;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DetailCardModel<Body: Render<Output = Element>> {
    pub body: Body,
}

impl<Body: Render<Output = Element>> From<&DetailCardView<Body>> for DetailCardModel<Body> {
    fn from(view: &DetailCardView<Body>) -> Self {
        let DetailCardView { body } = view.clone();
        Self { body }
    }
}

impl<Body: Render<Output = Element>> Layer for DetailCardModel<Body> {
    type Layer = PresentationLayer;
}

impl<Body: Render<Output = Element>> Model for DetailCardModel<Body> {
    type View = DetailCardView<Body>;
}
