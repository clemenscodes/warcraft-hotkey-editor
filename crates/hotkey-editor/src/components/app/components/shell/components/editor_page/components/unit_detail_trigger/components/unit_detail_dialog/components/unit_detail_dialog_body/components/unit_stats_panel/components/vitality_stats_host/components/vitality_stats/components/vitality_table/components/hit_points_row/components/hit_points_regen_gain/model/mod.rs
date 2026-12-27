use super::view::HitPointsRegenGainView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::HitPointsRegen;

#[derive(Props, Clone, PartialEq)]
pub struct HitPointsRegenGainModel {
    pub value: HitPointsRegen,
}

impl From<&HitPointsRegenGainView> for HitPointsRegenGainModel {
    fn from(view: &HitPointsRegenGainView) -> Self {
        let HitPointsRegenGainView { value } = view.clone();
        Self { value }
    }
}

impl Layer for HitPointsRegenGainModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsRegenGainModel {
    type View = HitPointsRegenGainView;
}
