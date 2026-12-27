use super::view::AbilityFillView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityFillModel {
    pub active: bool,
}

impl From<&AbilityFillView> for AbilityFillModel {
    fn from(view: &AbilityFillView) -> Self {
        let AbilityFillView { active } = view.clone();
        Self { active }
    }
}

impl Layer for AbilityFillModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityFillModel {
    type View = AbilityFillView;
}
