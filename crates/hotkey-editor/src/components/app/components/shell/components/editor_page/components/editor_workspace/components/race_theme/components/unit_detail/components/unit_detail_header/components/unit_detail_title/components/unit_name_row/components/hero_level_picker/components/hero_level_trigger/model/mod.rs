use super::view::HeroLevelTriggerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelTriggerModel {
    #[props(into)]
    pub number: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&HeroLevelTriggerView> for HeroLevelTriggerModel {
    fn from(view: &HeroLevelTriggerView) -> Self {
        let HeroLevelTriggerView {
            number,
            is_open,
            onclick,
        } = view.clone();
        Self {
            number,
            is_open,
            onclick,
        }
    }
}

impl Layer for HeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelTriggerModel {
    type View = HeroLevelTriggerView;
}
