use super::view::ClosedHeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedHeroLevelTriggerModel {
    #[props(into)]
    pub text: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&ClosedHeroLevelTriggerView> for ClosedHeroLevelTriggerModel {
    fn from(view: &ClosedHeroLevelTriggerView) -> Self {
        let ClosedHeroLevelTriggerView { text, onclick } = view.clone();
        Self { text, onclick }
    }
}

impl Layer for ClosedHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ClosedHeroLevelTriggerModel {
    type View = ClosedHeroLevelTriggerView;
}
