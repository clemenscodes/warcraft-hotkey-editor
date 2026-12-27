use super::view::AbilityNameView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&AbilityNameView> for AbilityNameModel {
    fn from(view: &AbilityNameView) -> Self {
        let AbilityNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AbilityNameModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityNameModel {
    type View = AbilityNameView;
}
