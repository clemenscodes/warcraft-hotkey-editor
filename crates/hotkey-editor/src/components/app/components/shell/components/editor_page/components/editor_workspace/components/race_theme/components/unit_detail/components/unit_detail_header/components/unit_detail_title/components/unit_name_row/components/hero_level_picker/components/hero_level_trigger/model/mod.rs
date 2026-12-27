use super::view::HeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelTriggerModel {
    #[props(into)]
    pub text: String,
    pub is_open: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&HeroLevelTriggerView> for HeroLevelTriggerModel {
    fn from(view: &HeroLevelTriggerView) -> Self {
        let HeroLevelTriggerView {
            text,
            is_open,
            onclick,
        } = view.clone();
        Self {
            text,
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
