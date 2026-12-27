use super::view::OpenHeroLevelTriggerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct OpenHeroLevelTriggerModel {
    #[props(into)]
    pub number: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&OpenHeroLevelTriggerView> for OpenHeroLevelTriggerModel {
    fn from(view: &OpenHeroLevelTriggerView) -> Self {
        let OpenHeroLevelTriggerView { number, onclick } = view.clone();
        Self { number, onclick }
    }
}

impl Layer for OpenHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for OpenHeroLevelTriggerModel {
    type View = OpenHeroLevelTriggerView;
}
