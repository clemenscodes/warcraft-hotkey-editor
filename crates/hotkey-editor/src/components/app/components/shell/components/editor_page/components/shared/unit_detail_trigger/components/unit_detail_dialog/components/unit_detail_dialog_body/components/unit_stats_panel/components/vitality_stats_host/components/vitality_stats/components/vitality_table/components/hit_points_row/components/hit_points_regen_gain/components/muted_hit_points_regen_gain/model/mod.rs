use super::view::MutedHitPointsRegenGainView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MutedHitPointsRegenGainModel {
    #[props(into)]
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl From<&MutedHitPointsRegenGainView> for MutedHitPointsRegenGainModel {
    fn from(view: &MutedHitPointsRegenGainView) -> Self {
        let MutedHitPointsRegenGainView {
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

impl Layer for MutedHitPointsRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedHitPointsRegenGainModel {
    type View = MutedHitPointsRegenGainView;
}
