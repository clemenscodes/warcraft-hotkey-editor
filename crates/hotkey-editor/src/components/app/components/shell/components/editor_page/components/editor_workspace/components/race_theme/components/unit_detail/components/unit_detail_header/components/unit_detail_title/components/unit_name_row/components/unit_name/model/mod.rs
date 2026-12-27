use super::view::UnitNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitNameModel {
    pub text: &'static str,
}

impl From<&UnitNameView> for UnitNameModel {
    fn from(view: &UnitNameView) -> Self {
        let UnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for UnitNameModel {
    type View = UnitNameView;
}
