use super::view::CardGlowIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CardGlowIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&CardGlowIconView> for CardGlowIconModel {
    fn from(view: &CardGlowIconView) -> Self {
        let CardGlowIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for CardGlowIconModel {
    type Layer = PresentationLayer;
}

impl Model for CardGlowIconModel {
    type View = CardGlowIconView;
}
