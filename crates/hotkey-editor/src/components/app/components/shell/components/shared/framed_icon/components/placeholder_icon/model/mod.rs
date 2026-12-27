use super::view::PlaceholderIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PlaceholderIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&PlaceholderIconView> for PlaceholderIconModel {
    fn from(view: &PlaceholderIconView) -> Self {
        let PlaceholderIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for PlaceholderIconModel {
    type Layer = PresentationLayer;
}

impl Model for PlaceholderIconModel {
    type View = PlaceholderIconView;
}
