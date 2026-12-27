use super::view::ClosedHeroLevelTriggerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedHeroLevelTriggerModel {
    #[props(into)]
    pub number: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ClosedHeroLevelTriggerView> for ClosedHeroLevelTriggerModel {
    fn from(view: &ClosedHeroLevelTriggerView) -> Self {
        let ClosedHeroLevelTriggerView { number, onclick } = view.clone();
        Self { number, onclick }
    }
}

impl Layer for ClosedHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ClosedHeroLevelTriggerModel {
    type View = ClosedHeroLevelTriggerView;
}
