use super::view::OpenHeroLevelTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct OpenHeroLevelTriggerModel {
    #[props(into)]
    pub text: String,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&OpenHeroLevelTriggerView> for OpenHeroLevelTriggerModel {
    fn from(view: &OpenHeroLevelTriggerView) -> Self {
        let OpenHeroLevelTriggerView { text, onclick } = view.clone();
        Self { text, onclick }
    }
}

impl Layer for OpenHeroLevelTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for OpenHeroLevelTriggerModel {
    type View = OpenHeroLevelTriggerView;
}
