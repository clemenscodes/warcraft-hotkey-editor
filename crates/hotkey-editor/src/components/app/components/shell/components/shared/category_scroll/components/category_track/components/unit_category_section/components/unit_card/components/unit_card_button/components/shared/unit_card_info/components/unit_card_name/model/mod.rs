use super::view::UnitCardNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&UnitCardNameView> for UnitCardNameModel {
    fn from(view: &UnitCardNameView) -> Self {
        let UnitCardNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnitCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardNameModel {
    type View = UnitCardNameView;
}
