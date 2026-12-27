use super::view::HeroLevelTriggerNumberView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelTriggerNumberModel {
    #[props(into)]
    pub number: String,
}

impl From<&HeroLevelTriggerNumberView> for HeroLevelTriggerNumberModel {
    fn from(view: &HeroLevelTriggerNumberView) -> Self {
        let HeroLevelTriggerNumberView { number } = view.clone();
        Self { number }
    }
}

impl Layer for HeroLevelTriggerNumberModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelTriggerNumberModel {
    type View = HeroLevelTriggerNumberView;
}
