use super::view::ControlPlainIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ControlPlainIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&ControlPlainIconView> for ControlPlainIconModel {
    fn from(view: &ControlPlainIconView) -> Self {
        let ControlPlainIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for ControlPlainIconModel {
    type Layer = PresentationLayer;
}

impl Model for ControlPlainIconModel {
    type View = ControlPlainIconView;
}
