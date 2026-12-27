use super::view::HeroLevelTriggerNumberView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelTriggerNumberModel {
    #[props(into)]
    pub text: String,
}

impl From<&HeroLevelTriggerNumberView> for HeroLevelTriggerNumberModel {
    fn from(view: &HeroLevelTriggerNumberView) -> Self {
        let HeroLevelTriggerNumberView { text } = view.clone();
        Self { text }
    }
}

impl Layer for HeroLevelTriggerNumberModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelTriggerNumberModel {
    type View = HeroLevelTriggerNumberView;
}
