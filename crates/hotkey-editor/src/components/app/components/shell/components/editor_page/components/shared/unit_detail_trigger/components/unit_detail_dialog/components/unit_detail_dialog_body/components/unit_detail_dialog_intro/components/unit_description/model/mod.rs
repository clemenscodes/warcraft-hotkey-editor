use super::view::UnitDescriptionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDescriptionModel {
    #[props(into)]
    pub text: String,
}

impl From<&UnitDescriptionView> for UnitDescriptionModel {
    fn from(view: &UnitDescriptionView) -> Self {
        let UnitDescriptionView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnitDescriptionModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDescriptionModel {
    type View = UnitDescriptionView;
}
