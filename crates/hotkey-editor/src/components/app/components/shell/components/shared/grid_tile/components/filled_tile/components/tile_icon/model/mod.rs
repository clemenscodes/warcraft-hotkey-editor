use super::view::TileIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TileIconModel {
    pub src: Option<String>,
    pub alt: String,
}

impl From<&TileIconView> for TileIconModel {
    fn from(view: &TileIconView) -> Self {
        let TileIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for TileIconModel {
    type Layer = PresentationLayer;
}

impl Model for TileIconModel {
    type View = TileIconView;
}
