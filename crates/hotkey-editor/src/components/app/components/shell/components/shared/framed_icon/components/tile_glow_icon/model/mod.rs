use super::view::TileGlowIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TileGlowIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&TileGlowIconView> for TileGlowIconModel {
    fn from(view: &TileGlowIconView) -> Self {
        let TileGlowIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for TileGlowIconModel {
    type Layer = PresentationLayer;
}

impl Model for TileGlowIconModel {
    type View = TileGlowIconView;
}
