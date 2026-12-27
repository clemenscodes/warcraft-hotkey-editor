use super::view::ActiveHitPointsRegenGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ActiveHitPointsRegenGainModel {
    #[props(into)]
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl From<&ActiveHitPointsRegenGainView> for ActiveHitPointsRegenGainModel {
    fn from(view: &ActiveHitPointsRegenGainView) -> Self {
        let ActiveHitPointsRegenGainView {
            text,
            mark,
            condition,
        } = view.clone();
        Self {
            text,
            mark,
            condition,
        }
    }
}

impl Layer for ActiveHitPointsRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveHitPointsRegenGainModel {
    type View = ActiveHitPointsRegenGainView;
}
