use super::view::TilePlainIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TilePlainIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&TilePlainIconView> for TilePlainIconModel {
    fn from(view: &TilePlainIconView) -> Self {
        let TilePlainIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for TilePlainIconModel {
    type Layer = PresentationLayer;
}

impl Model for TilePlainIconModel {
    type View = TilePlainIconView;
}
